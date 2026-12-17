use std::borrow::Cow;

use vue_sfc::{parse, Section};

use crate::{
    error::AppError,
    optimizer::{css, javascript},
};

pub fn optimize(content: &str) -> Result<String, AppError> {
    let sections = parse(content).map_err(|error| {
        AppError::new(
            "VUE_PARSE_FAILED",
            format!("Failed to parse Vue SFC: {error:?}"),
        )
    })?;

    let mut output = String::with_capacity(content.len());

    for section in sections {
        match section {
            Section::Block(mut block) => {
                let name = block.name.to_string();

                let get_attribute = |key: &str| {
                    block
                        .attributes
                        .iter()
                        .find(|(attribute_name, _)| attribute_name.to_string() == key)
                        .and_then(|(_, value)| value.as_ref().map(|value| value.to_string()))
                };

                let has_src = block
                    .attributes
                    .iter()
                    .any(|(attribute_name, _)| attribute_name.to_string() == "src");

                let lang = get_attribute("lang");

                let optimized_content = match name.as_str() {
                    "script" if !has_src => {
                        let extension = match lang.as_deref() {
                            None | Some("js") => Some("js"),
                            Some("ts") => Some("ts"),
                            Some("jsx") => Some("jsx"),
                            Some("tsx") => Some("tsx"),
                            Some(_) => None,
                        };

                        match extension {
                            Some(extension) => javascript::optimize(&block.content, extension)?,
                            None => block.content.to_string(),
                        }
                    }

                    "style" if !has_src => match lang.as_deref() {
                        None | Some("css") => css::optimize(&block.content)?,
                        Some(_) => block.content.to_string(),
                    },

                    _ => block.content.to_string(),
                };

                block.content = Cow::Owned(optimized_content);

                output.push_str(&block.to_string());
            }

            Section::Raw(raw) => {
                output.push_str(&raw.to_string());
            }
        }
    }

    Ok(output)
}
