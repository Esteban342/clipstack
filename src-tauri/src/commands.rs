use crate::input::paster::{copy_text_only, paste_clip_by_id, paste_multiple_texts};
use crate::storage::manager::{ClipItemDto, ClipboardStore};
use crate::storage::settings::{AppSettings, SettingsStore};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State, WebviewWindow};

#[tauri::command]
pub fn get_clips(store: State<'_, Arc<ClipboardStore>>) -> Vec<ClipItemDto> {
    store.get_all_dtos()
}

#[tauri::command]
pub fn paste_clip(
    id: u64,
    store: State<'_, Arc<ClipboardStore>>,
    window: WebviewWindow,
) -> Result<(), String> {
    paste_clip_by_id(id, store.inner(), &window)
}

#[tauri::command]
pub fn paste_multiple_clips(
    ids: Vec<u64>,
    store: State<'_, Arc<ClipboardStore>>,
    window: WebviewWindow,
) -> Result<(), String> {
    paste_multiple_texts(&ids, store.inner(), &window)
}

#[tauri::command]
pub fn toggle_pin_clip(id: u64, store: State<'_, Arc<ClipboardStore>>) -> Vec<ClipItemDto> {
    store.toggle_pin(id)
}

#[tauri::command]
pub fn delete_clip(id: u64, store: State<'_, Arc<ClipboardStore>>) -> Vec<ClipItemDto> {
    store.delete_by_id(id)
}

#[tauri::command]
pub fn rename_clip(
    id: u64,
    title: String,
    store: State<'_, Arc<ClipboardStore>>,
) -> Vec<ClipItemDto> {
    store.rename_by_id(id, title)
}

#[tauri::command]
pub fn copy_ocr_text(id: u64, store: State<'_, Arc<ClipboardStore>>) -> Result<(), String> {
    let clip = store
        .get_by_id(id)
        .ok_or_else(|| format!("No se encontró el elemento {id}"))?;
    let ocr = clip
        .ocr_text
        .ok_or_else(|| String::from("Esta imagen no tiene texto"))?;
    copy_text_only(&ocr, store.inner())
}

#[tauri::command]
pub fn get_settings(settings: State<'_, Arc<SettingsStore>>) -> AppSettings {
    settings.get()
}

#[tauri::command]
pub fn save_settings(
    next: AppSettings,
    settings: State<'_, Arc<SettingsStore>>,
    app: AppHandle,
) -> Result<AppSettings, String> {
    let saved = settings.update(next);
    crate::input::hotkeys::reload_shortcuts(&app)?;
    Ok(saved)
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    use tauri_plugin_autostart::ManagerExt;
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(enabled: bool, app: AppHandle) -> Result<bool, String> {
    use tauri_plugin_autostart::ManagerExt;
    let manager = app.autolaunch();
    if enabled {
        manager.enable().map_err(|e| e.to_string())?;
    } else {
        manager.disable().map_err(|e| e.to_string())?;
    }
    Ok(manager.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub fn clear_everything(store: State<'_, Arc<ClipboardStore>>, app: AppHandle) {
    store.clear_everything();
    let _ = app.emit("clipboard-cleared", ());
}