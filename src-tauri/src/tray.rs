use crate::input::hotkeys::toggle_popup;
use crate::storage::manager::ClipboardStore;
use std::sync::Arc;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

pub fn setup_tray(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);
    let autostart_label = if autostart_enabled {
        "✓ Iniciar con Windows"
    } else {
        "Iniciar con Windows"
    };

    let open_item = MenuItemBuilder::with_id("open", "Abrir ClipStack").build(app)?;
    let pause_item = MenuItemBuilder::with_id("pause", "Pausar ClipStack").build(app)?;
    let autostart_item = MenuItemBuilder::with_id("autostart", autostart_label).build(app)?;
    let clear_item = MenuItemBuilder::with_id("clear", "Vaciar historial").build(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", "Salir").build(app)?;

    let menu = MenuBuilder::new(app)
        .item(&open_item)
        .item(&pause_item)
        .item(&autostart_item)
        .item(&clear_item)
        .separator()
        .item(&quit_item)
        .build()?;

    let pause_handle = pause_item.clone();
    let autostart_handle = autostart_item.clone();

    let mut builder = TrayIconBuilder::with_id("main-tray")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("ClipStack — Activo (Alt+V)")
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            "open" => {
                toggle_popup(app_handle);
            }
            "pause" => {
                let store = app_handle.state::<Arc<ClipboardStore>>();
                let paused = store.toggle_paused();
                let label = if paused {
                    "▶ Reanudar ClipStack"
                } else {
                    "Pausar ClipStack"
                };
                let _ = pause_handle.set_text(label);

                if let Some(tray) = app_handle.tray_by_id("main-tray") {
                    let tip = if paused {
                        "ClipStack — Pausado"
                    } else {
                        "ClipStack — Activo (Alt+V)"
                    };
                    let _ = tray.set_tooltip(Some(tip));
                }
                println!(
                    "[ClipStack] {}",
                    if paused {
                        "Pausado desde la bandeja"
                    } else {
                        "Reanudado desde la bandeja"
                    }
                );
            }
            "autostart" => {
                let manager = app_handle.autolaunch();
                let currently_enabled = manager.is_enabled().unwrap_or(false);
                let result = if currently_enabled {
                    manager.disable()
                } else {
                    manager.enable()
                };

                match result {
                    Ok(()) => {
                        let now_enabled = !currently_enabled;
                        let label = if now_enabled {
                            "✓ Iniciar con Windows"
                        } else {
                            "Iniciar con Windows"
                        };
                        let _ = autostart_handle.set_text(label);
                        println!(
                            "[ClipStack] Inicio automático con Windows: {}",
                            if now_enabled {
                                "ACTIVADO"
                            } else {
                                "DESACTIVADO"
                            }
                        );
                    }
                    Err(err) => {
                        eprintln!("[ClipStack] Error cambiando inicio automático: {err}");
                    }
                }
            }
            "clear" => {
                let store = app_handle.state::<Arc<ClipboardStore>>();
                store.clear_all();
                let _ = app_handle.emit("clipboard-cleared", ());
                println!("[ClipStack] Historial vaciado");
            }
            "quit" => {
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_popup(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}