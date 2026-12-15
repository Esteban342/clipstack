use crate::storage::manager::{ClipKind, ClipboardStore, StoredClip};
use arboard::{Clipboard, ImageData};
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;
use tauri::WebviewWindow;

#[cfg(target_os = "windows")]
fn is_alt_pressed() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_MENU};
    unsafe { (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0 }
}

#[cfg(not(target_os = "windows"))]
fn is_alt_pressed() -> bool {
    false
}

fn write_clip_to_clipboard(clip: &StoredClip, store: &Arc<ClipboardStore>) -> Result<(), String> {
    let mut clipboard =
        Clipboard::new().map_err(|e| format!("No se pudo abrir el portapapeles: {e}"))?;

    match clip.kind {
        ClipKind::Text => {
            let text = clip.text.clone().unwrap_or_default();
            store.ignore_changes_for(Duration::from_millis(550));
            if let Err(err) = clipboard.set_text(text) {
                store.ignore_changes_for(Duration::ZERO);
                return Err(format!("No se pudo copiar el texto al portapapeles: {err}"));
            }
        }
        ClipKind::Image => {
            let png_bytes = clip
                .image_png
                .as_deref()
                .ok_or_else(|| String::from("La imagen guardada está vacía"))?;
            let dyn_img = image::load_from_memory(png_bytes)
                .map_err(|e| format!("Error al decodificar PNG: {e}"))?;
            let rgba = dyn_img.to_rgba8();
            let img_data = ImageData {
                width: rgba.width() as usize,
                height: rgba.height() as usize,
                bytes: Cow::Owned(rgba.into_raw()),
            };

            store.ignore_changes_for(Duration::from_millis(550));
            if let Err(err) = clipboard.set_image(img_data) {
                store.ignore_changes_for(Duration::ZERO);
                return Err(format!("No se pudo copiar la imagen al portapapeles: {err}"));
            }
        }
    }

    Ok(())
}

/// Pegado desde la ventana visual de ClipStack (Alt + V)
pub fn paste_clip_by_id(
    id: u64,
    store: &Arc<ClipboardStore>,
    window: &WebviewWindow,
) -> Result<(), String> {
    let clip = store
        .get_by_id(id)
        .ok_or_else(|| format!("No se encontró el elemento con id {id}"))?;

    write_clip_to_clipboard(&clip, store)?;

    let _ = window.hide();
    std::thread::sleep(Duration::from_millis(65));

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

/// Cambio en vivo súper rápido (~75 ms) en una sola secuencia sin soltar Ctrl entre Z y V
pub fn swap_live_clip(delta: isize, store: &Arc<ClipboardStore>) -> Result<(), String> {
    let Some((index, clip)) = store.step_and_get(delta) else {
        return Ok(());
    };

    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("No se pudo iniciar simulador de teclado: {e}"))?;

    let alt_was_down = is_alt_pressed();

    enigo
        .key(Key::Control, Press)
        .map_err(|e| format!("Error presionando Ctrl: {e}"))?;

    if alt_was_down {
        let _ = enigo.key(Key::Alt, Release);
    }

    enigo
        .key(Key::Unicode('z'), Click)
        .map_err(|e| format!("Error presionando Z: {e}"))?;

    std::thread::sleep(Duration::from_millis(30));

    write_clip_to_clipboard(&clip, store)?;

    std::thread::sleep(Duration::from_millis(20));

    enigo
        .key(Key::Unicode('v'), Click)
        .map_err(|e| format!("Error presionando V: {e}"))?;

    // Si tu dedo sigue apretando Alt para dar otro toque a la flecha, lo restauramos antes de soltar Ctrl
    if is_alt_pressed() {
        let _ = enigo.key(Key::Alt, Press);
    }

    enigo
        .key(Key::Control, Release)
        .map_err(|e| format!("Error soltando Ctrl: {e}"))?;

    println!(
        "[ClipStack] Cambio en vivo -> #{} ({})",
        index + 1,
        clip.to_dto().text_preview
    );

    Ok(())
}

/// Pega directamente la posición 1..5 del almacén sin abrir la ventana
pub fn paste_slot_direct(slot: usize, store: &Arc<ClipboardStore>) -> Result<(), String> {
    let Some(clip) = store.get_by_slot(slot) else {
        return Ok(());
    };

    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("No se pudo iniciar simulador de teclado: {e}"))?;

    write_clip_to_clipboard(&clip, store)?;
    std::thread::sleep(Duration::from_millis(20));

    let alt_was_down = is_alt_pressed();

    enigo
        .key(Key::Control, Press)
        .map_err(|e| format!("Error presionando Ctrl: {e}"))?;

    if alt_was_down {
        let _ = enigo.key(Key::Alt, Release);
    }

    enigo
        .key(Key::Unicode('v'), Click)
        .map_err(|e| format!("Error presionando V: {e}"))?;

    if is_alt_pressed() {
        let _ = enigo.key(Key::Alt, Press);
    }

    enigo
        .key(Key::Control, Release)
        .map_err(|e| format!("Error soltando Ctrl: {e}"))?;

    println!(
        "[ClipStack] Pegado directo #{} ({})",
        slot,
        clip.to_dto().text_preview
    );

    Ok(())
}