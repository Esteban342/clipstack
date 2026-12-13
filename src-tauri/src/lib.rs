mod clipboard;
mod commands;
mod input;
mod storage;

use clipboard::listener::start_clipboard_listener;
use input::hotkeys::register_global_shortcuts;
use std::sync::Arc;
use storage::manager::ClipboardStore;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let store = Arc::new(ClipboardStore::new());
    let store_for_listener = Arc::clone(&store);

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(store)
        .setup(move |app| {
            start_clipboard_listener(store_for_listener, app.handle().clone());

            #[cfg(desktop)]
            if let Err(err) = register_global_shortcuts(app.handle()) {
                eprintln!("[ClipStack] No se pudo registrar Alt+V: {err}");
            }

            println!("[ClipStack] Listo en segundo plano. Presiona Alt + V para abrir/ocultar.");
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::Focused(false) = event {
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            commands::get_clips,
            commands::paste_clip
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}