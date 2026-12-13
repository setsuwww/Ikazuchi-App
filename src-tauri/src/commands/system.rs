use serde::Serialize;

#[derive(Serialize)]
pub struct AppInfo {
    name: String,
    version: String,
    engine: String,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "Ikazuchi".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        engine: "Rust".into(),
    }
}
