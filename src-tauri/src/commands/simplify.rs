use crate::engine::simplify::{self, result::SimplifyResult};

#[tauri::command]
pub fn simplify_code(code: String, extension: String) -> Result<SimplifyResult, String> {
    simplify::simplify(&code, &extension).map_err(|error| error.to_string())
}
