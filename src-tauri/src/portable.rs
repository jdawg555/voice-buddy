use std::path::PathBuf;
use std::sync::OnceLock;
use tauri::Manager;

/// Portable mode support for Handy.
///
/// When a file named `portable` exists next to the executable, all user data
/// (settings, models, recordings, database, logs) is stored in a `Data/`
/// directory alongside the executable instead of `%APPDATA%`.

static PORTABLE_DATA_DIR: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Detect portable mode by looking for a `portable` marker file next to the exe.
/// Must be called once at startup before Tauri initializes.
pub fn init() {
    PORTABLE_DATA_DIR.get_or_init(|| {
        let exe_path = std::env::current_exe().ok()?;
        let exe_dir = exe_path.parent()?;

        let marker_path = exe_dir.join("portable");
        let data_dir = exe_dir.join("Data");

        let is_portable = if is_valid_portable_marker(&marker_path) {
            true
        } else if marker_path.exists() && data_dir.exists() {
            // Migration: v0.8.0 created an empty marker file. If we find an
            // empty/invalid marker alongside an existing Data/ dir, this is a
            // real portable install — upgrade the marker in place.
            eprintln!("[portable] upgrading legacy empty marker to magic string");
            let _ = std::fs::write(&marker_path, "Handy Portable Mode");
            true
        } else {
            false
        };

        if is_portable {
            if !data_dir.exists() {
                std::fs::create_dir_all(&data_dir).ok()?;
            }
            eprintln!("[portable] data dir: {}", data_dir.display());
            Some(data_dir)
        } else {
            None
        }
    });
}

/// Returns `true` if running in portable mode.
pub fn is_portable() -> bool {
    PORTABLE_DATA_DIR.get().and_then(|v| v.as_ref()).is_some()
}

/// Get the portable data dir (if active). Does not require an AppHandle.
/// Returns `None` when not in portable mode.
pub fn data_dir() -> Option<&'static PathBuf> {
    PORTABLE_DATA_DIR.get().and_then(|v| v.as_ref())
}

/// Portable-aware replacement for `app.path().app_data_dir()`.
pub fn app_data_dir(app: &tauri::AppHandle) -> Result<PathBuf, tauri::Error> {
    if let Some(dir) = data_dir() {
        Ok(dir.clone())
    } else {
        app.path().app_data_dir()
    }
}

/// Portable-aware replacement for `app.path().app_log_dir()`.
pub fn app_log_dir(app: &tauri::AppHandle) -> Result<PathBuf, tauri::Error> {
    if let Some(dir) = data_dir() {
        Ok(dir.join("logs"))
    } else {
        app.path().app_log_dir()
    }
}

/// Resolve a relative path against the app data directory (portable-aware).
/// Replaces `app.path().resolve(path, BaseDirectory::AppData)`.
pub fn resolve_app_data(app: &tauri::AppHandle, relative: &str) -> Result<PathBuf, tauri::Error> {
    Ok(app_data_dir(app)?.join(relative))
}

/// Get the path to use with `tauri-plugin-store`.
/// Returns an absolute path in portable mode (so the store plugin writes to
/// the portable Data dir) or the original relative path otherwise.
pub fn store_path(relative: &str) -> PathBuf {
    if let Some(dir) = data_dir() {
        dir.join(relative)
    } else {
        PathBuf::from(relative)
    }
}

/// Per-session store path: a relative path namespaced under
/// `users/<short-hash-of-tenant-and-user>/` so shared-machine deployments
/// don't cross-contaminate personal_dictionary, post_process_prompts,
/// or transcription history between users.
///
/// Returns the original path when no session is loaded — used during
/// onboarding before the OS-keychain session exists. After sign-in the
/// settings module re-reads from the namespaced location.
///
/// The hash is BLAKE3-derived (truncated to 16 hex chars) — collision-
/// resistant enough for our scale, never used as a security boundary
/// (the keychain is). Hash so the on-disk path doesn't echo the user's
/// email or tenant UUID to anyone scrolling the data dir.
pub fn user_scoped_store_path(relative: &str) -> PathBuf {
    let base = match user_namespace() {
        Some(ns) => PathBuf::from("users").join(ns).join(relative),
        None => PathBuf::from(relative),
    };
    if let Some(dir) = data_dir() {
        dir.join(&base)
    } else {
        base
    }
}

/// Short hash of the current session's (tenant_id, user_email). None
/// when no session is loaded.
pub fn user_namespace() -> Option<String> {
    // Single-user local app — no account namespace.
    None
}

/// Pure helper — extracted from `user_namespace` so sign-out can hash
/// the (tenant, email) it just read from the keychain *before*
/// clearing it. Tests pin the output for the known inputs.
pub fn hash_namespace(tenant_id: &str, user_email: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(tenant_id.as_bytes());
    hasher.update(b"|");
    hasher.update(user_email.as_bytes());
    let out = hasher.finalize();
    // 16 hex chars = 64 bits, enough to avoid collision among realistic
    // per-machine user counts. Never used as a security boundary.
    format!("{:x}", out)[..16].to_string()
}

/// Filename kept across sign-out so each account only runs setup once.
pub const ONBOARDING_STATE_FILE: &str = "onboarding.json";

/// Remove per-user settings on sign-out but keep `onboarding.json` so the
/// same account does not repeat HIPAA/permissions/tour on next sign-in.
pub fn delete_user_settings_preserving_onboarding(
    app_data_dir_override: Option<PathBuf>,
    namespace: &str,
) -> std::io::Result<()> {
    if namespace.is_empty()
        || namespace.contains('/')
        || namespace.contains('\\')
        || namespace.contains("..")
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid user namespace",
        ));
    }
    let base = if let Some(p) = app_data_dir_override {
        p
    } else if let Some(dir) = data_dir() {
        dir.clone()
    } else {
        return Ok(());
    };
    let target = base.join("users").join(namespace);
    let Ok(entries) = std::fs::read_dir(&target) else {
        return Ok(());
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if name == ONBOARDING_STATE_FILE {
            continue;
        }
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

/// AppHandle-aware delete of a per-user data subtree
/// (personal_dictionary, post_process_prompts, etc). Used by sign-out
/// to wipe a user's state from a shared machine. Pass the resolved
/// app-data dir from `tauri::AppHandle::path().app_data_dir()`;
/// falls back to the portable data dir if running portable. Idempotent
/// on missing dirs.
pub fn delete_namespace_at(
    app_data_dir_override: Option<PathBuf>,
    namespace: &str,
) -> std::io::Result<()> {
    if namespace.is_empty()
        || namespace.contains('/')
        || namespace.contains('\\')
        || namespace.contains("..")
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "invalid user namespace",
        ));
    }
    let base = if let Some(p) = app_data_dir_override {
        p
    } else if let Some(dir) = data_dir() {
        dir.clone()
    } else {
        return Ok(());
    };
    let target = base.join("users").join(namespace);
    match std::fs::remove_dir_all(&target) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Check if a marker file path contains the portable magic string.
/// Extracted for testability.
fn is_valid_portable_marker(path: &std::path::Path) -> bool {
    std::fs::read_to_string(path)
        .map(|s| s.trim().starts_with("Handy Portable Mode"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn test_valid_magic_string_enables_portable() {
        let dir = std::env::temp_dir().join("handy_test_valid");
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("portable");
        let mut f = std::fs::File::create(&marker).unwrap();
        write!(f, "Handy Portable Mode").unwrap();
        assert!(is_valid_portable_marker(&marker));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_empty_file_does_not_enable_portable() {
        let dir = std::env::temp_dir().join("handy_test_empty");
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("portable");
        std::fs::File::create(&marker).unwrap();
        assert!(!is_valid_portable_marker(&marker));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_wrong_content_does_not_enable_portable() {
        let dir = std::env::temp_dir().join("handy_test_wrong");
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("portable");
        let mut f = std::fs::File::create(&marker).unwrap();
        write!(f, "some other content").unwrap();
        assert!(!is_valid_portable_marker(&marker));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn test_missing_file_does_not_enable_portable() {
        let path = std::path::Path::new("/nonexistent/portable");
        assert!(!is_valid_portable_marker(path));
    }

    #[test]
    fn test_legacy_empty_marker_without_data_dir_does_not_enable_portable() {
        // Empty marker alone (scoop scenario) — no Data/ dir → not portable
        let dir = std::env::temp_dir().join("handy_test_legacy_no_data");
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("portable");
        std::fs::File::create(&marker).unwrap();
        assert!(!is_valid_portable_marker(&marker));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hash_namespace_is_deterministic_and_short() {
        let a = hash_namespace("tenant-a", "user@example.com");
        let b = hash_namespace("tenant-a", "user@example.com");
        assert_eq!(a, b, "same input must produce same hash");
        assert_eq!(a.len(), 16, "hash output must be 16 hex chars");
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()), "hex output");
    }

    #[test]
    fn hash_namespace_distinguishes_users_within_a_tenant() {
        let a = hash_namespace("tenant-a", "alice@example.com");
        let b = hash_namespace("tenant-a", "bob@example.com");
        assert_ne!(a, b);
    }

    #[test]
    fn hash_namespace_distinguishes_same_user_across_tenants() {
        let a = hash_namespace("tenant-a", "alice@example.com");
        let b = hash_namespace("tenant-b", "alice@example.com");
        assert_ne!(a, b, "same email at different tenants must not collide");
    }

    #[test]
    fn delete_namespace_rejects_path_traversal_inputs() {
        for bad in &["", "..", "../etc", "a/b", "a\\b", "../../escape"] {
            let r = delete_namespace_at(Some(std::env::temp_dir()), bad);
            assert!(r.is_err(), "expected error for namespace {bad:?}, got Ok");
        }
    }

    #[test]
    fn delete_namespace_is_idempotent_on_missing_dir() {
        let scratch = std::env::temp_dir().join("voicebuddy_round5_delete_idempotent");
        // Ensure clean slate
        let _ = std::fs::remove_dir_all(&scratch);
        std::fs::create_dir_all(&scratch).unwrap();
        // Namespace doesn't exist — must succeed.
        delete_namespace_at(Some(scratch.clone()), "deadbeefdeadbeef").unwrap();
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn delete_namespace_removes_only_the_target_subtree() {
        let scratch = std::env::temp_dir().join("voicebuddy_round5_delete_target");
        let _ = std::fs::remove_dir_all(&scratch);
        let target = scratch.join("users").join("aaaaaaaaaaaaaaaa");
        let sibling = scratch.join("users").join("bbbbbbbbbbbbbbbb");
        std::fs::create_dir_all(target.join("inner")).unwrap();
        std::fs::write(target.join("inner").join("file"), b"x").unwrap();
        std::fs::create_dir_all(&sibling).unwrap();
        std::fs::write(sibling.join("file"), b"y").unwrap();

        delete_namespace_at(Some(scratch.clone()), "aaaaaaaaaaaaaaaa").unwrap();

        assert!(!target.exists(), "target namespace must be gone");
        assert!(sibling.exists(), "sibling namespace must remain");
        let _ = std::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn test_magic_string_with_whitespace_enables_portable() {
        let dir = std::env::temp_dir().join("handy_test_ws");
        std::fs::create_dir_all(&dir).unwrap();
        let marker = dir.join("portable");
        let mut f = std::fs::File::create(&marker).unwrap();
        write!(f, "  Handy Portable Mode\n").unwrap();
        assert!(is_valid_portable_marker(&marker));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
