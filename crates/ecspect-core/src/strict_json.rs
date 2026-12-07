//! Bounded compatibility projection; native plans consume RawDocument directly.
use crate::{Error, raw_document::RawDocument};
use serde_json::Value;
pub(crate) fn parse(bytes: &[u8]) -> Result<Value, Error> {
    RawDocument::parse(bytes)?.to_value_exact()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_duplicate_decoded_keys_at_every_depth() {
        for text in [
            r#"{"a":1,"a":2}"#,
            r#"{"x":[{"user":1,"\u0075ser":2}]}"#,
            r#"{"x":1} {}"#,
        ] {
            assert!(parse(text.as_bytes()).is_err(), "accepted {text}");
        }
    }
    #[test]
    fn preserves_integer_bounds() -> Result<(), Error> {
        let value = parse(br#"{"lo":-9223372036854775808,"hi":18446744073709551615}"#)?;
        assert_eq!(value["lo"].as_i64(), Some(i64::MIN));
        assert_eq!(value["hi"].as_u64(), Some(u64::MAX));
        Ok(())
    }
    #[test]
    fn bounded_value_reader_refuses_lossy_numeric_tokens() {
        for raw in [
            "9007199254740993.1",
            "1.0000000000000001",
            "1e-400",
            "18446744073709551617",
        ] {
            let document = format!("{{\"a\":[{raw}]}}");
            assert!(parse(document.as_bytes()).is_err(), "accepted lossy {raw}");
        }
    }
}
