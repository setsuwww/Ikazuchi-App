use serde::Serialize;

#[derive(Serialize)]
pub struct AppInfo {
    name: &'static str,
    version: &'static str,
    engine: &'static str,
}

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    AppInfo {
        name: "Ikazuchi",
        version: env!("CARGO_PKG_VERSION"),
        engine: "Rust",
    }
}
