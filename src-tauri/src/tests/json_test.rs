use crate::engine::optimizer::json::optimize;

#[test]
fn removes_json_whitespace() {
    let input = r#"
    {
        "name": "Ikazuchi",
        "version": 1
    }
    "#;

    let output = optimize(input).unwrap();

    assert_eq!(output, r#"{"name":"Ikazuchi","version":1}"#);
}

#[test]
fn rejects_invalid_json() {
    let result = optimize(r#"{"name": }"#);

    assert!(result.is_err());
}
