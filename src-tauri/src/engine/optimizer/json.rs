use crate::engine::error::AppError;

pub fn optimize(content: &str) -> Result<String, AppError> {
    let value: serde_json::Value = serde_json::from_str(content)
        .map_err(|error| AppError::new("JSON_PARSE_FAILED", format!("Invalid JSON: {error}")))?;

    serde_json::to_string(&value).map_err(|error| {
        AppError::new(
            "JSON_SERIALIZE_FAILED",
            format!("Failed to serialize JSON: {error}"),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
