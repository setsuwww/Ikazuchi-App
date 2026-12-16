use crate::engine::optimizer::vue::optimize;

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
