//! Paste a finished transcript into the foreground app from the JS layer.
//!
//! The hotkey pipeline always emits `voice-transcript-ready` and lets React
//! decide dictation vs agent vs orchestrator. Dictation mode ends here.

use tauri::AppHandle;

#[tauri::command]
#[specta::specta]
pub fn paste_transcript(app: AppHandle, text: String) -> Result<(), String> {
    crate::clipboard::paste(text, app)
}
