pub mod audio;
pub mod history;
pub mod models;
pub mod paste;
pub mod transcription;

use crate::settings::{get_settings, write_settings, AppSettings, LogLevel};
use crate::utils::cancel_current_operation;
use enigo::{Enigo, Mouse, Settings as EnigoSettings};
use serde::Serialize;
use specta::Type;
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Position, Size};
use tauri_plugin_opener::OpenerExt;

#[derive(Clone, Serialize, Type)]
pub struct CursorPos {
    pub x: f64,
    pub y: f64,
}

/// Keep the dictation pill from yanking the settings window forward.
/// Hide Settings only — stay Regular so the Dock / task-bar icon remains.
#[tauri::command]
#[specta::specta]
pub fn suppress_main_activation(app: AppHandle) -> Result<(), String> {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = app.set_activation_policy(tauri::ActivationPolicy::Regular);
    }
    Ok(())
}

/// Resize the flow-bar panel to match the visible pill (tight hitbox).
/// Anchored to bottom-center of the primary monitor.
pub fn apply_flow_bar_size(app: &AppHandle, width: f64, height: f64) -> Result<(), String> {
    let win = app
        .get_webview_window("flow-bar")
        .ok_or_else(|| "flow-bar window missing".to_string())?;
    // Idle can be short; keep a usable minimum hitbox.
    let width = width.clamp(40.0, 320.0);
    let height = height.clamp(12.0, 64.0);

    let (x, y) = if let Some(monitor) = win.primary_monitor().ok().flatten() {
        let scale = monitor.scale_factor();
        let size = monitor.size();
        let x = (size.width as f64 / scale - width) / 2.0;
        let y = size.height as f64 / scale - height - 120.0;
        (x, y)
    } else {
        (600.0, 800.0)
    };

    // Always re-show + accept clicks — paste path hides/ignores the panel.
    let _ = win.set_ignore_cursor_events(false);
    let _ = win.show();

    win.set_size(Size::Logical(LogicalSize { width, height }))
        .map_err(|e| e.to_string())?;
    win.set_position(Position::Logical(LogicalPosition { x, y }))
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub fn set_flow_bar_size(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    apply_flow_bar_size(&app, width, height)
}

/// Screen cursor position in physical pixels (Flow Bar hit-testing).
#[tauri::command]
#[specta::specta]
pub fn get_cursor_position(app: AppHandle) -> Result<CursorPos, String> {
    if let Some((x, y)) = crate::input::get_cursor_position(&app) {
        return Ok(CursorPos {
            x: x as f64,
            y: y as f64,
        });
    }
    let enigo = Enigo::new(&EnigoSettings::default())
        .map_err(|e| format!("Failed to init cursor probe: {e}"))?;
    let (x, y) = enigo
        .location()
        .map_err(|e| format!("Failed to read cursor: {e}"))?;
    Ok(CursorPos {
        x: x as f64,
        y: y as f64,
    })
}

#[tauri::command]
#[specta::specta]
pub fn cancel_operation(app: AppHandle) {
    cancel_current_operation(&app);
}

#[tauri::command]
#[specta::specta]
pub fn is_portable() -> bool {
    crate::portable::is_portable()
}

#[tauri::command]
#[specta::specta]
pub fn get_app_dir_path(app: AppHandle) -> Result<String, String> {
    let app_data_dir = crate::portable::app_data_dir(&app)
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    Ok(app_data_dir.to_string_lossy().to_string())
}

#[tauri::command]
#[specta::specta]
pub fn get_app_settings(app: AppHandle) -> Result<AppSettings, String> {
    Ok(get_settings(&app))
}

#[tauri::command]
#[specta::specta]
pub fn get_default_settings() -> Result<AppSettings, String> {
    Ok(crate::settings::get_default_settings())
}

#[tauri::command]
#[specta::specta]
pub fn get_log_dir_path(app: AppHandle) -> Result<String, String> {
    let log_dir = crate::portable::app_log_dir(&app)
        .map_err(|e| format!("Failed to get log directory: {}", e))?;

    Ok(log_dir.to_string_lossy().to_string())
}

#[specta::specta]
#[tauri::command]
pub fn set_log_level(app: AppHandle, level: LogLevel) -> Result<(), String> {
    let tauri_log_level: tauri_plugin_log::LogLevel = level.into();
    let log_level: log::Level = tauri_log_level.into();
    // Update the file log level atomic so the filter picks up the new level
    crate::FILE_LOG_LEVEL.store(
        log_level.to_level_filter() as u8,
        std::sync::atomic::Ordering::Relaxed,
    );

    let mut settings = get_settings(&app);
    settings.log_level = level;
    write_settings(&app, settings);

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_recordings_folder(app: AppHandle) -> Result<(), String> {
    let app_data_dir = crate::portable::app_data_dir(&app)
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    let recordings_dir = app_data_dir.join("recordings");

    let path = recordings_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open recordings folder: {}", e))?;

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), String> {
    let log_dir = crate::portable::app_log_dir(&app)
        .map_err(|e| format!("Failed to get log directory: {}", e))?;

    let path = log_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open log directory: {}", e))?;

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_app_data_dir(app: AppHandle) -> Result<(), String> {
    let app_data_dir = crate::portable::app_data_dir(&app)
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    let path = app_data_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open app data directory: {}", e))?;

    Ok(())
}

/// Check if Apple Intelligence is available on this device.
/// Called by the frontend when the user selects Apple Intelligence provider.
#[specta::specta]
#[tauri::command]
pub fn check_apple_intelligence_available() -> bool {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        crate::apple_intelligence::check_apple_intelligence_availability()
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        false
    }
}

/// Try to initialize Enigo (keyboard/mouse simulation).
/// On macOS, this will return an error if accessibility permissions are not granted.
#[specta::specta]
#[tauri::command]
pub fn initialize_enigo(app: AppHandle) -> Result<(), String> {
    use crate::input::EnigoState;

    // Check if already initialized
    if app.try_state::<EnigoState>().is_some() {
        log::debug!("Enigo already initialized");
        return Ok(());
    }

    // Try to initialize
    match EnigoState::new() {
        Ok(enigo_state) => {
            app.manage(enigo_state);
            log::info!("Enigo initialized successfully after permission grant");
            Ok(())
        }
        Err(e) => {
            if cfg!(target_os = "macos") {
                log::warn!(
                    "Failed to initialize Enigo: {} (accessibility permissions may not be granted)",
                    e
                );
            } else {
                log::warn!("Failed to initialize Enigo: {}", e);
            }
            Err(format!("Failed to initialize input system: {}", e))
        }
    }
}

/// Marker state to track if shortcuts have been initialized.
pub struct ShortcutsInitialized;

/// Initialize keyboard shortcuts.
/// On macOS, this should be called after accessibility permissions are granted.
/// This is idempotent - calling it multiple times is safe.
#[specta::specta]
#[tauri::command]
pub fn initialize_shortcuts(app: AppHandle) -> Result<(), String> {
    // Check if already initialized
    if app.try_state::<ShortcutsInitialized>().is_some() {
        log::debug!("Shortcuts already initialized");
        return Ok(());
    }

    // Initialize shortcuts
    crate::shortcut::init_shortcuts(&app);

    // Mark as initialized
    app.manage(ShortcutsInitialized);

    log::info!("Shortcuts initialized successfully");
    Ok(())
}

/// Pill / UI start. Uses the hold binding id so Option release still works if
/// the user mixed hotkey + pill; stop goes through `stop_active`.
#[specta::specta]
#[tauri::command]
pub fn record_start(app: AppHandle) -> Result<(), String> {
    use crate::TranscriptionCoordinator;

    let coordinator = app
        .try_state::<TranscriptionCoordinator>()
        .ok_or_else(|| "TranscriptionCoordinator not initialized".to_string())?;
    coordinator.send_input("transcribe", "pill", true, true);
    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn record_stop(app: AppHandle) -> Result<(), String> {
    use crate::TranscriptionCoordinator;

    let coordinator = app
        .try_state::<TranscriptionCoordinator>()
        .ok_or_else(|| "TranscriptionCoordinator not initialized".to_string())?;
    // Stop hold *or* toggle takes — binding id must match the active stage.
    coordinator.stop_active("pill");
    Ok(())
}
