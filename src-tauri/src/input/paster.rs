use crate::storage::manager::{compute_rgb_fingerprint, ClipKind, ClipboardStore, StoredClip};
use crate::storage::settings::SettingsStore;
use arboard::{Clipboard, ImageData};
use enigo::{
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Settings,
};
use std::borrow::Cow;
use std::sync::Arc;
use std::time::Duration;
use tauri::WebviewWindow;

const VK_Q: u16 = 0x51;
const VK_W: u16 = 0x57;

#[cfg(target_os = "windows")]
fn is_key_down(vk: u16) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

#[cfg(target_os = "windows")]
fn is_alt_pressed() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_MENU;
    is_key_down(VK_MENU)
}

#[cfg(target_os = "windows")]
fn is_shift_pressed() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_SHIFT;
    is_key_down(VK_SHIFT)
}

#[cfg(target_os = "windows")]
fn wait_until_qw_released() {
    for _ in 0..40 {
        if !is_key_down(VK_Q) && !is_key_down(VK_W) {
            break;
        }
        std::thread::sleep(Duration::from_millis(8));
    }
}

#[cfg(not(target_os = "windows"))]
fn is_alt_pressed() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
fn is_shift_pressed() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
fn wait_until_qw_released() {}

fn write_clip_to_clipboard(clip: &StoredClip, store: &Arc<ClipboardStore>) -> Result<(), String> {
    let mut clipboard =
        Clipboard::new().map_err(|e| format!("No se pudo abrir el portapapeles: {e}"))?;

    match clip.kind {
        ClipKind::Text => {
            let text = clip.text.clone().unwrap_or_default();
            store.mark_internal_text(&text);
            if let Err(err) = clipboard.set_text(text) {
                store.ignore_changes_for(Duration::ZERO);
                return Err(format!("No se pudo copiar el texto al portapapeles: {err}"));
            }
            store.ignore_changes_for(Duration::from_millis(1200));
        }
        ClipKind::Image => {
            let png_bytes = clip
                .image_png
                .as_deref()
                .ok_or_else(|| String::from("La imagen guardada está vacía"))?;
            let dyn_img = image::load_from_memory(png_bytes)
                .map_err(|e| format!("Error al decodificar PNG: {e}"))?;
            let rgba = dyn_img.to_rgba8();
            let width = rgba.width();
            let height = rgba.height();
            let raw = rgba.into_raw();
            let fp = compute_rgb_fingerprint(width, height, &raw);

            let img_data = ImageData {
                width: width as usize,
                height: height as usize,
                bytes: Cow::Owned(raw),
            };

            store.mark_internal_image(width, height, fp);
            if let Err(err) = clipboard.set_image(img_data) {
                store.ignore_changes_for(Duration::ZERO);
                return Err(format!("No se pudo copiar la imagen al portapapeles: {err}"));
            }
            store.ignore_changes_for(Duration::from_millis(1200));
        }
    }

    Ok(())
}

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

/// Cambia en vivo el último elemento pegado esperando a que sueltes Q/W
/// y dando 100 ms para que Google Docs procese el Ctrl+Z limpio.
pub fn swap_live_clip(
    delta: isize,
    store: &Arc<ClipboardStore>,
    settings: &Arc<SettingsStore>,
) -> Result<(), String> {
    let should_undo = settings.is_live_undo_enabled() && store.has_recent_activity();

    let Some((index, clip)) = store.step_and_get(delta) else {
        return Ok(());
    };

    write_clip_to_clipboard(&clip, store)?;
    wait_until_qw_released();

    let mut enigo = Enigo::new(&Settings::default())
        .map_err(|e| format!("No se pudo iniciar simulador de teclado: {e}"))?;

    let alt_was_down = is_alt_pressed();
    let shift_was_down = is_shift_pressed();

    enigo
        .key(Key::Control, Press)
        .map_err(|e| format!("Error presionando Ctrl: {e}"))?;

    if alt_was_down {
        let _ = enigo.key(Key::Alt, Release);
    }
    if shift_was_down {
        let _ = enigo.key(Key::Shift, Release);
    }

    if alt_was_down || shift_was_down {
        std::thread::sleep(Duration::from_millis(8));
    }

    if should_undo {
        enigo
            .key(Key::Unicode('z'), Click)
            .map_err(|e| format!("Error presionando Z: {e}"))?;
        std::thread::sleep(Duration::from_millis(100));
    }

    enigo
        .key(Key::Unicode('v'), Click)
        .map_err(|e| format!("Error presionando V: {e}"))?;

    if is_alt_pressed() {
        let _ = enigo.key(Key::Alt, Press);
    }
    if is_shift_pressed() {
        let _ = enigo.key(Key::Shift, Press);
    }

    enigo
        .key(Key::Control, Release)
        .map_err(|e| format!("Error soltando Ctrl: {e}"))?;

    if should_undo {
        println!("[ClipStack] Cambio en vivo -> #{} (id={})", index + 1, clip.id);
    } else {
        println!(
            "[ClipStack] Pegado seguro (sin Ctrl+Z por inactividad) -> #{} (id={})",
            index + 1,
            clip.id
        );
    }

    Ok(())
}

/// Copia texto puro al portapapeles sin cerrar la ventana ni duplicarlo en el historial
pub fn copy_text_only(text: &str, store: &Arc<ClipboardStore>) -> Result<(), String> {
    let mut clipboard =
        Clipboard::new().map_err(|e| format!("No se pudo abrir el portapapeles: {e}"))?;
    store.mark_internal_text(text);
    if let Err(err) = clipboard.set_text(text.to_string()) {
        store.ignore_changes_for(Duration::ZERO);
        return Err(format!("No se pudo copiar el texto: {err}"));
    }
    store.ignore_changes_for(Duration::from_millis(1200));
    Ok(())
}
/// Une varios textos seleccionados en orden y los pega todos juntos
pub fn paste_multiple_texts(
    ids: &[u64],
    store: &Arc<ClipboardStore>,
    window: &WebviewWindow,
) -> Result<(), String> {
    let mut parts = Vec::new();
    for &id in ids {
        if let Some(clip) = store.get_by_id(id)
            && clip.kind == ClipKind::Text
            && let Some(text) = clip.text
        {
            parts.push(text);
        }
    }

    if parts.is_empty() {
        return Err(String::from("No hay textos válidos seleccionados"));
    }

    let joined = parts.join("\n");
    copy_text_only(&joined, store)?;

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