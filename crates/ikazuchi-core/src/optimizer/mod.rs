pub mod astro;
pub mod css;
pub mod html;
pub mod javascript;
pub mod json;
pub mod result;
pub mod svelte;
mod tree_sitter_utils;
pub mod vue;

use std::borrow::Cow;

use crate::{error::AppError, optimizer::result::OptimizationResult};

pub fn optimize(content: &str, extension: &str) -> Result<OptimizationResult, AppError> {
    let ext: Cow<'_, str> = if extension.bytes().any(|b| b.is_ascii_uppercase()) {
        Cow::Owned(extension.to_ascii_lowercase())
    } else {
        Cow::Borrowed(extension)
    };

    let output = match ext.as_ref() {
        "html" | "htm" => html::optimize(content)?,
        "css" => css::optimize(content)?,
        "json" => json::optimize(content)?,
        "js" | "mjs" | "cjs" | "ts" | "tsx" | "jsx" => javascript::optimize(content, ext.as_ref())?,
        "vue" => vue::optimize(content)?,
        "astro" => astro::optimize(content)?,
        "svelte" => svelte::optimize(content)?,
        _ => {
            return Err(AppError::new(
                "UNSUPPORTED_FORMAT",
                format!("Optimization is not available for .{ext} yet."),
            ));
        }
    };

    Ok(OptimizationResult::new(output, content.len(), ext.as_ref()))
}
