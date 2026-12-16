use crate::engine::optimizer::optimize;

#[test]
fn rejects_unsupported_extensions() {
    let result = optimize("hello", "txt");

    assert!(result.is_err());
}

#[test]
fn returns_optimization_statistics() {
    let result = optimize(r#"{ "a": 1 }"#, "json").unwrap();

    assert_eq!(result.format, "json");
    assert!(result.optimized_size < result.original_size);
    assert!(result.saved_bytes > 0);
}

#[test]
fn optimizes_astro_files() {
    let input = r#"---
const title = "Ikazuchi";
---
<h1>{title}</h1>
"#;

    let result = optimize(input, "astro").unwrap();

    assert_eq!(result.format, "astro");
    assert!(result.output.contains("<h1>{title}</h1>"));
}

#[test]
fn optimizes_svelte_files() {
    let input = r#"
<script>
function greet() {
    console.log("Hello");
}
</script>
"#;

    let result = optimize(input, "svelte").unwrap();

    assert_eq!(result.format, "svelte");
    assert!(result.output.len() < input.len());
}
