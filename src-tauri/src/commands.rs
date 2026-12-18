use crate::input::paster::paste_clip_by_id;
use crate::storage::manager::{ClipItemDto, ClipboardStore};
use std::sync::Arc;
use tauri::{State, WebviewWindow};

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
pub fn toggle_pin_clip(id: u64, store: State<'_, Arc<ClipboardStore>>) -> Vec<ClipItemDto> {
    store.toggle_pin(id)
}

#[tauri::command]
pub fn delete_clip(id: u64, store: State<'_, Arc<ClipboardStore>>) -> Vec<ClipItemDto> {
    store.delete_by_id(id)
}