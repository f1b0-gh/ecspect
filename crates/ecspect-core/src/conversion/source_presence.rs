//! Bounded required/presence constraints for a projected source owner.
//! Other optional members are outside this plan; this is not full OCSF admission.
use crate::{
    Error,
    raw_document::{Kind, RawNode},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

const OBJECT_DEPTH_LIMIT: usize = 32;
const PROJECTION_FIELD_LIMIT: usize = 1024;
// The published 1.10 file graph expands six existing location occurrences
// by 13 fields each, from 962 to 1,040. Repeated children allocate separate plans.
const OCSF_1_10_FILE_FIELD_LIMIT: usize = 1040;

enum Domain {
    Json,
    Boolean,
    Text,
    TextArray,
    TextEnumeration(BTreeSet<String>),
    Decimal,
    DecimalArray,
    Integer,
    Long,
    Port,
    Enumeration(BTreeSet<u64>),
    EnumerationArray(BTreeSet<u64>),
    Object(Box<Plan>),
    ObjectArray(Box<Plan>),
    RecursiveObject { owner: String, array: bool },
}
#[derive(Clone, Copy)]
enum Mode<'a> {
    Scalar,
    TextCollections(&'a Value),
    Records(&'a Value),
    Projection(
        &'a Value,
        &'a [(&'a str, &'a str, &'a str)],
        &'a BTreeMap<String, BTreeSet<String>>,
    ),
}
struct Field {
    required: bool,
    domain: Domain,
}
pub(super) struct Plan {
    owner: String,
    fields: BTreeMap<String, Field>,
    at_least_one: BTreeSet<String>,
    just_one: BTreeSet<String>,
    complete: bool,
    omissions: BTreeSet<String>,
    companions: BTreeMap<String, String>,
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

impl Plan {
    /// All declared members of a projected record, with explicitly reviewed
    /// presence dependencies. Does not infer dependencies from field names or
    /// validate lexical URL/identifier semantics.
    pub(super) fn compile_projection(
        reference: &Value,
        owner: &str,
        companions: &[(&str, &str, &str)],
    ) -> Result<Self, Error> {
        Self::compile_projection_omitting(reference, owner, companions, &BTreeMap::new(), None)
    }
    pub(super) fn compile_projection_omitting(
        reference: &Value,
        owner: &str,
        companions: &[(&str, &str, &str)],
        omissions: &BTreeMap<String, BTreeSet<String>>,
        verified_release: Option<super::OcsfRelease>,
    ) -> Result<Self, Error> {
        if companions.len() > 64 {
            return Err(invalid("source projection companion budget exceeded"));
        }
        let mut seen = BTreeSet::new();
        for &(object, companion, primary) in companions {
            let attrs = reference["objects"][object]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("source projection companion owner missing"))?;
            if companion == primary
                || omissions
                    .get(object)
                    .is_some_and(|fields| fields.contains(companion) || fields.contains(primary))
                || !attrs.contains_key(companion)
                || !attrs.contains_key(primary)
                || !seen.insert((object, companion))
            {
                return Err(invalid("invalid or duplicate source projection companion"));
            }
        }
        let mut remaining = match (verified_release, owner) {
            (Some(super::OcsfRelease::V1_10_0), "file") => OCSF_1_10_FILE_FIELD_LIMIT,
            _ => PROJECTION_FIELD_LIMIT,
        };
        Self::build(
            &reference["objects"],
            Mode::Projection(reference, companions, omissions),
            owner,
            &[],
            &mut Vec::new(),
            &mut remaining,
        )
    }
    /// Selected required/presence members only; labels and projections are separate checks.
    pub(super) fn compile_with_record_domains(
        reference: &Value,
        owner: &str,
    ) -> Result<Self, Error> {
        Self::compile_with_record_domains_excluding(reference, owner, &[])
    }
    /// Like record presence validation, with projected leaves checked separately.
    pub(super) fn compile_with_record_domains_excluding(
        reference: &Value,
        owner: &str,
        excluded: &[&str],
    ) -> Result<Self, Error> {
        Self::build(
            &reference["objects"],
            Mode::Records(reference),
            owner,
            excluded,
            &mut Vec::new(),
            &mut 256,
        )
    }
    pub(super) fn compile(objects: &Value, owner: &str, excluded: &[&str]) -> Result<Self, Error> {
        // Bound the expanded plan, including repeated references, not just unique definitions.
        Self::build(
            objects,
            Mode::Scalar,
            owner,
            excluded,
            &mut Vec::new(),
            &mut 256,
        )
    }
    /// Explicit shape-only text alias/array support; legacy callers remain scalar-only.
    pub(super) fn compile_with_text_collections(
        reference: &Value,
        owner: &str,
    ) -> Result<Self, Error> {
        Self::build(
            &reference["objects"],
            Mode::TextCollections(reference),
            owner,
            &[],
            &mut Vec::new(),
            &mut 256,
        )
    }
    fn build(
        objects: &Value,
        mode: Mode<'_>,
        owner: &str,
        excluded: &[&str],
        trail: &mut Vec<String>,
        remaining: &mut usize,
    ) -> Result<Self, Error> {
        if trail.len() >= OBJECT_DEPTH_LIMIT
            || owner.is_empty()
            || owner.len() > 256
            || trail.iter().any(|s| s == owner)
        {
            return Err(invalid(
                "source presence object depth, identity or cycle unsupported",
            ));
        }
        let object = &objects[owner];
        let attrs = object["attributes"]
            .as_object()
            .ok_or_else(|| invalid("source presence owner missing"))?;
        let mut selected: BTreeSet<_> = attrs
            .iter()
            .filter(|(name, attr)| {
                attr["requirement"] == "required" && !excluded.contains(&name.as_str())
            })
            .map(|(name, _)| name.clone())
            .collect();
        let mut at_least_one = BTreeSet::new();
        let mut just_one = BTreeSet::new();
        if let Some(constraints) = object.get("constraints") {
            for (name, fields) in constraints
                .as_object()
                .ok_or_else(|| invalid("unsupported source presence constraints"))?
            {
                let alternatives = match name.as_str() {
                    "at_least_one" => &mut at_least_one,
                    "just_one" => &mut just_one,
                    _ => return Err(invalid("unsupported source presence constraint kind")),
                };
                for field in fields
                    .as_array()
                    .filter(|a| !a.is_empty() && a.len() <= 64)
                    .ok_or_else(|| invalid("bounded source presence members required"))?
                {
                    let name = field
                        .as_str()
                        .ok_or_else(|| invalid("source presence member must be text"))?;
                    if !alternatives.insert(name.to_owned()) {
                        return Err(invalid("duplicate source presence member"));
                    }
                }
            }
        }
        selected.extend(at_least_one.iter().chain(&just_one).cloned());
        let complete = matches!(mode, Mode::Projection(..));
        let mut omissions = BTreeSet::new();
        if let Mode::Projection(_, _, scoped) = mode {
            for field in scoped.get(owner).into_iter().flatten() {
                if !attrs.get(field).is_some_and(|attr| {
                    matches!(
                        attr["requirement"].as_str(),
                        Some("optional" | "recommended")
                    )
                }) || at_least_one.contains(field)
                    || just_one.contains(field)
                    || !omissions.insert(field.clone())
                {
                    return Err(invalid("invalid or duplicate source projection omission"));
                }
            }
            selected.extend(
                attrs
                    .keys()
                    .filter(|field| !omissions.contains(*field))
                    .cloned(),
            );
        }
        if selected.len() > 64 || selected.len() > *remaining {
            return Err(invalid("source presence field budget exceeded"));
        }
        *remaining -= selected.len();
        trail.push(owner.to_owned());
        let mut fields = BTreeMap::new();
        for name in selected {
            let attr = attrs
                .get(&name)
                .ok_or_else(|| invalid("unknown source presence member"))?;
            let text = match mode {
                Mode::Scalar => false,
                Mode::TextCollections(reference)
                | Mode::Records(reference)
                | Mode::Projection(reference, _, _) => {
                    super::source_text::text_type(reference, attr)
                }
            };
            let numeric = matches!(mode, Mode::Records(_) | Mode::Projection(..))
                && matches!(attr["type"].as_str(), Some("integer_t" | "long_t"));
            // Record projections validate the timestamp pair separately. Presence
            // still admits its exact signed-long representation when required or
            // named by an at-least-one constraint; legacy scalar mode stays closed.
            let timestamp = matches!(mode, Mode::Records(_) | Mode::Projection(..))
                && attr["type"] == "timestamp_t";
            let port = match mode {
                Mode::Records(reference) | Mode::Projection(reference, _, _)
                    if attr["type"] == "port_t" =>
                {
                    if reference["dictionary"]["types"]["attributes"]["port_t"]["range"]
                        != json!([0, 65535])
                    {
                        return Err(invalid("unexpected OCSF port range"));
                    }
                    true
                }
                _ => false,
            };
            let decimal = complete && attr["type"] == "float_t";
            let array = attr.get("is_array") == Some(&Value::Bool(true));
            let enum_array =
                numeric && array && attr["type"] == "integer_t" && attr.get("enum").is_some();
            let text_enum = complete && text && !array && attr.get("enum").is_some();
            let object_array = matches!(mode, Mode::Records(_) | Mode::Projection(..))
                && array
                && attr["type"] == "object_t";
            if (!matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
                && !(array && (text || decimal) || object_array || enum_array))
                || (attr.get("enum").is_some()
                    && !(text_enum || numeric && attr["type"] == "integer_t"))
                || !matches!(
                    attr["requirement"].as_str(),
                    Some("required" | "recommended" | "optional")
                )
            {
                return Err(invalid(
                    "source presence member domain, cardinality or requirement unsupported in this mode",
                ));
            }
            let domain = if timestamp {
                Domain::Long
            } else if port {
                Domain::Port
            } else if numeric {
                numeric_domain(attr)?
            } else if decimal {
                if array {
                    Domain::DecimalArray
                } else {
                    Domain::Decimal
                }
            } else if text_enum {
                let values = attr["enum"]
                    .as_object()
                    .filter(|values| {
                        !values.is_empty()
                            && values.len() <= 256
                            && values
                                .keys()
                                .all(|value| !value.is_empty() && value.len() <= 4096)
                    })
                    .ok_or_else(|| {
                        invalid("source presence requires a bounded nonempty text enumeration")
                    })?;
                Domain::TextEnumeration(values.keys().cloned().collect())
            } else if text {
                if array {
                    Domain::TextArray
                } else {
                    Domain::Text
                }
            } else {
                match attr["type"].as_str() {
                    Some("json_t") => Domain::Json,
                    Some("boolean_t") => Domain::Boolean,
                    Some("string_t") => Domain::Text,
                    Some("object_t") => {
                        let child = attr["object_type"]
                            .as_str()
                            .ok_or_else(|| invalid("source presence object type missing"))?;
                        if complete && trail.iter().any(|owner| owner == child) {
                            Domain::RecursiveObject {
                                owner: child.to_owned(),
                                array: object_array,
                            }
                        } else {
                            let child =
                                Box::new(Self::build(objects, mode, child, &[], trail, remaining)?);
                            if object_array {
                                Domain::ObjectArray(child)
                            } else {
                                Domain::Object(child)
                            }
                        }
                    }
                    _ => return Err(invalid("unsupported source presence member type")),
                }
            };
            fields.insert(
                name,
                Field {
                    required: attr["requirement"] == "required",
                    domain,
                },
            );
        }
        trail.pop();
        Ok(Self {
            owner: owner.to_owned(),
            fields,
            at_least_one,
            just_one,
            complete,
            omissions,
            companions: match mode {
                Mode::Projection(_, rules, _) => rules
                    .iter()
                    .filter(|(object, _, _)| *object == owner)
                    .map(|(_, companion, primary)| ((*companion).into(), (*primary).into()))
                    .collect(),
                _ => BTreeMap::new(),
            },
        })
    }
    pub(super) fn validate(&self, owner: RawNode<'_>) -> Result<(), Error> {
        self.validate_object(owner, &mut Vec::new())
    }

    fn validate_object<'a>(
        &'a self,
        owner: RawNode<'_>,
        trail: &mut Vec<&'a Plan>,
    ) -> Result<(), Error> {
        if !self.complete {
            return self.validate_members(owner, trail);
        }
        if trail.len() >= OBJECT_DEPTH_LIMIT {
            return Err(invalid("source projection object depth exceeded"));
        }
        trail.push(self);
        let result = self.validate_members(owner, trail);
        trail.pop();
        result
    }

    fn validate_members<'a>(
        &'a self,
        owner: RawNode<'_>,
        trail: &mut Vec<&'a Plan>,
    ) -> Result<(), Error> {
        if owner.kind() != Kind::Object {
            return Err(invalid("source presence owner must be an object"));
        }
        if self.complete
            && owner.members().is_some_and(|mut members| {
                members.any(|(name, _)| {
                    !self.fields.contains_key(name) && !self.omissions.contains(name)
                })
            })
        {
            return Err(invalid("unknown projected source member"));
        }
        for (key, field) in &self.fields {
            let Some(value) = owner.get(key) else {
                if field.required {
                    return Err(invalid("required source companion missing"));
                }
                continue;
            };
            match &field.domain {
                Domain::Json => {}
                Domain::Boolean if value.boolean().is_some() => {}
                Domain::Text if value.string().is_some() => {}
                Domain::Decimal if value.number().is_some() => {}
                Domain::DecimalArray
                    if value
                        .items()
                        .is_some_and(|mut items| items.all(|item| item.number().is_some())) => {}
                Domain::Integer if value.number().is_some_and(|number| number.is_integer()) => {}
                Domain::Long if value.number().and_then(|number| number.as_i64()).is_some() => {}
                Domain::Port
                    if value
                        .number()
                        .and_then(|number| number.as_u64())
                        .is_some_and(|number| u16::try_from(number).is_ok()) => {}
                Domain::Enumeration(codes)
                    if value
                        .number()
                        .and_then(|number| number.as_u64())
                        .is_some_and(|code| codes.contains(&code)) => {}
                Domain::EnumerationArray(codes)
                    if value.items().is_some_and(|mut items| {
                        items.all(|item| {
                            item.number()
                                .and_then(|n| n.as_u64())
                                .is_some_and(|code| codes.contains(&code))
                        })
                    }) => {}
                Domain::TextEnumeration(values)
                    if value.string().is_some_and(|text| values.contains(text)) => {}
                Domain::TextArray
                    if value
                        .items()
                        .is_some_and(|mut items| items.all(|item| item.string().is_some())) => {}
                Domain::Object(plan) => plan.validate_object(value, trail)?,
                Domain::ObjectArray(plan) => Self::validate_array(plan, value, trail)?,
                Domain::RecursiveObject { owner, array } => {
                    let plan = trail
                        .iter()
                        .rev()
                        .find(|plan| &plan.owner == owner)
                        .copied()
                        .ok_or_else(|| invalid("recursive source projection owner missing"))?;
                    if *array {
                        Self::validate_array(plan, value, trail)?;
                    } else {
                        plan.validate_object(value, trail)?;
                    }
                }
                _ => return Err(invalid("source companion has the wrong type")),
            }
        }
        if !self.just_one.is_empty()
            && self
                .just_one
                .iter()
                .filter(|key| owner.get(key).is_some())
                .take(2)
                .count()
                != 1
        {
            return Err(invalid("source presence requires exactly one alternative"));
        }
        if !self.at_least_one.is_empty()
            && !self.at_least_one.iter().any(|key| owner.get(key).is_some())
        {
            return Err(invalid("source presence alternatives missing"));
        }
        for (companion, primary) in &self.companions {
            if owner.get(companion).is_some() && owner.get(primary).is_none() {
                return Err(invalid("projected source companion requires its primary"));
            }
        }
        Ok(())
    }

    fn validate_array<'a>(
        plan: &'a Plan,
        value: RawNode<'_>,
        trail: &mut Vec<&'a Plan>,
    ) -> Result<(), Error> {
        let items = value
            .items()
            .ok_or_else(|| invalid("source projection collection must be an array"))?;
        for item in items {
            plan.validate_object(item, trail)?;
        }
        Ok(())
    }

    pub(super) fn describe(&self) -> Value {
        let fields: BTreeMap<_, _> = self
            .fields
            .iter()
            .map(|(name, field)| {
                let mut value =
                    json!({"required":field.required,"null":"refused","array":"refused"});
                match &field.domain {
                    Domain::Json => {
                        value["type"] = json!("json");
                        value["null"] = json!("preserved");
                        value["array"] = json!("preserved");
                    }
                    Domain::Boolean => {
                        value["type"] = json!("boolean");
                    }
                    Domain::Text => {
                        value["type"] = json!("string");
                        value["empty"] = json!("preserved");
                    }
                    Domain::TextArray => {
                        value["type"] = json!("string_array");
                        value["array"] = json!("required");
                        value["empty"] = json!("preserved");
                        value["element_null"] = json!("refused");
                    }
                    Domain::Decimal => {
                        value["type"] = json!("number");
                        value["numeric_admission"] = json!("exact_json_number");
                    }
                    Domain::DecimalArray => {
                        value["type"] = json!("number_array");
                        value["array"] = json!("required");
                        value["empty"] = json!("preserved");
                        value["element_null"] = json!("refused");
                        value["numeric_admission"] = json!("exact_json_number");
                    }
                    Domain::Integer => {
                        value["type"] = json!("integer");
                        value["range"] = json!("not_bounded_by_this_presence_plan");
                        value["numeric_admission"] = json!("exact_without_binary_rounding");
                    }
                    Domain::Long => {
                        value["type"] = json!("integer");
                        value["range"] = json!("signed_64_bit");
                        value["numeric_admission"] = json!("exact_without_binary_rounding");
                    }
                    Domain::Port => {
                        value["type"] = json!("integer");
                        value["range"] = json!([0, 65535]);
                        value["numeric_admission"] = json!("exact_without_binary_rounding");
                    }
                    Domain::Enumeration(codes) => {
                        value["type"] = json!("integer");
                        value["enum_codes"] = json!(codes);
                        value["numeric_admission"] = json!("exact_without_binary_rounding");
                        value["label_validation"] = json!("outside_this_presence_plan");
                    }
                    Domain::EnumerationArray(codes) => {
                        value["type"] = json!("integer_array");
                        value["enum_codes"] = json!(codes);
                        value["numeric_admission"] = json!("exact_without_binary_rounding");
                    }
                    Domain::TextEnumeration(values) => {
                        value["type"] = json!("text");
                        value["enum_values"] = json!(values);
                    }
                    Domain::Object(child) => {
                        value["type"] = json!("object");
                        value["presence_plan"] = child.describe();
                    }
                    Domain::ObjectArray(child) => {
                        value["type"] = json!("object_array");
                        value["array"] = json!("required");
                        value["empty"] = json!("preserved");
                        value["element_null"] = json!("refused");
                        value["presence_plan"] = child.describe();
                    }
                    Domain::RecursiveObject { owner, array } => {
                        value["type"] = json!(if *array { "object_array" } else { "object" });
                        if *array {
                            value["array"] = json!("required");
                            value["empty"] = json!("preserved");
                            value["element_null"] = json!("refused");
                        }
                        value["recursive_source_object"] = json!(owner);
                        value["object_depth_limit"] = json!(OBJECT_DEPTH_LIMIT);
                    }
                }
                (name, value)
            })
            .collect();
        let mut description = json!({"scope":"required_and_presence_constraint_members_only","source_object":self.owner,"fields":fields,"at_least_one":self.at_least_one});
        if !self.just_one.is_empty() {
            description["just_one"] = json!(self.just_one);
        }
        if self.complete {
            description["scope"] = json!("complete_projected_record_structure");
            description["unknown_members"] = json!("refused");
            if !self.omissions.is_empty() {
                description["unconverted_members"] = json!(self.omissions);
            }
            description["requires_when_present"] = json!(self.companions);
            description["lexical_semantics"] = json!("outside_this_plan");
        }
        description
    }
}

fn numeric_domain(attr: &Value) -> Result<Domain, Error> {
    let Some(enumeration) = attr.get("enum") else {
        return Ok(if attr["type"] == "long_t" {
            Domain::Long
        } else {
            Domain::Integer
        });
    };
    let enumeration = enumeration
        .as_object()
        .filter(|codes| !codes.is_empty() && codes.len() <= 256)
        .ok_or_else(|| {
            invalid("source presence requires a bounded nonempty integer enumeration")
        })?;
    let mut codes = BTreeSet::new();
    for (key, definition) in enumeration {
        let code = key
            .parse::<u64>()
            .map_err(|_| invalid("source presence enumeration code unsupported"))?;
        if key != &code.to_string()
            || definition["caption"]
                .as_str()
                .is_none_or(|text| text.trim().is_empty() || text.len() > 4096)
            || !codes.insert(code)
        {
            return Err(invalid(
                "source presence enumeration code or caption ambiguous",
            ));
        }
    }
    Ok(if attr["is_array"] == true {
        Domain::EnumerationArray(codes)
    } else {
        Domain::Enumeration(codes)
    })
}

#[cfg(test)]
use crate::raw_document::RawDocument;
#[cfg(test)]
#[path = "uid_source_presence_tests.rs"]
mod tests;
