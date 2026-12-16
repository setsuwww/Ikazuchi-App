use crate::engine::optimizer::html::optimize;

#[test]
fn minifies_html_whitespace() {
    let input = "<div>   Hello   World   </div>";
    let output = optimize(input).unwrap();

    assert!(output.len() < input.len());
    assert!(output.contains("Hello"));
}

#[test]
fn preserves_comments() {
    let input = "<!-- important --><div>Content</div>";
    let output = optimize(input).unwrap();

    assert!(output.contains("<!-- important -->"));
}
