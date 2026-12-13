use crate::storage::manager::{ClipKind, ClipboardStore};
use arboard::{Clipboard, ImageData};
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;
use tauri::WebviewWindow;

/// Coloca el clip elegido en el portapapeles de Windows,
/// oculta la ventana de ClipStack para devolver el foco a la app anterior
/// y simula un Ctrl + V limpio.
pub fn paste_clip_by_id(
    id: u64,
    store: &Arc<ClipboardStore>,
    window: &WebviewWindow,
) -> Result<(), String> {
    let clip = store
        .get_by_id(id)
        .ok_or_else(|| format!("No se encontró el elemento con id {id}"))?;

    let mut clipboard =
        Clipboard::new().map_err(|e| format!("No se pudo abrir el portapapeles: {e}"))?;

    match clip.kind {
        ClipKind::Text => {
            let text = clip.text.unwrap_or_default();
            store.set_ignore_next(true);
            if let Err(err) = clipboard.set_text(text) {
                store.set_ignore_next(false);
                return Err(format!("No se pudo copiar el texto al portapapeles: {err}"));
            }
        }
        ClipKind::Image => {
            let png_bytes = clip
                .image_png
                .ok_or_else(|| String::from("La imagen guardada está vacía"))?;
            let dyn_img = image::load_from_memory(&png_bytes)
                .map_err(|e| format!("Error al decodificar PNG: {e}"))?;
            let rgba = dyn_img.to_rgba8();
            let img_data = ImageData {
                width: rgba.width() as usize,
                height: rgba.height() as usize,
                bytes: Cow::Owned(rgba.into_raw()),
            };

            store.set_ignore_next(true);
            if let Err(err) = clipboard.set_image(img_data) {
                store.set_ignore_next(false);
                return Err(format!("No se pudo copiar la imagen al portapapeles: {err}"));
            }
        }
    }

    // Ocultar ClipStack para que Windows devuelva el foco a Chrome, Word, etc.
    let _ = window.hide();

    // Pausa breve (80 ms) para asegurar que Windows devolvió el foco antes de pegar
    std::thread::sleep(Duration::from_millis(80));

    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("No se pudo iniciar simulador de teclado: {e}"))?;

    enigo
        .key(Key::Control, Press)
        .map_err(|e| format!("Error presionando Ctrl: {e}"))?;
    enigo
        .key(Key::Unicode('v'), Click)
        .map_err(|e| format!("Error presionando V: {e}"))?;
    enigo
        .key(Key::Control, Release)
        .map_err(|e| format!("Error soltando Ctrl: {e}"))?;

    Ok(())
}