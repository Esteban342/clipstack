use crate::input::paster::{paste_slot_direct, swap_live_clip};
use crate::storage::manager::ClipboardStore;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};
use tauri_plugin_global_shortcut::{
    Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState,
};

pub fn register_global_shortcuts(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(|app_handle, shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }

                if shortcut.matches(Modifiers::ALT, Code::KeyV) {
                    toggle_popup(app_handle);
                    return;
                }

                let delta = if shortcut.matches(Modifiers::ALT, Code::ArrowDown) {
                    Some(1)
                } else if shortcut.matches(Modifiers::ALT, Code::ArrowUp) {
                    Some(-1)
                } else {
                    None
                };

                if let Some(step) = delta {
                    let handle = app_handle.clone();
                    std::thread::spawn(move || {
                        ensure_popup_hidden(&handle);
                        let store = Arc::clone(handle.state::<Arc<ClipboardStore>>().inner());
                        if let Err(err) = swap_live_clip(step, &store) {
                            eprintln!("[ClipStack] Error al cambiar en vivo: {err}");
                        }
                    });
                    return;
                }

                let slot = if shortcut.matches(Modifiers::ALT, Code::Digit1) {
                    Some(1)
                } else if shortcut.matches(Modifiers::ALT, Code::Digit2) {
                    Some(2)
                } else if shortcut.matches(Modifiers::ALT, Code::Digit3) {
                    Some(3)
                } else if shortcut.matches(Modifiers::ALT, Code::Digit4) {
                    Some(4)
                } else if shortcut.matches(Modifiers::ALT, Code::Digit5) {
                    Some(5)
                } else {
                    None
                };

                if let Some(slot_num) = slot {
                    let handle = app_handle.clone();
                    std::thread::spawn(move || {
                        ensure_popup_hidden(&handle);
                        let store = Arc::clone(handle.state::<Arc<ClipboardStore>>().inner());
                        if let Err(err) = paste_slot_direct(slot_num, &store) {
                            eprintln!("[ClipStack] Error en pegado directo: {err}");
                        }
                    });
                }
            })
            .build(),
    )?;

    let shortcuts = [
        ("Alt+V", Shortcut::new(Some(Modifiers::ALT), Code::KeyV)),
        ("Alt+Abajo", Shortcut::new(Some(Modifiers::ALT), Code::ArrowDown)),
        ("Alt+Arriba", Shortcut::new(Some(Modifiers::ALT), Code::ArrowUp)),
        ("Alt+1", Shortcut::new(Some(Modifiers::ALT), Code::Digit1)),
        ("Alt+2", Shortcut::new(Some(Modifiers::ALT), Code::Digit2)),
        ("Alt+3", Shortcut::new(Some(Modifiers::ALT), Code::Digit3)),
        ("Alt+4", Shortcut::new(Some(Modifiers::ALT), Code::Digit4)),
        ("Alt+5", Shortcut::new(Some(Modifiers::ALT), Code::Digit5)),
    ];

    for (label, shortcut) in shortcuts {
        if let Err(err) = app.global_shortcut().register(shortcut) {
            eprintln!("[ClipStack] No se pudo registrar {label}: {err}");
        }
    }

    Ok(())
}

fn ensure_popup_hidden(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
            std::thread::sleep(Duration::from_millis(60));
        }
    }
}

pub fn toggle_popup(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        return;
    };

    let is_visible = window.is_visible().unwrap_or(false);
    if is_visible {
        let _ = window.hide();
    } else {
        position_near_cursor(&window);
        let _ = window.show();
        let _ = window.set_focus();
        let _ = app.emit("popup-opened", ());
    }
}

fn position_near_cursor(window: &WebviewWindow) {
    let Ok(cursor) = window.cursor_position() else {
        return;
    };
    let Ok(win_size) = window.outer_size() else {
        return;
    };

    let mut target_x = cursor.x as i32 + 12;
    let mut target_y = cursor.y as i32 + 12;

    if let Ok(monitors) = window.available_monitors() {
        if let Some(monitor) = monitors.into_iter().find(|m| {
            let pos = m.position();
            let size = m.size();
            let mx = pos.x as f64;
            let my = pos.y as f64;
            let mw = size.width as f64;
            let mh = size.height as f64;
            cursor.x >= mx && cursor.x < mx + mw && cursor.y >= my && cursor.y < my + mh
        }) {
            let mon_pos = monitor.position();
            let mon_size = monitor.size();
            let max_x = mon_pos.x + mon_size.width as i32 - win_size.width as i32 - 8;
            let max_y = mon_pos.y + mon_size.height as i32 - win_size.height as i32 - 8;

            if target_x > max_x {
                target_x = (cursor.x as i32 - win_size.width as i32 - 12).max(mon_pos.x + 8);
            }
            if target_y > max_y {
                target_y = (cursor.y as i32 - win_size.height as i32 - 12).max(mon_pos.y + 8);
            }
        }
    }

    let _ = window.set_position(PhysicalPosition::new(target_x, target_y));
}