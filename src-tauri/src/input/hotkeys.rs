use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow};
use tauri_plugin_global_shortcut::{Code, Modifiers, ShortcutState};

pub fn register_global_shortcuts(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    app.plugin(
        tauri_plugin_global_shortcut::Builder::new()
            .with_shortcuts(["alt+v"])?
            .with_handler(|app_handle, shortcut, event| {
                if event.state == ShortcutState::Pressed
                    && shortcut.matches(Modifiers::ALT, Code::KeyV)
                {
                    toggle_popup(app_handle);
                }
            })
            .build(),
    )?;

    Ok(())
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

    // Evitar que la ventana quede cortada en los bordes de la pantalla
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