//Module definitions
mod audio;
mod auth;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
use std::sync::Mutex;

#[tauri::command]
fn greet(name: &str) -> Result<String, String> {
    println!("GREET CALLED {}", name);
    Ok(format!("Hello, {}! You've been greeted from Rust!", name))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(auth::commands::AuthState::new()))
        .manage(Mutex::new(audio::commands::AudioStreamerState::new()))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            audio::commands::start_streaming,
            audio::commands::stop_streaming,
            audio::commands::get_devices,
            auth::commands::authenticate,
            auth::commands::retrive_authentication
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
