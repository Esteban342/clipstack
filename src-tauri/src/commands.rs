use crate::input::paster::{copy_text_only, paste_clip_by_id};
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
        .ok_or_else(|| String::from("Esta imagen no tiene texto OCR"))?;
    copy_text_only(&ocr, store.inner())
}
#[tauri::command]
pub fn paste_multiple_clips(
    ids: Vec<u64>,
    store: State<'_, Arc<ClipboardStore>>,
    window: WebviewWindow,
) -> Result<(), String> {
    crate::input::paster::paste_multiple_texts(&ids, store.inner(), &window)
}