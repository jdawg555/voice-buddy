//! First-run onboarding status (permissions / model download).

use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::PathBuf;
use tauri::AppHandle;

const ONBOARDING_FILE: &str = "onboarding.json";
const ONBOARDING_VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OnboardingStatus {
    pub completed: bool,
    pub completed_at_unix: Option<i64>,
    pub version: u32,
}

impl Default for OnboardingStatus {
    fn default() -> Self {
        Self {
            completed: false,
            completed_at_unix: None,
            version: ONBOARDING_VERSION,
        }
    }
}

fn onboarding_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::portable::app_data_dir(app)
        .map_err(|e| e.to_string())?
        .join(ONBOARDING_FILE))
}

fn read_json(path: &PathBuf) -> Option<OnboardingStatus> {
    if !path.is_file() {
        return None;
    }
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_json(path: &PathBuf, status: &OnboardingStatus) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("create onboarding dir failed: {e}"))?;
    }
    let raw = serde_json::to_string_pretty(status)
        .map_err(|e| format!("serialize onboarding failed: {e}"))?;
    std::fs::write(path, raw).map_err(|e| format!("write onboarding failed: {e}"))?;
    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn onboarding_get_status(app: AppHandle) -> Result<OnboardingStatus, String> {
    let path = onboarding_path(&app)?;
    Ok(read_json(&path).unwrap_or_default())
}

#[specta::specta]
#[tauri::command]
pub fn onboarding_mark_complete(app: AppHandle) -> Result<OnboardingStatus, String> {
    let path = onboarding_path(&app)?;
    let status = OnboardingStatus {
        completed: true,
        completed_at_unix: Some(chrono::Utc::now().timestamp()),
        version: ONBOARDING_VERSION,
    };
    write_json(&path, &status)?;
    Ok(status)
}
