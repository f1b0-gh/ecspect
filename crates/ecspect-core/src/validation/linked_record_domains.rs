//! Scoped native declaration checks for records emitted by conversion.
use super::*;
use crate::model::fields::KeywordKind;

#[derive(Clone, Copy)]
pub(crate) enum LinkedRecordValue<'a> {
    Text,
    Ip,
    TextOrRawKeyword,
    TextArray,
    Boolean,
    Timestamp,
    NativeDatePair,
    Integer,
    IntegerDecimal { max_bytes: usize },
    GeoPoint,
    RawLong,
    Port,
    ObjectArray(&'a [(&'a str, LinkedRecordValue<'a>)]),
    ObjectScalar(&'a [(&'a str, LinkedRecordValue<'a>)]),
    EmptyObject(RawNode<'a>),
    LongConstant(RawNode<'a>),
    Tuple(&'a [KeywordKind]),
    Constant(RawNode<'a>),
}

impl LinkedRecordValue<'_> {
    fn field(self, field: &Field) -> Option<bool> {
        if field.dictionary_parent {
            return Some(false);
        }
        if let Self::EmptyObject(value) = self {
            let mut diagnostics = Vec::new();
            field.validate(value, "", &mut diagnostics);
            return Some(
                field.native_predicate
                    && field.shape == Shape::Scalar
                    && matches!(field.domain, Domain::Object)
                    && value
                        .members()
                        .is_some_and(|mut members| members.next().is_none())
                    && diagnostics.is_empty(),
            );
        }
        let object = match self {
            Self::ObjectArray(members) => Some((Shape::Array, members)),
            Self::ObjectScalar(members) => Some((Shape::Scalar, members)),
            _ => None,
        };
        if let Some((shape, members)) = object {
            return Some(
                field.native_predicate
                    && field.shape == shape
                    && matches!(field.domain, Domain::Object)
                    && !members.is_empty()
                    && field.body.as_ref().is_some_and(|body| {
                        members.iter().all(|(name, kind)| {
                            body.linked_record_member(name, "", &[], *kind) == Some(true)
                        })
                    }),
            );
        }
        if matches!(self, Self::Port) {
            return Some(
                field.native_predicate
                    && field.shape == Shape::Scalar
                    && field.required
                    && matches!(field.domain, Domain::Signed(..))
                    && matches!(field.representation, Representation::Normal)
                    && field.minimum.as_ref().and_then(|value| value.as_u64()) == Some(0)
                    && field.maximum.as_ref().and_then(|value| value.as_u64()) == Some(65_535),
            );
        }
        if let Self::LongConstant(value) = self {
            let mut diagnostics = Vec::new();
            field.validate(value, "", &mut diagnostics);
            return Some(
                field.kind == "long"
                    && field.shape == Shape::Scalar
                    && matches!(field.representation, Representation::Normal)
                    && value.number().and_then(|n| n.as_i64()).is_some()
                    && diagnostics.is_empty(),
            );
        }
        if matches!(self, Self::RawLong) {
            return Some(
                !field.native_predicate
                    && field.kind == "long"
                    && field.shape == Shape::Scalar
                    && matches!(field.representation, Representation::Normal),
            );
        }
        if matches!(self, Self::TextOrRawKeyword) && field.raw_slot {
            return Some(
                field.kind == "keyword"
                    && field.shape == Shape::Scalar
                    && matches!(field.representation, Representation::Normal),
            );
        }
        if !field.native_predicate {
            return Some(false);
        }
        match (&field.representation, self) {
            (Representation::KeywordTuple(slots), Self::Tuple(expected)) => Some(
                slots.len() == expected.len()
                    && slots
                        .iter()
                        .zip(expected)
                        .all(|(slot, kind)| slot.kind.as_ref() == Some(kind)),
            ),
            (Representation::Normal, Self::Tuple(_))
                if matches!(field.domain, Domain::String) && field.shape != Shape::Scalar =>
            {
                // A general keyword array cannot establish the slot contract.
                None
            }
            (Representation::Normal, Self::Ip) => {
                if !matches!(field.domain, Domain::Ip) || field.shape == Shape::Array {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    None
                }
            }
            (Representation::Normal, Self::Text | Self::TextOrRawKeyword) => {
                Some(matches!(field.domain, Domain::String) && field.shape != Shape::Array)
            }
            (Representation::Normal, Self::TextArray) => {
                Some(matches!(field.domain, Domain::String) && field.shape != Shape::Scalar)
            }
            (Representation::Normal, Self::Timestamp) => {
                if !matches!(field.domain, Domain::Date) || field.shape == Shape::Array {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    // A permissive component cannot establish scalar cardinality.
                    None
                }
            }
            (Representation::DatePair, Self::NativeDatePair) => {
                Some(matches!(field.domain, Domain::Date) && field.shape != Shape::Array)
            }
            (Representation::Normal, Self::GeoPoint) => {
                if !matches!(field.domain, Domain::GeoPoint(_)) || field.shape == Shape::Array {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    None
                }
            }
            (Representation::Normal, Self::Integer) => {
                if !matches!(field.domain, Domain::Signed(i64::MIN, i64::MAX))
                    || field.shape == Shape::Array
                {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    None
                }
            }
            (Representation::Normal, Self::IntegerDecimal { max_bytes }) => {
                // The decimal alternative is used only outside signed i64:
                // the shortest emitted positive value has 19 ASCII digits.
                if !matches!(field.domain, Domain::String)
                    || field.shape == Shape::Array
                    || !field.values.is_empty()
                    || field
                        .lexical
                        .as_ref()
                        .is_some_and(|rule| !rule.admits_integer_decimal())
                    || field.min_length.is_some_and(|n| n > 19)
                    || field.max_length.is_some_and(|n| (max_bytes as u64) > n)
                {
                    Some(false)
                } else if field.shape == Shape::Scalar {
                    Some(true)
                } else {
                    None
                }
            }
            (Representation::Normal, Self::Boolean) => {
                Some(matches!(field.domain, Domain::Bool) && field.shape != Shape::Array)
            }
            (Representation::Normal, Self::Constant(value))
                if matches!(field.domain, Domain::String | Domain::Bool)
                    && field.shape != Shape::Array =>
            {
                let mut diagnostics = Vec::new();
                field.validate(value, "", &mut diagnostics);
                Some(diagnostics.is_empty())
            }
            _ => Some(false),
        }
    }
}

fn path_tail<'a>(path: &'a str, prefix: &str) -> Option<&'a str> {
    path.strip_prefix(prefix)?.strip_prefix('.')
}

fn combine(current: &mut Option<bool>, next: Option<bool>) {
    if let Some(next) = next {
        *current = Some(current.unwrap_or(true) && next);
    }
}

impl SchemaPlan {
    pub(super) fn linked_record_value(
        &self,
        owner: &str,
        member: &str,
        selectors: &[(&str, Option<&str>)],
        kind: LinkedRecordValue<'_>,
    ) -> Option<bool> {
        if owner.is_empty() {
            return self.body.linked_record_member(member, "", selectors, kind);
        }
        self.body.linked_record_owner(owner, &|body| {
            body.linked_record_member(member, "", selectors, kind)
        })
    }

    pub(super) fn linked_record_accepts_untagged(&self, owner: &str, marker: &str) -> Option<bool> {
        self.body.linked_record_owner(owner, &|body| {
            // An owner with no variants needs no classification marker.
            let unconditional = body.variants.is_empty();
            let admitted = body.optional_selector(marker).unwrap_or(unconditional);
            Some(admitted)
        })
    }

    pub(super) fn linked_record_optional_selector(
        &self,
        owner: &str,
        marker: &str,
    ) -> Option<bool> {
        self.body
            .linked_record_owner(owner, &|body| body.optional_selector(marker))
    }
}

impl Body {
    fn linked_record_owner(
        &self,
        owner: &str,
        evaluate: &impl Fn(&Self) -> Option<bool>,
    ) -> Option<bool> {
        let mut result = None;
        for (name, field) in &self.fields {
            if name != owner && path_tail(owner, name).is_none() {
                continue;
            }
            if !field.native_predicate
                || field.dictionary_parent
                || !matches!(field.domain, Domain::Object)
            {
                return Some(false);
            }
            let Some(body) = &field.body else {
                continue;
            };
            let candidate = if let Some(rest) = path_tail(owner, name) {
                body.linked_record_owner(rest, evaluate)
            } else {
                evaluate(body)
            };
            combine(&mut result, candidate);
        }
        result
    }

    fn optional_selector(&self, marker: &str) -> Option<bool> {
        if self.fields.get(marker).is_some_and(|field| field.required) {
            return Some(false);
        }
        let mut result = None;
        for variant in self
            .variants
            .iter()
            .filter(|variant| variant.field == marker)
        {
            combine(&mut result, Some(!variant.required));
        }
        for (name, field) in &self.fields {
            if let Some(rest) = path_tail(marker, name) {
                if field.dictionary_parent || field.shape != Shape::Scalar {
                    combine(&mut result, Some(false));
                } else if let Some(body) = &field.body {
                    combine(&mut result, body.optional_selector(rest));
                }
            }
        }
        result
    }

    fn linked_record_member(
        &self,
        member: &str,
        prefix: &str,
        selectors: &[(&str, Option<&str>)],
        kind: LinkedRecordValue<'_>,
    ) -> Option<bool> {
        if self
            .forbidden
            .iter()
            .any(|f| f.path == member || path_tail(member, &f.path).is_some())
        {
            return Some(false);
        }

        let mut result = None;
        for (name, field) in &self.fields {
            if name == member {
                combine(&mut result, kind.field(field));
            } else if let Some(rest) = path_tail(member, name) {
                if field.dictionary_parent
                    || field.shape != Shape::Scalar
                    || !matches!(field.domain, Domain::Object | Domain::Json)
                {
                    return Some(false);
                }
                if let Some(body) = &field.body {
                    combine(
                        &mut result,
                        body.linked_record_member(rest, &full(prefix, name), selectors, kind),
                    );
                }
            }
        }
        for variant in &self.variants {
            let selector = full(prefix, &variant.field);
            let selected = selectors
                .iter()
                .find(|(path, _)| *path == selector)
                .map(|(_, value)| *value);
            // A selected native role may exclude another discriminator. Only
            // that discriminator's untagged branch can apply in this role.
            let absent = self.variants.iter().any(|guard| {
                let guard_path = full(prefix, &guard.field);
                let case = selectors
                    .iter()
                    .find_map(|(path, value)| (*path == guard_path).then_some(*value).flatten());
                case.and_then(|value| guard.cases.get(value))
                    .is_some_and(|body| {
                        body.forbidden.iter().any(|field| {
                            variant.field == field.path
                                || path_tail(&variant.field, &field.path).is_some()
                        })
                    })
            });
            if absent && selected.is_some_and(|value| value.is_some()) {
                return Some(false);
            }
            if let Some(selected) = selected.or(absent.then_some(None)) {
                let branch = match selected {
                    Some(value) => variant.cases.get(value),
                    None if !variant.required => variant.untagged.as_deref(),
                    None => return Some(false),
                };
                if let Some(branch) = branch {
                    combine(
                        &mut result,
                        branch.linked_record_member(member, prefix, selectors, kind),
                    );
                } else if selected.is_some() {
                    return Some(false);
                }
            } else {
                // Unselected branches cannot prove coverage. Runtime will
                // enforce their presence, dependency and value constraints.
                let incompatible = variant
                    .cases
                    .values()
                    .chain(variant.untagged.iter().map(Box::as_ref))
                    .any(|branch| {
                        branch.linked_record_member(member, prefix, selectors, kind) == Some(false)
                    });
                if incompatible {
                    return Some(false);
                }
            }
        }
        for (trigger, branch) in &self.when_present {
            let known_present = trigger == member
                || path_tail(member, trigger).is_some()
                || selectors.iter().any(|(s, value)| {
                    value.is_some()
                        && (*s == full(prefix, trigger)
                            || path_tail(s, &full(prefix, trigger)).is_some())
                });
            let candidate = branch.linked_record_member(member, prefix, selectors, kind);
            if known_present || candidate == Some(false) {
                combine(&mut result, candidate);
            }
        }
        result
    }
}

#[cfg(test)]
mod inferred_absence_tests {
    use super::*;

    fn forbidden(path: &str) -> ForbiddenField {
        ForbiddenField {
            path: path.into(),
            key_boundary: KeyBoundary::Structural,
        }
    }

    #[test]
    fn plain_record_text_accepts_only_a_typed_scalar_raw_keyword() -> Result<(), Error> {
        let fields = serde_json::json!({"format_version":1,"fields":{"entity.target":{
            "cardinality":"array","fields":{
                "name":{"cardinality":"scalar"},
                "raw.uid_alt":{"cardinality":"scalar","raw_type":"keyword"},
                "raw.uid_numeric":{"cardinality":"scalar","raw_type":"long"}
            }
        }}});
        let plan = SchemaCompiler::new(Default::default())?
            .compile(serde_json::from_value(fields.clone())?)?;
        let admits = |path, kind| plan.linked_record_value("entity.target", path, &[], kind);
        assert_eq!(
            admits("name", LinkedRecordValue::TextOrRawKeyword),
            Some(true)
        );
        assert_eq!(
            admits("raw.uid_alt", LinkedRecordValue::TextOrRawKeyword),
            Some(true)
        );
        assert_eq!(admits("raw.uid_alt", LinkedRecordValue::Text), Some(false));
        assert_eq!(
            admits("raw.uid_numeric", LinkedRecordValue::TextOrRawKeyword),
            Some(false)
        );
        let mut array_fields = fields;
        array_fields["fields"]["entity.target"]["fields"]["raw.uid_alt"]["cardinality"] =
            serde_json::json!("array");
        let array_plan = SchemaCompiler::new(Default::default())?
            .compile(serde_json::from_value(array_fields)?)?;
        assert_eq!(
            array_plan.linked_record_value(
                "entity.target",
                "raw.uid_alt",
                &[],
                LinkedRecordValue::TextOrRawKeyword
            ),
            Some(false)
        );
        Ok(())
    }

    #[test]
    fn linked_keyword_tuples_require_each_native_slot_kind() -> Result<(), Error> {
        use KeywordKind::{LongDecimal, String, Uuid};
        let compiler = SchemaCompiler::new(Default::default())?;
        let plan = compiler.compile(serde_json::from_value(serde_json::json!({
            "format_version": 1,
            "fields": {
                "process.entity_id": {
                    "cardinality": "array",
                    "keyword_tuple": ["string", "uuid", "long_decimal"]
                }
            }
        }))?)?;
        let admits = |slots| {
            plan.linked_record_value(
                "",
                "process.entity_id",
                &[],
                LinkedRecordValue::Tuple(slots),
            )
        };
        assert_eq!(admits(&[String, Uuid, LongDecimal]), Some(true));
        assert_eq!(admits(&[String, String, LongDecimal]), Some(false));
        assert_eq!(admits(&[Uuid, String, LongDecimal]), Some(false));
        assert_eq!(admits(&[String, Uuid]), Some(false));
        Ok(())
    }

    #[test]
    fn linked_untagged_accepts_plain_owners_and_respects_selector_requirements() -> Result<(), Error>
    {
        let compile = |variant| {
            let mut owner = serde_json::json!({"cardinality":"array","fields":{
                "key":{"cardinality":"scalar","raw_type":"keyword"},
                "kind":{"cardinality":"scalar","raw_type":"keyword"},
            }});
            if let Some(variant) = variant {
                owner["variant"] = variant;
            }
            let schema = serde_json::from_value(serde_json::json!({
                "format_version":1,"fields":{"rows": owner}
            }))?;
            SchemaCompiler::new(Default::default())?.compile(schema)
        };
        let variant = |required| {
            serde_json::json!({
                "field":"kind","required":required,"cases":{"marked":{}}
            })
        };
        let plain = compile(None)?;
        let optional = compile(Some(variant(false)))?;
        let required = compile(Some(variant(true)))?;
        assert_eq!(
            plain.linked_record_accepts_untagged("rows", "kind"),
            Some(true)
        );
        assert_eq!(
            optional.linked_record_accepts_untagged("rows", "kind"),
            Some(true)
        );
        assert_eq!(
            optional.linked_record_accepts_untagged("rows", "typo"),
            Some(false)
        );
        assert_eq!(
            required.linked_record_accepts_untagged("rows", "kind"),
            Some(false)
        );
        assert_eq!(
            plain.linked_record_accepts_untagged("missing", "kind"),
            None
        );
        Ok(())
    }

    #[test]
    fn selected_role_excludes_incompatible_account_layout() {
        let organization_role = Body {
            forbidden: vec![forbidden("account.layout")],
            ..Body::default()
        };
        let uid_only = Body {
            forbidden: vec![forbidden("name")],
            ..Body::default()
        };
        let body = Body {
            variants: vec![
                Variant {
                    field: "role".into(),
                    required: false,
                    cases: BTreeMap::from([("organization".into(), organization_role)]),
                    untagged: Some(Box::default()),
                },
                Variant {
                    field: "account.layout".into(),
                    required: false,
                    cases: BTreeMap::from([("uid".into(), uid_only)]),
                    untagged: Some(Box::default()),
                },
            ],
            ..Body::default()
        };
        let observe = |selectors: &[(&str, Option<&str>)]| {
            body.linked_record_member("name", "", selectors, LinkedRecordValue::Text)
        };
        assert_eq!(observe(&[]), Some(false));
        assert_eq!(observe(&[("role", Some("organization"))]), None);
        assert_eq!(
            observe(&[
                ("role", Some("organization")),
                ("account.layout", Some("uid"))
            ]),
            Some(false)
        );
    }
}
