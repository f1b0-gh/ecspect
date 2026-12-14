//! Exact integers in a constructed record; source width and output alternatives are explicit.
use super::*;
use crate::raw_document::RawNode;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredIntegerDecimal {
    pub target: String,
    pub max_bytes: usize,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AnchoredRecordInteger {
    pub source: String,
    pub target: String,
    /// Accept the pinned integer_t source domain with atomic refusal if it exceeds the target.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub integer_t: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub port_t: bool,
    /// Preserve a pinned scalar OCSF enumeration as its reported numeric code.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub enum_codes: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decimal: Option<AnchoredIntegerDecimal>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub nonnegative: bool,
}
impl AnchoredRecordInteger {
    pub(crate) fn has_integer_t_source(&self) -> bool {
        self.integer_t || self.decimal.is_some() || !self.enum_codes.is_empty()
    }

    pub(super) fn member_encoding(&self) -> (&str, fields::MemberEncoding) {
        let encoding = if self.port_t {
            fields::MemberEncoding::Port
        } else if self.enum_codes.is_empty() {
            fields::MemberEncoding::Integer
        } else {
            fields::MemberEncoding::EnumerationCode
        };
        (self.source.as_str(), encoding)
    }

    pub(in crate::conversion) fn targets(&self) -> impl Iterator<Item = &String> {
        std::iter::once(&self.target).chain(self.decimal.iter().map(|d| &d.target))
    }
}

pub(super) fn check<'a>(
    g: &'a AnchoredRecordGroup,
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
) -> Result<(), Error> {
    check_rules(&g.integers, sources, targets)
}
pub(in crate::conversion) fn check_rules<'a>(
    rules: &'a [AnchoredRecordInteger],
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
) -> Result<(), Error> {
    check_rules_with_paths(rules, sources, targets, name)
}

pub(super) fn check_rules_with_paths<'a>(
    rules: &'a [AnchoredRecordInteger],
    sources: &mut BTreeSet<&'a String>,
    targets: &mut BTreeSet<&'a String>,
    admits: fn(&str) -> bool,
) -> Result<(), Error> {
    for rule in rules {
        check_decimal_limit(rule)?;
        if !admits(&rule.source) || !sources.insert(&rule.source) {
            return Err(invalid(
                "anchored integers require distinct direct source members",
            ));
        }
        for target in rule.targets() {
            if !admits(target) || !targets.insert(target) {
                return Err(invalid(
                    "anchored numeric and decimal targets must be unique direct members",
                ));
            }
        }
    }
    Ok(())
}

pub(in crate::conversion) fn check_source_rule(rule: &AnchoredRecordInteger) -> Result<(), Error> {
    if !name(&rule.source) {
        return Err(invalid("anchored integer requires a direct source member"));
    }
    check_decimal_limit(rule)
}

pub(in crate::conversion) fn check_decimal_limit(
    rule: &AnchoredRecordInteger,
) -> Result<(), Error> {
    if rule
        .decimal
        .as_ref()
        .is_some_and(|d| !(1..=32_766).contains(&d.max_bytes))
    {
        return Err(invalid(
            "anchored integer decimal limit must be 1..32766 bytes",
        ));
    }
    Ok(())
}

pub(super) fn prepare(g: &AnchoredRecordGroup, attrs: &Map<String, Value>) -> Result<(), Error> {
    prepare_rules(&g.integers, attrs)
}
pub(in crate::conversion) fn prepare_rules(
    rules: &[AnchoredRecordInteger],
    attrs: &Map<String, Value>,
) -> Result<(), Error> {
    for rule in rules {
        let attr = attrs
            .get(&rule.source)
            .ok_or_else(|| invalid("anchored source integer missing"))?;
        prepare_field(rule, attr)?;
    }
    Ok(())
}

pub(in crate::conversion) fn prepare_field(
    rule: &AnchoredRecordInteger,
    attr: &Value,
) -> Result<(), Error> {
    let kind = if rule.port_t {
        if rule.has_integer_t_source() || attr["requirement"] != "required" {
            return Err(invalid(
                "anchored port requires a bounded required port_t source",
            ));
        }
        "port_t"
    } else if rule.has_integer_t_source() {
        "integer_t"
    } else {
        "long_t"
    };
    let valid_domain = if rule.enum_codes.is_empty() {
        attr.get("enum").is_none()
    } else {
        rule.decimal.is_none()
            && rule.enum_codes.len() <= 128
            && rule
                .enum_codes
                .windows(2)
                .all(|pair| matches!(pair, [left, right] if left < right))
            && attr["enum"].as_object().is_some_and(|codes| {
                codes.len() == rule.enum_codes.len()
                    && rule.enum_codes.iter().all(|code| {
                        (!rule.nonnegative || *code >= 0) && codes.contains_key(&code.to_string())
                    })
            })
    };
    if attr["type"] != kind
        || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
        || !valid_domain
        || !matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
    {
        return Err(invalid(
            "anchored integer source width, scalar shape or presence differs",
        ));
    }
    Ok(())
}

pub(super) fn check_targets(g: &AnchoredRecordGroup, plan: &ValidationPlan) -> Result<(), Error> {
    check_target_rules(&g.integers, &g.target_path(), plan)
}
pub(in crate::conversion) fn check_target_rules(
    rules: &[AnchoredRecordInteger],
    target: &str,
    plan: &ValidationPlan,
) -> Result<(), Error> {
    for rule in rules {
        let path = format!("{target}.{}", rule.target);
        if !plan.occurrence_scalar(&path, false) {
            return Err(invalid(
                "anchored integer requires a current scalar integer target",
            ));
        }
        if let Some(decimal) = &rule.decimal
            && !plan.occurrence_scalar(&format!("{target}.{}", decimal.target), true)
        {
            return Err(invalid(
                "anchored integer decimal requires a current scalar text target",
            ));
        }
    }
    Ok(())
}

pub(in crate::conversion) fn build(
    rule: &AnchoredRecordInteger,
    record: RawNode<'_>,
    pointers: (&str, &str),
    output: (&mut Map<String, Value>, &mut Vec<RecordPair>),
    budget: &mut usize,
) -> Result<(), Refusal> {
    let (values, pairs) = output;
    if let Some((target, value)) = project(rule, record, pointers, pairs, budget)? {
        values.insert(target.into(), value);
    }
    Ok(())
}

pub(in crate::conversion) fn project<'a>(
    rule: &'a AnchoredRecordInteger,
    record: RawNode<'_>,
    pointers: (&str, &str),
    pairs: &mut Vec<RecordPair>,
    budget: &mut usize,
) -> Result<Option<(&'a str, Value)>, Refusal> {
    let Some(value) = fields::lookup(record, &rule.source)? else {
        return Ok(None);
    };
    let number = value
        .number()
        .filter(|n| n.is_integer() && (!rule.nonnegative || !n.is_negative()))
        .ok_or(Refusal::SourceValue)?;
    let (sp, tp) = pointers;
    let (target, value) = if let Some(integer) = number.as_i64() {
        if rule.port_t && u16::try_from(integer).is_err() {
            return Err(Refusal::SourceValue);
        }
        if !rule.enum_codes.is_empty() && rule.enum_codes.binary_search(&integer).is_err() {
            return Err(Refusal::SourceValue);
        }
        charge(budget, 32)?;
        (&rule.target, Value::from(integer))
    } else {
        let decimal = rule.decimal.as_ref().ok_or(Refusal::SourceValue)?;
        // Check the declared and remaining budget before expanding any exponent.
        let text = number
            .integer_text(decimal.max_bytes.min(*budget))
            .ok_or(Refusal::OutputLimit)?;
        charge(budget, text.len())?;
        (&decimal.target, Value::String(text))
    };
    charge(
        budget,
        sp.len() + tp.len() + rule.source.len() + target.len() * 2 + 64,
    )?;
    pairs.push(RecordPair {
        source: format!("{sp}/{}", rule.source.replace('.', "/")),
        target: format!("{tp}/{}", target.replace('.', "/")),
    });
    Ok(Some((target, value)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn group() -> Result<AnchoredRecordGroup, Error> {
        let d: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/conversion/email-classification/declaration.json"
        ))?;
        Ok(serde_json::from_value(
            d["anchored_record_groups"][0].clone(),
        )?)
    }
    #[test]
    fn source_integer_width_and_declaration_targets_are_not_interchangeable() -> Result<(), Error> {
        let g = group()?;
        g.check()?;
        let source: Value = serde_json::from_str(include_str!(
            "../../../../../fixtures/conversion/email-classification/source-presence.json"
        ))?;
        let attrs = source["objects"]["data_classification"]["attributes"]
            .as_object()
            .ok_or_else(|| invalid("attributes"))?;
        prepare(&g, attrs)?;
        for (field, key, value) in [
            ("size", "type", json!("integer_t")),
            ("total", "type", json!("long_t")),
            ("size", "is_array", json!(true)),
            ("total", "enum", json!({})),
            ("total", "requirement", Value::Null),
        ] {
            let mut bad = attrs.clone();
            bad[field][key] = value;
            assert!(prepare(&g, &bad).is_err(), "{field}/{key}");
        }
        for change in 0..5 {
            let mut bad = group()?;
            match change {
                0 => bad.integers[0].source = "uid".into(),
                1 => bad.integers[0].target = "job_uid".into(),
                2 => {
                    bad.integers[1].decimal = Some(AnchoredIntegerDecimal {
                        target: "entity_count".into(),
                        max_bytes: 32766,
                    })
                }
                3 => {
                    bad.integers[1].decimal = Some(AnchoredIntegerDecimal {
                        target: "entity_count_decimal".into(),
                        max_bytes: 32767,
                    })
                }
                _ => bad.integers[0].source = "classifier_details.size".into(),
            }
            assert!(bad.check().is_err(), "{change}");
        }
        Ok(())
    }
    #[test]
    fn integer_t_projection_to_long_refuses_nonrepresentable_values() -> Result<(), Error> {
        let rule: AnchoredRecordInteger = serde_json::from_value(json!({
            "source":"pid","target":"pid","integer_t":true
        }))?;
        let attrs = Map::from_iter([(
            "pid".into(),
            json!({"type":"integer_t","requirement":"recommended"}),
        )]);
        prepare_rules(std::slice::from_ref(&rule), &attrs)?;
        for (input, expected) in [
            (br#"{"pid":0}"#.as_slice(), 0),
            (br#"{"pid":9223372036854775807}"#.as_slice(), i64::MAX),
            (br#"{"pid":-9223372036854775808}"#.as_slice(), i64::MIN),
        ] {
            let document = RawDocument::parse(input)?;
            let mut pairs = Vec::new();
            let mut budget = BUDGET;
            let value = project(
                &rule,
                document.root(),
                ("/s", "/t"),
                &mut pairs,
                &mut budget,
            )
            .map_err(|_| invalid("a representable integer was refused"))?;
            assert_eq!(value, Some(("pid", json!(expected))));
            assert_eq!(pairs.len(), 1);
        }
        for input in [
            br#"{"pid":9223372036854775808}"#.as_slice(),
            br#"{"pid":-9223372036854775809}"#.as_slice(),
            br#"{"pid":1.5}"#.as_slice(),
            br#"{"pid":null}"#.as_slice(),
        ] {
            let document = RawDocument::parse(input)?;
            let mut pairs = Vec::new();
            let mut budget = BUDGET;
            assert!(matches!(
                project(
                    &rule,
                    document.root(),
                    ("/s", "/t"),
                    &mut pairs,
                    &mut budget
                ),
                Err(Refusal::SourceValue)
            ));
            assert!(pairs.is_empty());
        }
        Ok(())
    }

    #[test]
    fn decimal_expansion_obeys_both_bounds_and_keeps_exact_signed_values() -> Result<(), Error> {
        let g = group()?;
        let rule = &g.integers[1];
        for (token, target, value) in [
            (
                "9007199254740993",
                "entity_count",
                json!(9_007_199_254_740_993_i64),
            ),
            (
                "9223372036854775808",
                "entity_count_decimal",
                json!("9223372036854775808"),
            ),
            (
                "-9223372036854775809",
                "entity_count_decimal",
                json!("-9223372036854775809"),
            ),
            (
                "1e20",
                "entity_count_decimal",
                json!("100000000000000000000"),
            ),
            ("42.000", "entity_count", json!(42)),
            ("-0.0e999", "entity_count", json!(0)),
        ] {
            let raw = format!("{{\"total\":{token}}}");
            let doc = RawDocument::parse(raw.as_bytes())?;
            let mut values = Map::new();
            let mut pairs = Vec::new();
            let mut budget = BUDGET;
            build(
                rule,
                doc.root(),
                ("/s", "/t"),
                (&mut values, &mut pairs),
                &mut budget,
            )
            .map_err(|_| invalid("integer refused"))?;
            assert_eq!(values, Map::from_iter([(target.into(), value)]));
            assert_eq!(pairs.len(), 1);
            assert_eq!(pairs[0].target, format!("/t/{target}"));
        }
        for token in ["1e32766", "1e99999999999999999"] {
            let raw = format!("{{\"total\":{token}}}");
            let doc = RawDocument::parse(raw.as_bytes())?;
            let mut remaining = BUDGET;
            assert!(matches!(
                build(
                    rule,
                    doc.root(),
                    ("/s", "/t"),
                    (&mut Map::new(), &mut Vec::new()),
                    &mut remaining
                ),
                Err(Refusal::OutputLimit)
            ));
        }
        let raw = RawDocument::parse(br#"{"total":1e20}"#)?;
        let mut budget = 20;
        assert!(matches!(
            build(
                rule,
                raw.root(),
                ("/s", "/t"),
                (&mut Map::new(), &mut Vec::new()),
                &mut budget
            ),
            Err(Refusal::OutputLimit)
        ));
        Ok(())
    }
}
