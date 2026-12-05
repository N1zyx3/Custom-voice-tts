#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod audio_engine;
mod commands;
mod custom_voice;
mod voice_synthesis;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::get_supported_formats,
            commands::validate_files,
            commands::synthesize,
            commands::read_audio,
            commands::save_project,
            commands::load_projects,
            commands::delete_project,
            commands::export_audio,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
