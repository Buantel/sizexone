#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod system;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(commands::AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::list_drives,
            commands::initial_path,
            commands::pick_folder,
            commands::start_scan,
            commands::cancel_scan,
            commands::get_insights,
            commands::get_orbit,
            commands::get_details,
            commands::search,
            commands::list_snapshots,
            commands::get_diff,
            commands::reveal,
            commands::recycle,
        ])
        .run(tauri::generate_context!())
        .expect("SizeXOne could not start");
}
