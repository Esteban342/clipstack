mod clipboard;
mod commands;
mod input;
mod storage;
mod tray;

use clipboard::listener::start_clipboard_listener;
use input::hotkeys::register_global_shortcuts;
use std::sync::Arc;
use storage::manager::ClipboardStore;
use storage::settings::SettingsStore;
use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;
use tray::setup_tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .setup(|app| {
            let (store, settings) = match app.path().app_local_data_dir() {
                Ok(dir) => (
                    Arc::new(ClipboardStore::with_persistence(dir.clone())),
                    Arc::new(SettingsStore::with_persistence(dir)),
                ),
                Err(err) => {
                    eprintln!("[ClipStack] No se pudo obtener AppData, usando solo memoria: {err}");
                    (
                        Arc::new(ClipboardStore::new()),
                        Arc::new(SettingsStore::new()),
                    )
                }
            };

            app.manage(Arc::clone(&store));
            app.manage(Arc::clone(&settings));
            start_clipboard_listener(store, Arc::clone(&settings), app.handle().clone());

            #[cfg(desktop)]
            if let Err(err) = register_global_shortcuts(app.handle()) {
                eprintln!("[ClipStack] No se pudo registrar atajos: {err}");
            }

            #[cfg(desktop)]
            if let Err(err) = setup_tray(app.handle()) {
                eprintln!("[ClipStack] No se pudo crear ícono de bandeja: {err}");
            }

            println!("[ClipStack] Listo en segundo plano. Presiona Alt + V para abrir/ocultar.");
            Ok(())
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::Focused(false) => {
                let _ = window.hide();
            }
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                let _ = window.hide();
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_clips,
            commands::paste_clip,
            commands::paste_multiple_clips,
            commands::toggle_pin_clip,
            commands::delete_clip,
            commands::rename_clip,
            commands::copy_ocr_text,
            commands::get_settings,
            commands::save_settings,
            commands::get_autostart,
            commands::set_autostart,
            commands::clear_everything
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}