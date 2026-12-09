use thiserror::Error;
use toml::Value;

#[derive(Error, Debug, PartialEq, Eq)]
#[error("could not find pattern {pattern}")]
pub struct PatternNotFound {
    pub pattern: String,
}

/// Follows a dotted path (`package.version`) into `value`; a numeric segment
/// indexes an array (`bin.0.name`). An empty pattern, or `.`, returns the
/// whole value.
pub fn extract_pattern<'a>(value: &'a Value, pattern: &str) -> Result<&'a Value, PatternNotFound> {
    let pattern = pattern.trim_start_matches('.');
    if pattern.is_empty() {
        return Ok(value);
    }
    pattern
        .split('.')
        .try_fold(value, |acc, key| match acc {
            Value::Array(items) => index(key).and_then(|i| items.get(i)),
            _ => acc.get(key),
        })
        .ok_or_else(|| PatternNotFound {
            pattern: pattern.to_string(),
        })
}

/// A segment indexes an array only when written as a plain decimal: `0`, `12`,
/// not `+1` or `01`, which `usize::from_str` would accept.
fn index(segment: &str) -> Option<usize> {
    let plain = segment.bytes().all(|b| b.is_ascii_digit())
        && (segment == "0" || !segment.starts_with('0'));
    if plain { segment.parse().ok() } else { None }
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
    fn numeric_segment_indexes_arrays() {
        let doc: Value = toml::from_str(
            r#"
            [[bin]]
            name = "a"
            [[bin]]
            name = "b"
            "#,
        )
        .unwrap();
        assert_eq!(
            extract_pattern(&doc, "bin.1.name").unwrap(),
            &Value::String("b".to_string())
        );
        assert!(extract_pattern(&doc, "bin.2.name").is_err());
        assert!(extract_pattern(&doc, "bin.x").is_err());
        assert!(extract_pattern(&doc, "bin.+1").is_err());
        assert!(extract_pattern(&doc, "bin.01").is_err());
        assert!(extract_pattern(&doc, "bin.").is_err());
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
