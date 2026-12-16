use crate::engine::simplify::{self, result::SimplifyResult};

#[tauri::command]
pub async fn simplify_code(code: String, extension: String) -> Result<SimplifyResult, String> {
    tauri::async_runtime::spawn_blocking(move || simplify::simplify(&code, &extension))
        .await
        .map_err(|error| format!("Simplification task failed: {error}"))?
        .map_err(|error| error.to_string())
}
