use super::*;
use crate::model::fields::{KeywordKind, KeywordSlot, LexicalPattern};
use std::sync::Arc;

pub(super) enum Representation {
    Normal,
    Dictionary,
    EpochMillis,
    DatePair,
    KeywordTuple(Vec<Slot>),
}
pub(super) struct Slot {
    pub(super) lexical: Option<Arc<lexical::Rule>>,
    pub(super) choices: Vec<String>,
    pub(super) kind: Option<KeywordKind>,
}
impl SchemaCompiler {
    pub(super) fn representation(
        &self,
        path: &str,
        kind: &str,
        many: bool,
        allowed: &[String],
        rule: &FieldRule,
    ) -> Result<Representation, Error> {
        let dictionary = self.dictionary(path, kind, many, rule)?;
        if rule.date_encoding.is_some()
            && (kind != "date"
                || rule.cardinality != Cardinality::Scalar
                || many
                || rule.date_pair
                || rule.raw_type.is_some()
                || rule.flattened_value.is_some()
                || rule.dictionary_values.is_some()
                || rule.keyword_tuple.is_some())
        {
            return Err(invalid(
                path,
                "epoch_millis requires an explicit scalar native date without competing representation",
            ));
        }
        if rule.date_pair
            && (kind != "date"
                || rule.cardinality != Cardinality::Native
                || many
                || rule.min_items.is_some()
                || rule.max_items.is_some())
        {
            return Err(invalid(
                path,
                "date_pair requires a native date cardinality without collection bounds",
            ));
        }
        if let Some(slots) = &rule.keyword_tuple {
            if slots.is_empty()
                || kind != "keyword"
                || rule.cardinality != Cardinality::Array
                || rule.min_items.is_some()
                || rule.max_items.is_some()
            {
                return Err(invalid(
                    path,
                    "keyword_tuple requires explicit array keyword slots without collection bounds",
                ));
            }
            let slots = slots
                .iter()
                .map(|slot| match slot {
                    KeywordSlot::Kind(kind) => Ok(Slot {
                        lexical: match kind {
                            KeywordKind::String => None,
                            KeywordKind::Uuid => Some(self.lexical.get(&LexicalPattern::Uuid)?),
                            KeywordKind::LongDecimal => {
                                Some(self.lexical.get(&LexicalPattern::LongDecimal)?)
                            }
                        },
                        choices: Vec::new(),
                        kind: Some(*kind),
                    }),
                    KeywordSlot::Choices(choices) => {
                        let values = &choices.allowed_values;
                        if values.is_empty()
                            || values.iter().collect::<BTreeSet<_>>().len() != values.len()
                            || (!allowed.is_empty() && values.iter().any(|v| !allowed.contains(v)))
                        {
                            return Err(invalid(
                                path,
                                "tuple choices require unique values in native vocabulary",
                            ));
                        }
                        Ok(Slot {
                            lexical: None,
                            choices: values.clone(),
                            kind: None,
                        })
                    }
                })
                .collect::<Result<_, Error>>()?;
            return Ok(Representation::KeywordTuple(slots));
        }
        Ok(if dictionary {
            Representation::Dictionary
        } else if rule.date_pair {
            Representation::DatePair
        } else if rule.date_encoding.is_some() {
            Representation::EpochMillis
        } else {
            Representation::Normal
        })
    }
}
impl Field {
    pub(super) fn special(&self, node: RawNode<'_>, path: &str, out: &mut Vec<Diagnostic>) -> bool {
        match &self.representation {
            Representation::Normal | Representation::EpochMillis => return false,
            Representation::Dictionary => {
                let Some(members) = node.members() else {
                    diagnostic(
                        out,
                        "dictionary",
                        path,
                        "keyword dictionary requires an object",
                    );
                    return true;
                };
                for (key, value) in members {
                    if value.string().is_some() {
                        continue;
                    }
                    if let Some(items) = value.items() {
                        for (index, item) in items.enumerate() {
                            if item.string().is_none() {
                                diagnostic(
                                    out,
                                    "dictionary",
                                    &format!(
                                        "{path}/{}/{index}",
                                        key.replace('~', "~0").replace('/', "~1")
                                    ),
                                    "dictionary array item requires a string",
                                );
                            }
                        }
                    } else {
                        diagnostic(
                            out,
                            "dictionary",
                            &format!("{path}/{}", key.replace('~', "~0").replace('/', "~1")),
                            "dictionary value requires a string or string array",
                        );
                    }
                }
            }
            Representation::DatePair => {
                if let Some(items) = node.items() {
                    let items: Vec<_> = items.collect();
                    if items.len() != 2 {
                        diagnostic(
                            out,
                            "date_pair",
                            path,
                            "date pair needs exactly [epoch_millis, date_text]",
                        );
                        return true;
                    }
                    if items[0].kind() != Kind::Number || items[1].kind() != Kind::String {
                        diagnostic(
                            out,
                            "date_pair",
                            path,
                            "date pair needs numeric then text representation",
                        );
                    }
                    for (i, item) in items.into_iter().enumerate() {
                        self.scalar(item, &format!("{path}/{i}"), out);
                    }
                } else {
                    self.scalar(node, path, out);
                }
            }
            Representation::KeywordTuple(slots) => {
                let Some(items) = node.items() else {
                    diagnostic(
                        out,
                        "keyword_tuple",
                        path,
                        "keyword tuple requires an array",
                    );
                    return true;
                };
                let items: Vec<_> = items.collect();
                if items.len() != slots.len() {
                    diagnostic(
                        out,
                        "keyword_tuple",
                        path,
                        "tuple has wrong number of slots",
                    );
                }
                for (i, (item, slot)) in items.into_iter().zip(slots).enumerate() {
                    let path = format!("{path}/{i}");
                    self.scalar(item, &path, out);
                    if let Some(value) = item.string()
                        && (slot
                            .lexical
                            .as_ref()
                            .is_some_and(|rule| !rule.matches(value))
                            || (!slot.choices.is_empty()
                                && !slot.choices.iter().any(|v| v == value)))
                    {
                        diagnostic(
                            out,
                            "keyword_tuple",
                            &path,
                            "value outside tuple slot domain",
                        );
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod dictionary_diagnostic_tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn dictionary_failures_keep_literal_keys_and_each_bad_array_index() -> Result<(), Error> {
        let compiler = SchemaCompiler::new(BTreeMap::new())?;
        let plan = compiler.compile(serde_json::from_value(serde_json::json!({
            "format_version":1, "fields":{"labels":{"dictionary_values":"string"}}
        }))?)?;
        for input in [
            br#"{"labels":{"a/b~c":["first","second"]}}"#.as_slice(),
            br#"{"labels":{"a/b~c":[],"literal.key":"value"}}"#,
        ] {
            assert!(plan.validate(&RawDocument::parse(input)?).is_empty());
        }
        let findings = plan.validate(&RawDocument::parse(
            br#"{"labels":{"a/b~c":["good",42,null]}}"#,
        )?);
        assert_eq!(findings.len(), 2);
        assert_eq!(
            findings
                .iter()
                .map(|d| (d.code, d.path.as_str()))
                .collect::<Vec<_>>(),
            vec![
                ("dictionary", "/labels/a~1b~0c/1"),
                ("dictionary", "/labels/a~1b~0c/2")
            ]
        );
        let findings = plan.validate(&RawDocument::parse(br#"{"labels":{"literal.key":42}}"#)?);
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "/labels/literal.key");
        Ok(())
    }
}
