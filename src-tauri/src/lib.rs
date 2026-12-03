pub mod commands;
pub mod control;
pub mod group;
pub mod guard;
pub mod insights;
pub mod knowledge;
pub mod monitor;
pub mod snapshot;
pub mod tray;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = AppState::new().expect("memwise can't read system information");
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(state)
        .setup(|app| {
            // A missing tray (some Linux desktops) must not stop the app.
            if let Err(e) = tray::install(app.handle()) {
                eprintln!("memwise: no tray icon: {e}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::snapshot,
            commands::quit_app
        ])
        .run(tauri::generate_context!())
        .expect("error while running memwise");
}
