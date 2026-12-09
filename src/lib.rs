use thiserror::Error;
use toml::Value;

#[derive(Error, Debug, PartialEq, Eq)]
#[error("could not find pattern {pattern}")]
pub struct PatternNotFound {
    pub pattern: String,
}

/// Follows a dotted path (`package.version`) into `value`. An empty pattern,
/// or `.`, returns the whole value.
pub fn extract_pattern<'a>(value: &'a Value, pattern: &str) -> Result<&'a Value, PatternNotFound> {
    let pattern = pattern.trim_start_matches('.');
    if pattern.is_empty() {
        return Ok(value);
    }
    pattern
        .split('.')
        .try_fold(value, |acc, key| acc.get(key))
        .ok_or_else(|| PatternNotFound {
            pattern: pattern.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> Value {
        toml::from_str(
            r#"
            [package]
            test = "test"
            [package2]
            test2 = "test2"
            "#,
        )
        .unwrap()
    }

    #[test]
    fn extracts_nested_key() {
        assert_eq!(
            extract_pattern(&doc(), "package.test").unwrap(),
            &Value::String("test".to_string())
        );
    }

    #[test]
    fn leading_dot_is_ignored() {
        assert_eq!(
            extract_pattern(&doc(), ".package2.test2").unwrap(),
            &Value::String("test2".to_string())
        );
    }

    #[test]
    fn empty_or_dot_returns_root() {
        let doc = doc();
        assert_eq!(extract_pattern(&doc, "").unwrap(), &doc);
        assert_eq!(extract_pattern(&doc, ".").unwrap(), &doc);
    }

    #[test]
    fn missing_key_errors() {
        assert_eq!(
            extract_pattern(&doc(), "package.test2")
                .unwrap_err()
                .to_string(),
            "could not find pattern package.test2"
        );
    }
}
