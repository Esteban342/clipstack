use crate::clipboard::cleaner::clean_text;
use crate::storage::manager::ClipboardStore;
use arboard::Clipboard;
use base64::prelude::*;
use clipboard_master::{CallbackResult, ClipboardHandler, Master};
use image::{DynamicImage, ImageFormat, RgbaImage};
use std::io::{self, Cursor};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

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
        if self.store.should_ignore_change() {
            return;
        }

        // Pequeña pausa (25 ms) para evitar que Windows o Chrome sigan bloqueando el portapapeles
        std::thread::sleep(Duration::from_millis(25));

        if self.store.should_ignore_change() {
            return;
        }

        if self.clipboard.is_none() {
            self.clipboard = Clipboard::new().ok();
        }

        let Some(clipboard) = self.clipboard.as_mut() else {
            return;
        };

        // 1. Intentar leer texto plano (ya viene sin fondos/colores HTML)
        if let Ok(raw_text) = clipboard.get_text() {
            let cleaned = clean_text(&raw_text);
            if !cleaned.is_empty() {
                if let Some(dto) = self.store.add_text(cleaned) {
                    println!("[ClipStack] Texto guardado (id={}): {}", dto.id, dto.text_preview);
                    let _ = self.app_handle.emit("clipboard-updated", dto);
                }
                return;
            }
        }

        // 2. Si no hubo texto, intentar leer imagen (capturas o "Copiar imagen")
        if let Ok(img) = clipboard.get_image() {
            let width = img.width as u32;
            let height = img.height as u32;

            if let Some(rgba) = RgbaImage::from_raw(width, height, img.bytes.into_owned()) {
                let dyn_img = DynamicImage::ImageRgba8(rgba);

                // Comprimir imagen completa a PNG para ahorrar RAM
                let mut png_bytes = Vec::new();
                if dyn_img
                    .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
                    .is_err()
                {
                    return;
                }

                // Crear miniatura ligera (máx 480x360) para mostrar en la interfaz HTML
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

                if let Some(dto) = self.store.add_image(png_bytes, thumbnail_base64, width, height) {
                    println!("[ClipStack] Imagen guardada (id={}): {}x{}", dto.id, width, height);
                    let _ = self.app_handle.emit("clipboard-updated", dto);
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