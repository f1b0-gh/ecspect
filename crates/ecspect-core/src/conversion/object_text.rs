//! Partial text projection: selected path presence/type, independent associations,
//! and native publication validation. This is not complete OCSF conformance.
use super::{
    Error, ObjectAssociationPlan, ObjectTextRule, ObjectTextSourceEncoding, Rule,
    SourceObjectSelector, invalid, object_integer,
};
use crate::{
    raw_document::{Kind, Limits, RawNode},
    validation::ValidationPlan,
};
use serde_json::Value;

use super::source_text::text_type;

pub(super) fn check_source<'a>(
    r: &ObjectTextRule,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let source_array = matches!(r.source_encoding, ObjectTextSourceEncoding::TextArray);
    let target_array = matches!(r.target_encoding, super::contract::TextEncoding::Array);
    let direct_array = r.reference_route.is_none()
        && r.target_wrapper_per_source
        && r.target_parent_reference.is_none()
        && r.target_scope.is_some()
        && !r.witnesses.is_empty()
        && r.witnesses
            .iter()
            .all(|w| w.source_depth == 0 && w.target_depth == 1);
    let local_array = r.reference_route.as_ref().is_some_and(|route| {
        route.links.is_empty()
            && route.source_identity == super::ReferenceSourceIdentity::SelectedObjectWithPresence
    });
    if source_array != target_array || (source_array && !direct_array && !local_array) {
        return Err(invalid(
            "text arrays require identity encoding and local presence or an explicit scoped wrapper",
        ));
    }
    if let Some(member) = &r.source_array_member {
        if !source_array
            || !direct_array
            || member == &r.source_value_field
            || r.witnesses.iter().any(|w| &w.source_field == member)
        {
            return Err(invalid(
                "array companion requires a distinct scalar field in direct wrapper mode",
            ));
        }
        check_source_field(
            &r.object_path().collect::<Vec<_>>(),
            &r.source_object,
            member,
            ObjectTextSourceEncoding::Text,
            reference,
            class,
        )?;
    }
    check_source_field(
        &r.object_path().collect::<Vec<_>>(),
        &r.source_object,
        &r.source_value_field,
        r.source_encoding,
        reference,
        class,
    )
}
pub(super) fn check_source_field<'a>(
    path: &[&str],
    object: &str,
    field: &str,
    encoding: ObjectTextSourceEncoding,
    reference: &'a Value,
    class: &str,
) -> Result<&'a Value, Error> {
    let source = SourceObjectSelector::from_reference(reference, class, path)?;
    if source.object_type() != object {
        return Err(invalid("object text source owner differs"));
    }
    let leaf = &reference["objects"][object]["attributes"][field];
    let source_type = match encoding {
        ObjectTextSourceEncoding::Text | ObjectTextSourceEncoding::TextArray => {
            text_type(reference, leaf)
        }
        ObjectTextSourceEncoding::JsonValue { object_only, .. } => {
            // An explicit object-only encoding can constrain a JSON-typed source.
            leaf["type"] == "json_t"
                || object_only && leaf["type"] == "object_t" && leaf["object_type"] == "object"
        }
        ObjectTextSourceEncoding::IntegerDecimal { .. } => {
            matches!(leaf["type"].as_str(), Some("integer_t" | "long_t"))
        }
    };
    if !encoding.valid()
        || !source_type
        || if matches!(encoding, ObjectTextSourceEncoding::TextArray) {
            leaf["is_array"] != true
        } else {
            !matches!(leaf.get("is_array"), None | Some(Value::Bool(false)))
        }
        || leaf.get("enum").is_some()
        || !matches!(
            leaf["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
    {
        return Err(invalid(
            "object text requires source type and cardinality matching its encoding with explicit presence",
        ));
    }
    Ok(leaf)
}

pub(super) fn compile(
    r: &ObjectTextRule,
    reference: &Value,
    class: &str,
    plan: &ValidationPlan,
    rules: &[Rule],
) -> Result<ObjectAssociationPlan, Error> {
    check_source(r, reference, class)?;
    let path = r.object_path().collect::<Vec<_>>();
    let source = SourceObjectSelector::from_reference(reference, class, &path)?;
    let (owner, _) = r
        .target_path
        .rsplit_once('.')
        .ok_or_else(|| invalid("text target owner missing"))?;
    let target = plan.object_selector(owner)?;
    let admitted = if r.target_encoding.is_array() {
        plan.occurrence_text_array(&r.target_path)
    } else {
        plan.occurrence_scalar(&r.target_path, true)
    };
    if !admitted {
        return Err(invalid(
            "object text requires a current unconditional text target with the declared encoding",
        ));
    }
    for witness in &r.witnesses {
        let end = path
            .len()
            .checked_sub(witness.source_depth)
            .filter(|n| *n > 0)
            .ok_or_else(|| invalid("text witness ancestor missing"))?;
        let ancestor = SourceObjectSelector::from_reference(reference, class, &path[..end])?;
        let attr =
            &reference["objects"][ancestor.object_type()]["attributes"][&witness.source_field];
        if !text_type(reference, attr)
            || !matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
            || (witness.source_depth == 0 && witness.source_field == r.source_value_field)
        {
            return Err(invalid(
                "object text witness requires independent declared source text",
            ));
        }
        let field = target.child_path(witness.target_depth, &witness.target_field)?;
        if !plan.occurrence_scalar(&field, true) {
            return Err(invalid(
                "object text witness requires current scalar native text",
            ));
        }
        object_integer::independent(&field, rules)?;
    }
    if let Some(scope) = &r.target_scope {
        let field = target.child_path(0, &scope.field)?;
        if !plan.occurrence_scalar(&field, true) {
            return Err(invalid(
                "object text scope requires current unconditional native scalar text",
            ));
        }
        object_integer::independent(&field, rules)?;
    }
    let association = if let Some(parent) = &r.target_parent_reference {
        if r.target_wrapper_per_source || path.len() != 2 {
            return Err(invalid(
                "reference-backed parent requires one scalar source parent and no target wrapper mode",
            ));
        }
        let source_parent = SourceObjectSelector::from_reference(reference, class, &path[..1])?;
        let target_parent = plan.object_selector(&parent.owner)?;
        let references = target_parent.child_path(0, &parent.references)?;
        if !plan.occurrence_text_array(&references) {
            return Err(invalid(
                "parent references require a native text-array field",
            ));
        }
        object_integer::independent(&references, rules)?;
        if let Some(scope) = &parent.scope {
            let discriminator = target_parent.child_path(0, &scope.field)?;
            if !plan.occurrence_scalar(&discriminator, true) {
                return Err(invalid("parent scope requires a native scalar text field"));
            }
            object_integer::independent(&discriminator, rules)?;
        }
        ObjectAssociationPlan::new_with_target_parent_reference(
            source,
            target,
            r.witnesses.clone(),
            source_parent,
            target_parent,
            parent.clone(),
        )
    } else if r.target_wrapper_per_source {
        ObjectAssociationPlan::new_target_wrapper_per_source(source, target, r.witnesses.clone())
    } else {
        ObjectAssociationPlan::new(source, target, r.witnesses.clone())
    }?;
    let association = if matches!(r.source_encoding, ObjectTextSourceEncoding::TextArray) {
        association.with_source_field_presence(r.source_value_field.clone())?
    } else {
        association
    };
    match &r.target_scope {
        Some(scope) => association.with_target_text_scope(scope.clone()),
        None => Ok(association),
    }
}
struct Step {
    field: String,
    array: bool,
    required: bool,
}
pub(super) struct Prepared {
    encoding: ObjectTextSourceEncoding,
    presence: Option<super::source_presence::Plan>,
    array_member: Option<String>,
    steps: Vec<Step>,
    leaf: String,
    required: bool,
}
impl Prepared {
    pub(super) fn compile(
        r: &ObjectTextRule,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        check_source(r, reference, class)?;
        let mut result = Self::compile_field(
            &r.object_path().collect::<Vec<_>>(),
            &r.source_object,
            &r.source_value_field,
            r.source_encoding,
            reference,
            class,
        )?;
        if matches!(r.source_encoding, ObjectTextSourceEncoding::TextArray)
            && r.reference_route.is_none()
        {
            result.presence = Some(super::source_presence::Plan::compile_with_text_collections(
                reference,
                &r.source_object,
            )?);
            result.array_member = r.source_array_member.clone();
        }
        Ok(result)
    }
    pub(super) fn compile_field(
        path: &[&str],
        object: &str,
        field: &str,
        encoding: ObjectTextSourceEncoding,
        reference: &Value,
        class: &str,
    ) -> Result<Self, Error> {
        let leaf = check_source_field(path, object, field, encoding, reference, class)?;
        let mut attrs = &reference["classes"][class]["attributes"];
        let mut steps = Vec::new();
        for &field in path {
            let attr = &attrs[field];
            if !matches!(
                attr["requirement"].as_str(),
                Some("required" | "recommended" | "optional")
            ) {
                return Err(invalid("text source path requires explicit presence"));
            }
            steps.push(Step {
                field: field.into(),
                array: attr["is_array"] == true,
                required: attr["requirement"] == "required",
            });
            let owner = attr["object_type"]
                .as_str()
                .ok_or_else(|| invalid("text source path owner missing"))?;
            attrs = &reference["objects"][owner]["attributes"];
        }
        let presence = if matches!(encoding, ObjectTextSourceEncoding::JsonValue { .. }) {
            Some(super::source_presence::Plan::compile(
                &reference["objects"],
                object,
                &[field],
            )?)
        } else {
            None
        };
        Ok(Self {
            encoding,
            presence,
            array_member: None,
            steps,
            leaf: field.into(),
            required: leaf["requirement"] == "required",
        })
    }
    pub(super) fn validate(&self, input: RawNode<'_>) -> Result<(), Error> {
        self.walk(input, 0, &mut 0)
    }
    fn walk(&self, node: RawNode<'_>, depth: usize, visited: &mut usize) -> Result<(), Error> {
        *visited += 1;
        if *visited > Limits::default().max_nodes || node.kind() != Kind::Object {
            return Err(invalid("text source path shape or visit budget"));
        }
        let Some(step) = self.steps.get(depth) else {
            if let Some(presence) = &self.presence {
                presence.validate(node)?;
            }
            if let Some(member) = &self.array_member
                && let Some(value) = node.get(member)
            {
                let scalar = value
                    .string()
                    .ok_or_else(|| invalid("array companion must be scalar text"))?;
                if let Some(array) = node.get(&self.leaf)
                    && !array
                        .items()
                        .is_some_and(|mut items| items.any(|item| item.string() == Some(scalar)))
                {
                    return Err(invalid("array must contain its supplied scalar companion"));
                }
            }
            return match node.get(&self.leaf) {
                None if !self.required => Ok(()),
                Some(value)
                    if match self.encoding {
                        ObjectTextSourceEncoding::Text => value.string().is_some(),
                        ObjectTextSourceEncoding::TextArray => value
                            .items()
                            .is_some_and(|mut items| items.all(|item| item.string().is_some())),
                        ObjectTextSourceEncoding::JsonValue { object_only, .. } => {
                            !object_only || value.kind() == Kind::Object
                        }
                        ObjectTextSourceEncoding::IntegerDecimal { .. } => {
                            value.number().is_some_and(|n| n.is_integer())
                        }
                    } =>
                {
                    Ok(())
                }
                _ => Err(invalid("required encoded source missing or wrong type")),
            };
        };
        match node.get(&step.field) {
            None if !step.required => Ok(()),
            None => Err(invalid("required source text owner missing")),
            Some(value) if step.array => {
                for item in value
                    .items()
                    .ok_or_else(|| invalid("text source owner requires array"))?
                {
                    self.walk(item, depth + 1, visited)?;
                }
                Ok(())
            }
            Some(value) => self.walk(value, depth + 1, visited),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_document::RawDocument;
    use serde_json::json;

    fn fixture() -> (Value, Value) {
        let rule = json!({"association_id":"reference", "source_field":"items", "source_descend":[],
            "source_object":"indicator","source_value_field":"url","target_path":"threat.indicator.reference",
            "target_object":"objects/native/indicator","target_validation":"supplied_context","target_encoding":"scalar",
            "witnesses":[{"source_depth":0,"source_field":"value","target_depth":0,"target_field":"name"}],
            "meaning":"Preserve the reference URL under explicit independent association."});
        let reference = json!({"classes":{"test":{"uid":1,"attributes":{"items":{
            "type":"object_t","object_type":"indicator","is_array":true,"requirement":"optional"}}}},
            "objects":{"indicator":{"attributes":{"url":{"type":"url_t","requirement":"required"},
            "value":{"type":"string_t","requirement":"required"}}}},
            "dictionary":{"types":{"attributes":{"url_t":{"type":"string_t"}}}}});
        (rule, reference)
    }
    #[test]
    fn optional_arrays_preserve_required_text_per_occurrence() -> Result<(), Error> {
        let (r, reference) = fixture();
        let prepared = Prepared::compile(&serde_json::from_value(r)?, &reference, "test")?;
        for text in [
            r#"{}"#,
            r#"{"items":[]}"#,
            r#"{"items":[{"url":""},{"url":"https://é.example/🦀"}]}"#,
        ] {
            prepared.validate(RawDocument::parse(text.as_bytes())?.root())?;
        }
        for text in [
            r#"{"items":null}"#,
            r#"{"items":{}}"#,
            r#"{"items":[null]}"#,
            r#"{"items":[{"url":"ok"},{}]}"#,
            r#"{"items":[{"url":null}]}"#,
            r#"{"items":[{"url":5}]}"#,
            r#"{"items":[{"url":[]}]}"#,
        ] {
            assert!(
                prepared
                    .validate(RawDocument::parse(text.as_bytes())?.root())
                    .is_err(),
                "accepted {text}"
            );
        }
        Ok(())
    }
    #[test]
    fn required_owner_presence_does_not_invent_unrelated_conformance() -> Result<(), Error> {
        let (r, mut reference) = fixture();
        reference["classes"]["test"]["attributes"]["items"]["requirement"] = json!("required");
        let prepared = Prepared::compile(&serde_json::from_value(r)?, &reference, "test")?;
        assert!(
            prepared
                .validate(RawDocument::parse(b"{}")?.root())
                .is_err()
        );
        // A missing unselected value field is left to association witnesses or
        // full source validation; this preparation checks only the selected path.
        prepared.validate(
            RawDocument::parse(br#"{"items":[{"url":"https://example.org"}]}"#)?.root(),
        )?;
        Ok(())
    }
    #[test]
    fn declared_text_aliases_are_resolved_and_bounded() -> Result<(), Error> {
        let (r, reference) = fixture();
        let rule = serde_json::from_value(r)?;
        check_source(&rule, &reference, "test")?;
        for kind in ["integer_t", "missing_t", "url_t"] {
            let mut bad = reference.clone();
            bad["dictionary"]["types"]["attributes"]["url_t"]["type"] = json!(kind);
            assert!(check_source(&rule, &bad, "test").is_err());
        }
        for (key, value) in [
            ("is_array", json!(true)),
            ("is_array", json!("false")),
            ("enum", json!({})),
            ("requirement", json!(null)),
        ] {
            let mut bad = reference.clone();
            bad["objects"]["indicator"]["attributes"]["url"][key] = value;
            assert!(check_source(&rule, &bad, "test").is_err());
        }
        Ok(())
    }
    #[test]
    fn integer_encoding_preserves_presence_and_refuses_noninteger_shape() -> Result<(), Error> {
        let (mut rule, mut reference) = fixture();
        rule["source_encoding"] = json!({"kind":"integer_decimal","max_bytes":32});
        reference["objects"]["indicator"]["attributes"]["url"]["type"] = json!("integer_t");
        let prepared = Prepared::compile(&serde_json::from_value(rule)?, &reference, "test")?;
        for text in [
            r#"{}"#,
            r#"{"items":[]}"#,
            r#"{"items":[{"url":18446744073709551617}]}"#,
            r#"{"items":[{"url":-9223372036854775809},{"url":2.30e2},{"url":-0}]}"#,
        ] {
            prepared.validate(RawDocument::parse(text.as_bytes())?.root())?;
        }
        for text in [
            r#"{"items":[{}]}"#,
            r#"{"items":[{"url":null}]}"#,
            r#"{"items":[{"url":"42"}]}"#,
            r#"{"items":[{"url":0.1}]}"#,
            r#"{"items":[{"url":[]}]}"#,
            r#"{"items":[{"url":true}]}"#,
        ] {
            assert!(
                prepared
                    .validate(RawDocument::parse(text.as_bytes())?.root())
                    .is_err(),
                "accepted {text}"
            );
        }
        Ok(())
    }
    #[test]
    fn integer_encoding_requires_declared_integer_and_bounded_output() -> Result<(), Error> {
        let (mut rule, mut reference) = fixture();
        rule["source_encoding"] = json!({"kind":"integer_decimal","max_bytes":32});
        assert!(
            Prepared::compile(&serde_json::from_value(rule.clone())?, &reference, "test").is_err()
        );
        reference["objects"]["indicator"]["attributes"]["url"]["type"] = json!("long_t");
        Prepared::compile(&serde_json::from_value(rule.clone())?, &reference, "test")?;
        for max_bytes in [0, 32767, usize::MAX] {
            rule["source_encoding"]["max_bytes"] = json!(max_bytes);
            assert!(
                Prepared::compile(&serde_json::from_value(rule.clone())?, &reference, "test")
                    .is_err()
            );
        }
        for encoding in [
            json!({"kind":"integer_decimal"}),
            json!({"kind":"arbitrary_json","max_bytes":32}),
            json!({"kind":"integer_decimal","max_bytes":32,"ignored":true}),
        ] {
            rule["source_encoding"] = encoding;
            assert!(serde_json::from_value::<ObjectTextRule>(rule.clone()).is_err());
        }
        Ok(())
    }
    #[test]
    fn default_text_encoding_keeps_existing_declaration_serialization() -> Result<(), Error> {
        let (mut rule, _) = fixture();
        let original: ObjectTextRule = serde_json::from_value(rule.clone())?;
        assert!(
            serde_json::to_value(&original)?
                .get("source_encoding")
                .is_none()
        );
        rule["source_encoding"] = json!({"kind":"text"});
        let explicit: ObjectTextRule = serde_json::from_value(rule)?;
        assert_eq!(
            serde_json::to_value(original)?,
            serde_json::to_value(explicit)?
        );
        Ok(())
    }
    #[test]
    fn wrapper_arrays_check_companion_and_presence_even_when_the_list_is_absent()
    -> Result<(), Error> {
        let (mut rule, mut reference) = fixture();
        rule["source_encoding"] = json!({"kind":"text_array"});
        rule["target_encoding"] = json!("array");
        rule["target_wrapper_per_source"] = json!(true);
        rule["witnesses"][0]["target_depth"] = json!(1);
        rule["target_scope"] = json!({"field":"binding","value":"display"});
        rule["source_array_member"] = json!("primary");
        reference["objects"]["indicator"]["attributes"]["url"]["is_array"] = json!(true);
        reference["objects"]["indicator"]["attributes"]["url"]["requirement"] = json!("optional");
        reference["objects"]["indicator"]["attributes"]["primary"] =
            json!({"type":"string_t","requirement":"optional"});
        let prepared =
            Prepared::compile(&serde_json::from_value(rule.clone())?, &reference, "test")?;
        for raw in [
            r#"{}"#,
            r#"{"items":[]}"#,
            r#"{"items":[{"value":"id"}]}"#,
            r#"{"items":[{"value":"id","url":[] }]}"#,
            r#"{"items":[{"value":"id","primary":"a"}]}"#,
            r#"{"items":[{"value":"id","primary":"a","url":["b","\u0061","a"]}]}"#,
        ] {
            prepared.validate(RawDocument::parse(raw.as_bytes())?.root())?;
        }
        for raw in [
            r#"{"items":[{}]}"#,
            r#"{"items":[{"value":"id","primary":null}]}"#,
            r#"{"items":[{"value":"id","primary":42}]}"#,
            r#"{"items":[{"value":"id","primary":[],"url":[]}]}"#,
            r#"{"items":[{"value":"id","primary":"a","url":[]}]}"#,
            r#"{"items":[{"value":"id","primary":"a","url":["A"]}]}"#,
            r#"{"items":[{"value":"id","url":null}]}"#,
            r#"{"items":[{"value":"id","url":["a",null]}]}"#,
        ] {
            assert!(
                prepared
                    .validate(RawDocument::parse(raw.as_bytes())?.root())
                    .is_err(),
                "accepted {raw}"
            );
        }
        let mut required = reference.clone();
        required["objects"]["indicator"]["attributes"]["primary"]["requirement"] =
            json!("required");
        let required =
            Prepared::compile(&serde_json::from_value(rule.clone())?, &required, "test")?;
        for raw in [
            r#"{"items":[{"value":"id"}]}"#,
            r#"{"items":[{"value":"id","url":["a"]}]}"#,
        ] {
            assert!(
                required
                    .validate(RawDocument::parse(raw.as_bytes())?.root())
                    .is_err()
            );
        }
        required
            .validate(RawDocument::parse(br#"{"items":[{"value":"id","primary":"a"}]}"#)?.root())?;
        let mut tag_identity = rule.clone();
        tag_identity["witnesses"][0]["target_depth"] = json!(0);
        tag_identity["witnesses"][0]["target_field"] = json!("binding");
        assert!(
            Prepared::compile(&serde_json::from_value(tag_identity)?, &reference, "test").is_err()
        );
        for (key, value) in [
            ("source_array_member", json!("value")),
            ("source_array_member", json!("url")),
            ("source_array_member", json!("missing")),
            ("target_wrapper_per_source", json!(false)),
            ("target_scope", Value::Null),
            ("target_encoding", json!("singleton_array")),
            ("witnesses", json!([])),
            ("source_encoding", json!({"kind":"text"})),
        ] {
            let mut bad = rule.clone();
            bad[key] = value;
            assert!(
                Prepared::compile(&serde_json::from_value(bad)?, &reference, "test").is_err(),
                "accepted {key}"
            );
        }
        for (key, value) in [
            ("is_array", json!(true)),
            ("type", json!("integer_t")),
            ("requirement", Value::Null),
            ("enum", json!({})),
        ] {
            let mut bad = reference.clone();
            bad["objects"]["indicator"]["attributes"]["primary"][key] = value;
            assert!(
                Prepared::compile(&serde_json::from_value(rule.clone())?, &bad, "test").is_err()
            );
        }
        Ok(())
    }
}
