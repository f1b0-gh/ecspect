//! Derived Nickel documents, never a second maintained authoring format.
use crate::Error;
use serde_json::Value;

fn string(value: &str, out: &mut String) {
    out.push('"');
    for c in value.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '%' => out.push_str("\\%"),
            c if c.is_control() => out.push_str(&format!("\\u{{{:x}}}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
}
fn emit(value: &Value, out: &mut String) {
    match value {
        Value::Object(fields) => {
            out.push('{');
            for (name, value) in fields {
                string(name, out);
                out.push('=');
                emit(value, out);
                out.push(',');
            }
            out.push('}');
        }
        Value::Array(items) => {
            out.push('[');
            for item in items {
                emit(item, out);
                out.push(',');
            }
            out.push(']');
        }
        Value::String(value) => string(value, out),
        value => out.push_str(&value.to_string()),
    }
}
pub(super) fn nickel(value: &Value) -> Result<Vec<u8>, Error> {
    crate::validation::selection::source_hash(value)?;
    let mut out = String::new();
    emit(value, &mut out);
    out.push('\n');
    Ok(out.into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_preserves_literal_keys_strings_and_exact_numbers() -> Result<(), Error> {
        let value = serde_json::json!({"a.b": [null, true, 18446744073709551615_u64, -9223372036854775808_i64, 1.5], "%{bad}": "\"\\\n\0\u{1f}%{import \"bad.ncl\"}é"});
        let bytes = nickel(&value)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| Error::Invalid(e.to_string()))?;
        assert_eq!(crate::evaluate_expression(text)?, value);
        Ok(())
    }
}
