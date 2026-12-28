#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Creates the native shell around the shared frontend. Business rules remain in the Rust API/domain layers.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running Real Management");
}
