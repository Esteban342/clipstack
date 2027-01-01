use crate::input::paster::swap_live_clip;
use crate::storage::manager::ClipboardStore;
use crate::storage::settings::SettingsStore;
use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

static ACTION_RUNNING: AtomicBool = AtomicBool::new(false);

fn parse_shortcut(raw: &str) -> Option<Shortcut> {
    let cleaned = raw.replace(' ', "");
    Shortcut::from_str(&cleaned).ok()
}

pub fn register_global_shortcuts(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_handler(move |app_handle, shortcut, event| {
                if event.state != ShortcutState::Pressed {
                    return;
                }

                if app_handle.state::<Arc<ClipboardStore>>().is_paused() {
                    return;
                }

                let cfg = app_handle.state::<Arc<SettingsStore>>().get().hotkeys;

                if parse_shortcut(&cfg.toggle).is_some_and(|s| &s == shortcut) {
                    toggle_popup(app_handle);
                    return;
                }

                let delta = if parse_shortcut(&cfg.prev).is_some_and(|s| &s == shortcut) {
                    Some(-1)
                } else if parse_shortcut(&cfg.next).is_some_and(|s| &s == shortcut) {
                    Some(1)
                } else {
                    None
                };

                if let Some(step) = delta {
                    if ACTION_RUNNING
                        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
                        .is_err()
                    {
                        return;
                    }

                    let handle = app_handle.clone();
                    std::thread::spawn(move || {
                        ensure_popup_hidden(&handle);
                        let store = Arc::clone(handle.state::<Arc<ClipboardStore>>().inner());
                        let settings = Arc::clone(handle.state::<Arc<SettingsStore>>().inner());
                        if let Err(err) = swap_live_clip(step, &store, &settings) {
                            eprintln!("[ClipStack] Error al cambiar en vivo: {err}");
                        }
                        std::thread::sleep(Duration::from_millis(90));
                        ACTION_RUNNING.store(false, Ordering::SeqCst);
                    });
                }
            })
            .build(),
    )?;

    if let Err(err) = reload_shortcuts(app) {
        eprintln!("[ClipStack] Aviso al registrar atajos: {err}");
    }

    Ok(())
}

/// Desregistra los atajos anteriores y registra los nuevos al instante sin reiniciar
pub fn reload_shortcuts(app: &AppHandle) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let cfg = app.state::<Arc<SettingsStore>>().get().hotkeys;
    let items = [
        ("Abrir/cerrar", &cfg.toggle),
        ("Anterior", &cfg.prev),
        ("Siguiente", &cfg.next),
    ];

    for (label, raw) in items {
        let shortcut = parse_shortcut(raw)
            .ok_or_else(|| format!("Atajo inválido para {label}: {raw}"))?;
        gs.register(shortcut)
            .map_err(|e| format!("No se pudo registrar {label} ({raw}): {e}"))?;
    }

    println!(
        "[ClipStack] Atajos activos: {} | {} | {}",
        cfg.toggle, cfg.prev, cfg.next
    );
    Ok(())
}

fn ensure_popup_hidden(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main")
        && window.is_visible().unwrap_or(false)
    {
        let _ = window.hide();
        std::thread::sleep(Duration::from_millis(60));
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

    if let Ok(monitors) = window.available_monitors()
        && let Some(monitor) = monitors.into_iter().find(|m| {
            let pos = m.position();
            let size = m.size();
            let mx = pos.x as f64;
            let my = pos.y as f64;
            let mw = size.width as f64;
            let mh = size.height as f64;
            cursor.x >= mx && cursor.x < mx + mw && cursor.y >= my && cursor.y < my + mh
        })
    {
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

    let _ = window.set_position(PhysicalPosition::new(target_x, target_y));
}