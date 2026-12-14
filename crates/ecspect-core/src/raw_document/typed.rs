//! Bounded construction from native values without an encoded JSON intermediate.
use super::{Data, Limits, RawDocument, invalid};
use crate::{Error, json_number::ExactDecimal};
use std::{borrow::Cow, collections::BTreeMap};

/// Native values for the same exact arena used by JSON parsing and validation.
///
/// Containers are caller-owned and text is borrowed. Construction limits apply
/// to the resulting document, not to allocations made by the caller beforehand.
#[derive(Debug)]
pub enum TypedValue<'a> {
    Null,
    Bool(bool),
    Text(&'a str),
    I64(i64),
    U64(u64),
    Array(Vec<TypedValue<'a>>),
    Object(Vec<(&'a str, TypedValue<'a>)>),
}

impl<'a> RawDocument<'a> {
    /// Build a validation/publication document directly from native values.
    ///
    /// Text borrows its original source, independently of the lifetime of the
    /// supplied containers. Object keys and exact integer tokens are owned.
    /// `max_bytes` bounds the exact compact JSON size, including escaped text;
    /// no encoded document is allocated. Root depth is zero, as for parsing.
    ///
    /// # Errors
    /// Refuses duplicate keys, exceeded byte/node/depth limits, zero node limits,
    /// and depth limits above 128. An error returns no partial document.
    pub fn from_typed(value: &TypedValue<'a>, limits: Limits) -> Result<Self, Error> {
        if limits.max_nodes == 0 || limits.max_depth > 128 {
            return Err(invalid("JSON resource limit exceeded or invalid limits"));
        }
        let mut bytes = ByteBudget(limits.max_bytes);
        let mut arena = vec![Data::Null];
        let mut pending = vec![(0, value, 0_usize)];
        while let Some((id, value, depth)) = pending.pop() {
            if depth > limits.max_depth {
                return Err(invalid("JSON depth limit exceeded"));
            }
            let child_budget = limits.max_nodes.saturating_sub(arena.len());
            let mut child = |value| -> Result<usize, Error> {
                if arena.len() >= limits.max_nodes {
                    return Err(invalid("JSON node limit exceeded"));
                }
                let id = arena.len();
                arena.push(Data::Null);
                pending.push((id, value, depth + 1));
                Ok(id)
            };
            let data = match value {
                TypedValue::Null => {
                    bytes.charge(4)?;
                    Data::Null
                }
                TypedValue::Bool(value) => {
                    bytes.charge(if *value { 4 } else { 5 })?;
                    Data::Bool(*value)
                }
                TypedValue::Text(value) => {
                    bytes.text(value)?;
                    Data::String(Cow::Borrowed(value))
                }
                TypedValue::I64(value) => {
                    let token = value.to_string();
                    bytes.charge(token.len())?;
                    Data::Number {
                        token: Cow::Owned(token),
                        exact: ExactDecimal::from_i64(*value),
                    }
                }
                TypedValue::U64(value) => {
                    let token = value.to_string();
                    bytes.charge(token.len())?;
                    Data::Number {
                        token: Cow::Owned(token),
                        exact: ExactDecimal::from_u64(*value),
                    }
                }
                TypedValue::Array(values) => {
                    if values.len() > child_budget {
                        return Err(invalid("JSON node limit exceeded"));
                    }
                    bytes.charge(2)?;
                    bytes.charge(values.len().saturating_sub(1))?;
                    Data::Array(values.iter().map(child).collect::<Result<_, _>>()?)
                }
                TypedValue::Object(values) => {
                    if values.len() > child_budget {
                        return Err(invalid("JSON node limit exceeded"));
                    }
                    bytes.charge(2)?;
                    bytes.charge(values.len().saturating_sub(1))?;
                    let mut entries = BTreeMap::new();
                    for (key, value) in values {
                        bytes.text(key)?;
                        bytes.charge(1)?;
                        if entries.contains_key(*key) {
                            return Err(Error::Invalid(format!("duplicate JSON key: {key}")));
                        }
                        entries.insert((*key).to_owned(), child(value)?);
                    }
                    Data::Object(entries)
                }
            };
            arena[id] = data;
        }
        Ok(Self { arena })
    }
}

struct ByteBudget(usize);
impl ByteBudget {
    fn charge(&mut self, count: usize) -> Result<(), Error> {
        self.0 = self
            .0
            .checked_sub(count)
            .ok_or_else(|| invalid("JSON byte limit exceeded"))?;
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<(), Error> {
        self.charge(2)?;
        self.charge(text.len())?;
        for byte in text.bytes() {
            self.charge(match byte {
                b'"' | b'\\' | b'\x08' | b'\t' | b'\n' | b'\x0c' | b'\r' => 1,
                0..=31 => 5,
                _ => 0,
            })?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Limits, RawDocument, TypedValue};
    use crate::Error;

    #[test]
    fn typed_documents_use_the_existing_schema_rules_and_diagnostics() -> Result<(), Error> {
        use crate::{model::fields::FieldSchema, validation::SchemaCompiler};
        use std::collections::BTreeMap;

        let schema: FieldSchema = serde_json::from_str(
            r#"{
            "format_version": 1,
            "fields": {
                "@timestamp": {"required": true},
                "event.code": {"required": true, "allowed_values": ["ok"], "min_length": 2, "max_length": 2},
                "source.ip": {"required": true},
                "source.port": {"minimum": 1, "maximum": 65535}
            }
        }"#,
        )?;
        let plan = SchemaCompiler::new(BTreeMap::new())?.compile(schema)?;
        for (timestamp, code, ip, port, valid) in [
            ("2026-11-25T10:00:00Z", "ok", "192.0.2.1", 443, true),
            ("invalid", "bad", "not-an-ip", u64::MAX, false),
        ] {
            let input = TypedValue::Object(vec![
                ("@timestamp", TypedValue::Text(timestamp)),
                (
                    "event",
                    TypedValue::Object(vec![("code", TypedValue::Text(code))]),
                ),
                (
                    "source",
                    TypedValue::Object(vec![
                        ("ip", TypedValue::Text(ip)),
                        ("port", TypedValue::U64(port)),
                    ]),
                ),
            ]);
            let document = RawDocument::from_typed(&input, Limits::default())?;
            let encoded = serde_json::to_vec(&serde_json::json!({
                "@timestamp": timestamp, "event": {"code": code}, "source": {"ip": ip, "port": port}
            }))?;
            let parsed = RawDocument::parse(&encoded)?;
            let diagnostics = plan.validate(&document);
            assert_eq!(diagnostics.is_empty(), valid);
            assert_eq!(
                serde_json::to_value(diagnostics)?,
                serde_json::to_value(plan.validate(&parsed))?
            );
        }
        Ok(())
    }

    #[test]
    fn typed_values_preserve_exact_numbers_and_nested_structure() -> Result<(), Error> {
        let input = TypedValue::Object(vec![
            ("z", TypedValue::U64(u64::MAX)),
            (
                "a",
                TypedValue::Array(vec![
                    TypedValue::I64(i64::MIN),
                    TypedValue::Null,
                    TypedValue::Bool(false),
                    TypedValue::Text("escaped\n\"\\\u{0}é"),
                    TypedValue::Object(vec![]),
                    TypedValue::Array(vec![]),
                ]),
            ),
        ]);
        let document = RawDocument::from_typed(&input, Limits::default())?;
        let json = r#"{"a":[-9223372036854775808,null,false,"escaped\n\"\\\u0000é",{},[]],"z":18446744073709551615}"#;
        let parsed = RawDocument::parse(json.as_bytes())?;
        assert!(document.root().same_value(parsed.root()));
        assert_eq!(document.write_compact()?, parsed.write_compact()?);
        assert_eq!(document.to_value_exact()?, parsed.to_value_exact()?);
        Ok(())
    }

    #[test]
    fn typed_integer_boundaries_match_json_exact_decimals() -> Result<(), Error> {
        for value in [i64::MIN, -1000, -1, 0, 1, 1000, i64::MAX] {
            let typed = TypedValue::I64(value);
            let document = RawDocument::from_typed(&typed, Limits::default())?;
            let text = value.to_string();
            let parsed = RawDocument::parse(text.as_bytes())?;
            assert_eq!(document.root().number(), parsed.root().number());
            assert_eq!(document.root().number_token(), Some(text.as_str()));
        }
        for value in [0, 1, 1000, 1 << 63, u64::MAX] {
            let typed = TypedValue::U64(value);
            let document = RawDocument::from_typed(&typed, Limits::default())?;
            let text = value.to_string();
            let parsed = RawDocument::parse(text.as_bytes())?;
            assert_eq!(document.root().number(), parsed.root().number());
            assert_eq!(document.root().number_token(), Some(text.as_str()));
        }
        Ok(())
    }

    #[test]
    fn typed_scalar_and_empty_container_byte_limits_are_inclusive() -> Result<(), Error> {
        for (value, expected) in [
            (TypedValue::Null, "null"),
            (TypedValue::Bool(true), "true"),
            (TypedValue::Bool(false), "false"),
            (TypedValue::Text(""), r#""""#),
            (TypedValue::I64(i64::MIN), "-9223372036854775808"),
            (TypedValue::U64(u64::MAX), "18446744073709551615"),
            (TypedValue::Object(vec![]), "{}"),
            (TypedValue::Array(vec![]), "[]"),
        ] {
            let limits = Limits {
                max_bytes: expected.len(),
                max_nodes: 1,
                max_depth: 0,
            };
            assert_eq!(
                RawDocument::from_typed(&value, limits)?.write_compact()?,
                expected
            );
            assert!(
                RawDocument::from_typed(
                    &value,
                    Limits {
                        max_bytes: expected.len() - 1,
                        ..limits
                    }
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn typed_construction_enforces_exact_byte_node_and_depth_boundaries() -> Result<(), Error> {
        let input =
            TypedValue::Object(vec![("k", TypedValue::Array(vec![TypedValue::Text("\n")]))]);
        let limits = Limits {
            max_bytes: 12,
            max_nodes: 3,
            max_depth: 2,
        };
        assert_eq!(
            RawDocument::from_typed(&input, limits)?.write_compact()?,
            r#"{"k":["\n"]}"#
        );
        for smaller in [
            Limits {
                max_bytes: 11,
                ..limits
            },
            Limits {
                max_nodes: 2,
                ..limits
            },
            Limits {
                max_depth: 1,
                ..limits
            },
            Limits {
                max_nodes: 0,
                ..limits
            },
            Limits {
                max_depth: 129,
                ..limits
            },
        ] {
            assert!(RawDocument::from_typed(&input, smaller).is_err());
        }
        assert!(RawDocument::from_typed(&input, limits).is_ok());
        assert!(
            RawDocument::from_typed(
                &TypedValue::Null,
                Limits {
                    max_bytes: 4,
                    max_nodes: 1,
                    max_depth: 0
                }
            )
            .is_ok()
        );
        Ok(())
    }

    #[test]
    fn typed_byte_accounting_matches_json_escaping_for_all_control_bytes() -> Result<(), Error> {
        let text: String = (0..=31).map(char::from).chain("\"\\é🦀/".chars()).collect();
        let input = TypedValue::Object(vec![(&text, TypedValue::Text(&text))]);
        let encoded = serde_json::to_vec(&serde_json::json!({ &text: &text }))?;
        let limits = Limits {
            max_bytes: encoded.len(),
            ..Limits::default()
        };
        assert!(RawDocument::from_typed(&input, limits).is_ok());
        assert!(
            RawDocument::from_typed(
                &input,
                Limits {
                    max_bytes: encoded.len() - 1,
                    ..limits
                }
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    fn typed_duplicate_keys_are_rejected_without_changing_the_input() {
        let input =
            TypedValue::Object(vec![("key", TypedValue::Null), ("key", TypedValue::U64(1))]);
        assert!(
            matches!(RawDocument::from_typed(&input, Limits::default()), Err(Error::Invalid(message)) if message.contains("duplicate JSON key"))
        );
        assert!(
            RawDocument::from_typed(
                &TypedValue::Object(vec![("key", TypedValue::Null)]),
                Limits::default()
            )
            .is_ok()
        );
    }

    #[test]
    fn typed_text_borrows_the_source_without_retaining_containers() -> Result<(), Error> {
        let text = String::from("borrowed source");
        let document = {
            let input = TypedValue::Text(&text);
            RawDocument::from_typed(&input, Limits::default())?
        };
        let actual = document
            .root()
            .string()
            .ok_or_else(|| Error::Invalid("expected text".into()))?;
        assert_eq!(actual.as_ptr(), text.as_ptr());
        Ok(())
    }
}
