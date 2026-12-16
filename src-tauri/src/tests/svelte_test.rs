use crate::engine::optimizer::svelte::optimize;

#[test]
fn parses_valid_svelte_component() {
    let input = r#"
<script>
    let count = 0;
</script>

<button>{count}</button>
"#;

    assert!(optimize(input).is_ok());
}

#[test]
fn optimizes_svelte_javascript() {
    let input = r#"
<script>
function greet() {
    console.log("Hello Svelte");
}
</script>

<h1>Hello</h1>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("<script>"));
    assert!(output.contains("console.log"));
    assert!(output.len() < input.len());
}

#[test]
fn optimizes_svelte_css() {
    let input = r#"
<style>
.container {
    color: red;
    margin: 0px;
}
</style>

<div class="container">Hello</div>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("<style>"));
    assert!(output.contains("color:red"));
    assert!(output.contains("</style>"));
}

#[test]
fn preserves_svelte_template_expressions() {
    let input = r#"
<script>
let name = "Ikazuchi";
</script>

<h1>Hello {name}</h1>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("{name}"));
    assert!(output.contains("<h1>"));
}

#[test]
fn preserves_svelte_control_flow() {
    let input = r#"
<script>
let visible = true;
let items = ["HTML", "CSS"];
</script>

{#if visible}
    {#each items as item}
        <p>{item}</p>
    {/each}
{:else}
    <p>Hidden</p>
{/if}
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("{#if"));
    assert!(output.contains("{#each"));
    assert!(output.contains("{/each}"));
    assert!(output.contains("{/if}"));
}

#[test]
fn preserves_svelte_reactivity() {
    let input = r#"
<script>
let count = $state(0);
let doubled = $derived(count * 2);
</script>

<button onclick={() => count++}>
    {doubled}
</button>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("$state"));
    assert!(output.contains("$derived"));
    assert!(output.contains("onclick"));
}

#[test]
fn preserves_script_attributes() {
    let input = r#"
<script lang="ts">
let count: number = 0;
</script>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains(r#"lang="ts""#));
    assert!(output.contains("count: number"));
}

#[test]
fn preserves_style_attributes() {
    let input = r#"
<style global>
.container {
    color: red;
}
</style>
"#;

    let output = optimize(input).unwrap();

    assert!(output.contains("<style global>"));
    assert!(output.contains("color: red;"));
}

#[test]
fn preserves_empty_component() {
    let input = "";

    let output = optimize(input).unwrap();

    assert_eq!(output, input);
}
