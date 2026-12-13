use std::borrow::Cow;

use vue_sfc::{Section, parse};

use crate::engine::{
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_vue_template() {
        let input = r#"
<template>
    <div class="app">
        Hello Vue
    </div>
</template>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<template>"));
        assert!(output.contains("</template>"));
        assert!(output.contains("Hello Vue"));
    }

    #[test]
    fn optimizes_vue_javascript() {
        let input = r#"
<script>
function greet() {
    console.log("Hello Vue");
}
</script>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<script>"));
        assert!(output.contains("console.log"));
        assert!(output.len() < input.len());
    }

    #[test]
    fn optimizes_vue_css() {
        let input = r#"
<style>
.container {
    color: red;
    margin: 0px;
}
</style>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<style>"));
        assert!(output.contains("color:red"));
        assert!(output.contains("</style>"));
    }

    #[test]
    fn preserves_vue_script_setup_attribute() {
        let input = r#"
<script setup>
const message = "Hello";
</script>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("<script setup>"));
        assert!(output.contains("const message"));
    }

    #[test]
    fn preserves_vue_directives_and_custom_blocks() {
        let input = r#"
<template>
    <div v-if="visible" v-for="item in items" :class="item.class" @click="select(item)">
        {{ item.name }}
    </div>
</template>

<i18n lang="json">
{
    "en": {
        "hello": "Hello"
    }
}
</i18n>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("v-if="));
        assert!(output.contains("v-for="));
        assert!(output.contains(":class="));
        assert!(output.contains("@click="));
        assert!(output.contains("<i18n"));
        assert!(output.contains("</i18n>"));
        assert!(output.contains("\"hello\""));
    }

    #[test]
    fn preserves_vue_style_attributes() {
        let input = r#"
<style scoped module>
.button {
    color: red;
}
</style>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains("scoped"));
        assert!(output.contains("module"));
        assert!(output.contains("color:red"));
    }

    #[test]
    fn preserves_external_script_source() {
        let input = r#"
<script src="./component.js"></script>
"#;

        let output = optimize(input).unwrap();

        assert!(output.contains(r#"src="./component.js""#));
    }
}
