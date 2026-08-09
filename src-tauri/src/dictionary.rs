use tauri::AppHandle;

#[specta::specta]
#[tauri::command]
pub fn dictionary_list_terms(app: AppHandle) -> Vec<String> {
    let settings = crate::settings::get_settings(&app);
    crate::lexicon::merge_user_dictionary(
        &settings.custom_words,
        &settings.personal_dictionary,
    )
}

#[specta::specta]
#[tauri::command]
pub fn dictionary_set_terms(app: AppHandle, terms: Vec<String>) -> Result<(), String> {
    let mut settings = crate::settings::get_settings(&app);
    let normalized: Vec<String> = terms
        .into_iter()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty() && t.len() <= 80)
        .collect();
    let deduped = crate::lexicon::merge_user_dictionary(&normalized, &[]);
    settings.personal_dictionary = deduped.clone();
    settings.custom_words = deduped;
    crate::settings::write_settings(&app, settings);
    Ok(())
}
