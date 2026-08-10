use log::debug;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
pub struct ActiveApp {
    pub app_name: String,
    pub window_title: Option<String>,
}

#[cfg(target_os = "macos")]
pub fn current_active_app() -> Option<ActiveApp> {
    use std::process::Command;

    let app_name = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to get name of first application process whose frontmost is true",
        ])
        .output()
        .ok()?;

    if !app_name.status.success() {
        debug!("app_context: osascript app-name lookup failed");
        return None;
    }
    let app_name = String::from_utf8_lossy(&app_name.stdout).trim().to_string();
    if app_name.is_empty()
        || app_name.eq_ignore_ascii_case("voicebuddy")
        || app_name.eq_ignore_ascii_case("voice buddy")
        || app_name == "Voice Buddy"
        || app_name == "voice-buddy"
        || app_name == "voice_buddy"
        || app_name == "voicebuddy_harmony"
    {
        return None;
    }

    let window_title = Command::new("osascript")
        .args([
            "-e",
            "tell application \"System Events\" to tell (first application process whose frontmost is true) to try\nget value of attribute \"AXTitle\" of first window\non error\n\"\"\nend try",
        ])
        .output()
        .ok()
        .and_then(|o| {
            let raw = String::from_utf8_lossy(&o.stdout).trim().to_string();
            if raw.is_empty() {
                None
            } else {
                Some(raw)
            }
        });

    Some(ActiveApp {
        app_name,
        window_title,
    })
}

#[cfg(target_os = "windows")]
pub fn current_active_app() -> Option<ActiveApp> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::Foundation::{CloseHandle, HWND};
    use windows::Win32::System::ProcessStatus::GetModuleBaseNameW;
    use windows::Win32::System::Threading::{
        GetWindowThreadProcessId, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_VM_READ,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowTextW};

    unsafe {
        let hwnd: HWND = GetForegroundWindow();
        if hwnd.0.is_null() {
            debug!("app_context: no foreground window");
            return None;
        }

        let mut title_buf = [0u16; 512];
        let title_len = GetWindowTextW(hwnd, &mut title_buf);
        let window_title = if title_len > 0 {
            let s = OsString::from_wide(&title_buf[..title_len as usize])
                .to_string_lossy()
                .into_owned();
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            None
        };

        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let app_name = if pid == 0 {
            "Unknown".to_string()
        } else {
            let Ok(process) = OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ,
                false,
                pid,
            ) else {
                debug!("app_context: OpenProcess failed for pid {pid}");
                return Some(ActiveApp {
                    app_name: "Unknown".to_string(),
                    window_title,
                });
            };
            let mut name_buf = [0u16; 260];
            let name_len = GetModuleBaseNameW(process, None, &mut name_buf);
            let _ = CloseHandle(process);
            if name_len == 0 {
                "Unknown".to_string()
            } else {
                OsString::from_wide(&name_buf[..name_len as usize])
                    .to_string_lossy()
                    .into_owned()
            }
        };

        let lower = app_name.to_lowercase();
        if lower.contains("voicebuddy")
            || lower.contains("voice-buddy")
            || lower == "voice_buddy.exe"
            || lower == "voicebuddy_harmony.exe"
        {
            return None;
        }

        Some(ActiveApp {
            app_name,
            window_title,
        })
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub fn current_active_app() -> Option<ActiveApp> {
    None
}

/// Whether we can attach app/window context to workflow study events on this OS.
pub fn supports_active_app_context() -> bool {
    cfg!(any(target_os = "macos", target_os = "windows"))
}

/// Frontmost app hint for the voice routing resolver (JS layer).
#[tauri::command]
#[specta::specta]
pub fn get_active_app_context() -> Option<ActiveApp> {
    current_active_app()
}

pub fn format_context_hint(ctx: &ActiveApp) -> String {
    match &ctx.window_title {
        Some(title) if !title.is_empty() => format!(
            "The user is currently dictating into {} (window: \"{}\"). Format the output appropriately for that destination.",
            ctx.app_name, title
        ),
        _ => format!(
            "The user is currently dictating into {}. Format the output appropriately for that destination.",
            ctx.app_name
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_hint_with_title() {
        let h = format_context_hint(&ActiveApp {
            app_name: "Mail".to_string(),
            window_title: Some("Re: pilot intake".to_string()),
        });
        assert!(h.contains("Mail"));
        assert!(h.contains("Re: pilot intake"));
    }

    #[test]
    fn supports_context_on_desktop_os() {
        let supported = supports_active_app_context();
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        assert!(supported);
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        assert!(!supported);
    }

    #[test]
    fn format_hint_without_title() {
        let h = format_context_hint(&ActiveApp {
            app_name: "Slack".to_string(),
            window_title: None,
        });
        assert!(h.contains("Slack"));
        assert!(!h.contains("window:"));
    }
}
