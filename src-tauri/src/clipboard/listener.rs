use crate::clipboard::cleaner::clean_text;
use crate::clipboard::context::build_image_context;
use crate::clipboard::ocr::extract_text_from_png;
use crate::clipboard::privacy::is_clipboard_private;
use crate::storage::manager::{compute_rgb_fingerprint, ClipboardStore};
use arboard::Clipboard;
use base64::prelude::*;
use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use image::{DynamicImage, ImageFormat, RgbaImage};
use std::io::{self, Cursor};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

const MAX_TEXT_BYTES: usize = 512 * 1024;
const MAX_RAW_IMAGE_BYTES: usize = 36 * 1024 * 1024;
const MAX_PNG_BYTES: usize = 10 * 1024 * 1024;

struct ClipMonitorHandler {
    store: Arc<ClipboardStore>,
    app_handle: AppHandle,
    clipboard: Option<Clipboard>,
}

impl ClipMonitorHandler {
    fn new(store: Arc<ClipboardStore>, app_handle: AppHandle) -> Self {
        let clipboard = Clipboard::new().ok();
        Self {
            store,
            app_handle,
            clipboard,
        }
    }

    fn handle_change(&mut self) {
        if self.store.is_paused() || self.store.should_ignore_change() {
            return;
        }

        std::thread::sleep(Duration::from_millis(25));

        if self.store.is_paused() || self.store.should_ignore_change() {
            return;
        }

        if is_clipboard_private() {
            println!("[ClipStack] Contenido privado ignorado (contraseña / incógnito)");
            return;
        }

        if self.clipboard.is_none() {
            self.clipboard = Clipboard::new().ok();
        }

        let Some(clipboard) = self.clipboard.as_mut() else {
            return;
        };

        if let Ok(raw_text) = clipboard.get_text() {
            if raw_text.len() > MAX_TEXT_BYTES {
                println!("[ClipStack] Texto ignorado por superar 512 KB");
                return;
            }

            let cleaned = clean_text(&raw_text);
            if !cleaned.is_empty() {
                if self.store.is_internal_text(&cleaned) {
                    return;
                }
                if let Some(dto) = self.store.add_text(cleaned) {
                    println!("[ClipStack] Texto guardado (id={}): {}", dto.id, dto.text_preview);
                    let _ = self.app_handle.emit("clipboard-updated", dto);
                }
                return;
            }
        }

        if let Ok(img) = clipboard.get_image() {
            if img.bytes.len() > MAX_RAW_IMAGE_BYTES {
                println!(
                    "[ClipStack] Imagen ignorada por pesar demasiado ({}x{})",
                    img.width, img.height
                );
                return;
            }

            let width = img.width as u32;
            let height = img.height as u32;
            let fp = compute_rgb_fingerprint(width, height, &img.bytes);

            if self.store.is_internal_image(width, height, fp) {
                return;
            }

            if let Some(rgba) = RgbaImage::from_raw(width, height, img.bytes.into_owned()) {
                let dyn_img = DynamicImage::ImageRgba8(rgba);

                let mut png_bytes = Vec::new();
                if dyn_img
                    .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
                    .is_err()
                {
                    return;
                }

                if png_bytes.len() > MAX_PNG_BYTES {
                    println!("[ClipStack] PNG ignorado por superar 10 MB");
                    return;
                }

                let thumb = dyn_img.thumbnail(480, 360);
                let mut thumb_bytes = Vec::new();
                if thumb
                    .write_to(&mut Cursor::new(&mut thumb_bytes), ImageFormat::Png)
                    .is_err()
                {
                    return;
                }

                let b64 = BASE64_STANDARD.encode(&thumb_bytes);
                let thumbnail_base64 = format!("data:image/png;base64,{b64}");
                let png_for_ocr = png_bytes.clone();
                let source_title = build_image_context();

                if let Some(dto) =
                    self.store
                        .add_image(png_bytes, thumbnail_base64, width, height, source_title)
                {
                    println!(
                        "[ClipStack] Imagen guardada (id={}): {} ({}x{})",
                        dto.id, dto.text_preview, width, height
                    );
                    let clip_id = dto.id;
                    let _ = self.app_handle.emit("clipboard-updated", dto);

                    // Correr OCR en segundo plano para no congelar el portapapeles
                    let store_ocr = Arc::clone(&self.store);
                    let handle_ocr = self.app_handle.clone();
                    std::thread::spawn(move || {
                        if let Some(ocr_text) = extract_text_from_png(&png_for_ocr) {
                            if let Some(updated_dto) = store_ocr.set_ocr_text(clip_id, ocr_text) {
                                println!(
                                    "[ClipStack] OCR detectado (id={}): {} caracteres",
                                    clip_id,
                                    updated_dto.ocr_text.as_deref().map_or(0, str::len)
                                );
                                let _ = handle_ocr.emit("clipboard-updated", updated_dto);
                            }
                        }
                    });
                }
            }
        }
    }
}

impl ClipboardHandler for ClipMonitorHandler {
    fn on_clipboard_change(&mut self) -> CallbackResult {
        self.handle_change();
        CallbackResult::Next
    }

    fn on_clipboard_error(&mut self, error: io::Error) -> CallbackResult {
        eprintln!("[ClipStack] Error en monitor de portapapeles: {error}");
        CallbackResult::Next
    }
}

pub fn start_clipboard_listener(store: Arc<ClipboardStore>, app_handle: AppHandle) {
    std::thread::spawn(move || {
        let handler = ClipMonitorHandler::new(store, app_handle);
        match Master::new(handler) {
            Ok(mut master) => {
                if let Err(err) = master.run() {
                    eprintln!("[ClipStack] El vigilante terminó con error: {err}");
                }
            }
            Err(err) => {
                eprintln!("[ClipStack] No se pudo iniciar el vigilante: {err}");
            }
        }
    });
}