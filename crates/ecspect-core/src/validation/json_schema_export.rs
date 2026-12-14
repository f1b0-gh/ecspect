//! Optional derived structural assertions; native admission remains authoritative.
use super::*;
use serde_json::value::{RawValue, to_raw_value};

pub(super) type Json = Box<RawValue>;
pub(super) fn data<T: Serialize + ?Sized>(value: &T) -> Result<Json, Error> {
    Ok(to_raw_value(value)?)
}
pub(super) fn object<const N: usize>(fields: [(&str, Json); N]) -> Result<Json, Error> {
    data(&fields.into_iter().collect::<BTreeMap<_, _>>())
}
pub(super) fn typed(kind: &str) -> Result<Json, Error> {
    object([("type", data(kind)?)])
}
pub(super) fn combine(keyword: &str, schemas: Vec<Json>) -> Result<Json, Error> {
    if schemas.is_empty() {
        return data(&true);
    }
    object([(keyword, data(&schemas)?)])
}
// Port of the former compiler's nested place idiom. Separate allOf branches
// retain complementary paths without merging unrelated object-array elements.
pub(super) fn place(path: &str, mut schema: Json, required: bool) -> Result<Json, Error> {
    for part in path.rsplit('.') {
        let mut fields = BTreeMap::from([
            ("type", data("object")?),
            ("additionalProperties", data(&true)?),
            ("properties", object([(part, schema)])?),
        ]);
        if required {
            fields.insert("required", data(&[part])?);
        }
        schema = data(&fields)?;
    }
    Ok(schema)
}
fn literal(value: &Literal) -> Result<Json, Error> {
    match value {
        Literal::String(value) => data(value),
        Literal::Bool(value) => data(value),
        Literal::Number(value) => value.to_raw_json_number(),
        Literal::Array(values) => data(&values.iter().map(literal).collect::<Result<Vec<_>, _>>()?),
        Literal::Object(values) => data(
            &values
                .iter()
                .map(|(key, value)| Ok((key, literal(value)?)))
                .collect::<Result<BTreeMap<_, _>, Error>>()?,
        ),
    }
}
fn enumeration(values: &[Literal]) -> Result<Json, Error> {
    object([(
        "enum",
        data(&values.iter().map(literal).collect::<Result<Vec<_>, _>>()?)?,
    )])
}
fn integer(minimum: i64, maximum: i64) -> Result<Json, Error> {
    object([
        ("type", data("integer")?),
        ("minimum", data(&minimum)?),
        ("maximum", data(&maximum)?),
    ])
}
#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
struct NativeCheck {
    path: String,
    check: &'static str,
}
#[derive(Default)]
struct Export {
    checks: BTreeSet<NativeCheck>,
    relations: Vec<Json>,
}
impl Export {
    fn native(&mut self, path: &str, check: &'static str) {
        self.checks.insert(NativeCheck {
            path: path.into(),
            check,
        });
    }
    fn body(&mut self, body: &Body, prefix: &str) -> Result<Json, Error> {
        let mut clauses = vec![typed("object")?];
        for (name, field) in &body.fields {
            let path = full(prefix, name);
            clauses.push(place(name, self.field(field, &path)?, field.required)?);
            if field.required && field.presence.is_some() {
                clauses.push(self.present(body, name)?);
            }
            if field.owns_presence
                && let Some(selection) = &field.presence
            {
                clauses.push(self.selection_checks(name, selection)?);
            }
        }
        for forbidden in &body.forbidden {
            clauses.push(place(&forbidden.path, data(&false)?, false)?);
        }
        for (keyword, groups) in [("anyOf", &body.any_of), ("oneOf", &body.one_of)] {
            if !groups.is_empty() {
                clauses.push(self.groups(body, keyword, groups)?);
            }
        }
        for group in &body.not_together {
            clauses.push(object([("not", self.group(body, group)?)])?);
        }
        for (trigger, groups) in &body.dependencies {
            clauses.push(object([
                ("if", self.present(body, trigger)?),
                ("then", self.groups(body, "anyOf", groups)?),
            ])?);
        }
        for (trigger, condition) in &body.when_present {
            clauses.push(object([
                ("if", self.present(body, trigger)?),
                ("then", self.body(condition, prefix)?),
            ])?);
        }
        for variant in &body.variants {
            clauses.push(self.variant(variant, prefix)?);
        }
        for dependency in &body.value_dependencies {
            clauses.push(self.dependency(body, dependency)?);
        }
        combine("allOf", clauses)
    }
    fn group(&self, body: &Body, group: &[String]) -> Result<Json, Error> {
        combine(
            "allOf",
            group
                .iter()
                .map(|p| self.present(body, p))
                .collect::<Result<_, _>>()?,
        )
    }
    fn groups(&self, body: &Body, keyword: &str, groups: &[Vec<String>]) -> Result<Json, Error> {
        combine(
            keyword,
            groups
                .iter()
                .map(|g| self.group(body, g))
                .collect::<Result<_, _>>()?,
        )
    }
    fn variant(&mut self, variant: &Variant, prefix: &str) -> Result<Json, Error> {
        let mut clauses = vec![place(
            &variant.field,
            object([
                ("type", data("string")?),
                ("enum", data(&variant.cases.keys().collect::<Vec<_>>())?),
            ])?,
            variant.required,
        )?];
        for (tag, body) in &variant.cases {
            clauses.push(object([
                (
                    "if",
                    place(&variant.field, object([("const", data(tag)?)])?, true)?,
                ),
                ("then", self.body(body, prefix)?),
            ])?);
        }
        if !variant.required
            && let Some(body) = &variant.untagged
        {
            clauses.push(object([
                (
                    "if",
                    object([("not", place(&variant.field, data(&true)?, true)?)])?,
                ),
                ("then", self.body(body, prefix)?),
            ])?);
        }
        combine("allOf", clauses)
    }
    fn selected(&self, selection: &presence::Selection) -> Result<Json, Error> {
        let mut clauses = selection
            .cases
            .iter()
            .map(|tag| place(&selection.tag, object([("const", data(tag)?)])?, true))
            .collect::<Result<Vec<_>, Error>>()?;
        if selection.untagged {
            clauses.push(combine(
                "allOf",
                vec![
                    typed("object")?,
                    object([("not", place(&selection.tag, data(&true)?, true)?)])?,
                ],
            )?);
        }
        // The admitted selection always has a case or the untagged alternative.
        combine("anyOf", clauses)
    }
    fn present(&self, body: &Body, path: &str) -> Result<Json, Error> {
        if let Some(field) = body.fields.get(path) {
            let Some(selection) = &field.presence else {
                return place(path, data(&true)?, true);
            };
            let selected = self.selected(selection)?;
            let mut clauses = vec![
                place(path, selected.clone(), true)?,
                place(
                    path,
                    object([("type", data("array")?), ("contains", selected)])?,
                    true,
                )?,
            ];
            if selection.empty_array {
                clauses.push(place(
                    path,
                    object([("type", data("array")?), ("maxItems", data(&0_u64)?)])?,
                    true,
                )?);
            }
            if let Some(marker) = &selection.marker {
                clauses.push(combine(
                    "allOf",
                    vec![
                        place(path, typed("array")?, true)?,
                        place(marker, object([("const", data("empty")?)])?, true)?,
                    ],
                )?);
            }
            return combine("anyOf", clauses);
        }
        let mut clauses = Vec::new();
        for (name, field) in &body.fields {
            if let Some(suffix) = path.strip_prefix(&format!("{name}."))
                && let Some(child) = &field.body
            {
                clauses.push(place(name, self.present(child, suffix)?, true)?);
            }
        }
        if clauses.is_empty() {
            data(&false)
        } else {
            combine("anyOf", clauses)
        }
    }
    fn count(&self, selected: Json, min: u64, max: Option<u64>) -> Result<Json, Error> {
        let mut array = BTreeMap::from([
            ("type", data("array")?),
            ("contains", selected.clone()),
            ("minContains", data(&min)?),
        ]);
        if let Some(max) = max {
            array.insert("maxContains", data(&max)?);
        }
        let scalar = if min > 1 || (min == 1 && max == Some(0)) {
            data(&false)?
        } else if min == 1 {
            selected
        } else if max == Some(0) {
            object([("not", selected)])?
        } else {
            data(&true)?
        };
        combine(
            "anyOf",
            vec![
                data(&array)?,
                combine("allOf", vec![object([("not", typed("array")?)])?, scalar])?,
            ],
        )
    }
    fn selection_checks(&self, name: &str, selection: &presence::Selection) -> Result<Json, Error> {
        let mut clauses = Vec::new();
        if let Some(max) = selection.max {
            clauses.push(place(
                name,
                self.count(self.selected(selection)?, 0, Some(max))?,
                false,
            )?);
        }
        if let Some(marker) = &selection.marker {
            clauses.push(object([
                ("if", place(marker, data(&true)?, true)?),
                (
                    "then",
                    place(
                        name,
                        combine(
                            "allOf",
                            vec![
                                typed("array")?,
                                self.count(self.selected(selection)?, 0, Some(0))?,
                            ],
                        )?,
                        true,
                    )?,
                ),
            ])?);
        }
        combine("allOf", clauses)
    }
    fn dependency(&self, body: &Body, dependency: &ValueDependencyPlan) -> Result<Json, Error> {
        let value = object([("const", literal(&dependency.value)?)])?;
        let predicate = match &dependency.predicate {
            values::Predicate::Equals => value,
            values::Predicate::Contains(field) => {
                let item = match field {
                    Some(path) => place(path, value, true)?,
                    None => value,
                };
                object([("type", data("array")?), ("contains", item)])?
            }
        };
        object([
            (
                "if",
                combine(
                    "allOf",
                    vec![
                        self.present(body, &dependency.field)?,
                        place(&dependency.field, predicate, true)?,
                    ],
                )?,
            ),
            (
                "then",
                self.groups(body, "anyOf", &dependency.alternatives)?,
            ),
        ])
    }
    fn domain(&mut self, domain: &Domain, path: &str, epoch: bool) -> Result<Json, Error> {
        let domain = match domain {
            Domain::String => typed("string")?,
            Domain::Bool => typed("boolean")?,
            Domain::Number => typed("number")?,
            Domain::Signed(low, high) => integer(*low, *high)?,
            Domain::Unsigned => object([
                ("type", data("integer")?),
                ("minimum", data(&0_u64)?),
                ("maximum", data(&u64::MAX)?),
            ])?,
            Domain::Object => typed("object")?,
            Domain::Json => data(&true)?,
            Domain::Ip => {
                self.native(path, "ip");
                typed("string")?
            }
            Domain::Date => {
                let number = integer(i64::MIN, i64::MAX)?;
                if epoch {
                    number
                } else {
                    self.native(path, "date_text");
                    combine("anyOf", vec![number, typed("string")?])?
                }
            }
            Domain::GeoPoint(_) => {
                self.native(path, "geo_point");
                object([("type", data(&["string", "object", "array"])?)])?
            }
        };
        Ok(domain)
    }
    fn scalar(&mut self, field: &Field, path: &str) -> Result<Json, Error> {
        let domain = self.domain(
            &field.domain,
            path,
            matches!(field.representation, Representation::EpochMillis),
        )?;
        let mut clauses = vec![domain];
        if let Some(body) = &field.body {
            clauses.push(self.body(body, path)?);
        }
        if let Some(value) = &field.minimum {
            clauses.push(object([("minimum", value.to_raw_json_number()?)])?);
        }
        if let Some(value) = &field.maximum {
            clauses.push(object([("maximum", value.to_raw_json_number()?)])?);
        }
        for (keyword, bound) in [
            ("minLength", field.min_length),
            ("maxLength", field.max_length),
        ] {
            if let Some(bound) = bound {
                clauses.push(object([(keyword, data(&bound)?)])?);
            }
        }
        if !field.values.is_empty() {
            clauses.push(enumeration(&field.values)?);
        }
        if field.lexical.is_some() {
            self.native(path, "lexical");
        }
        combine("allOf", clauses)
    }
    fn field(&mut self, field: &Field, path: &str) -> Result<Json, Error> {
        let mut clauses = vec![self.value(field, path)?];
        for count in &field.counts {
            let selected = place(
                &count.selector,
                object([("const", data(&count.case)?)])?,
                true,
            )?;
            clauses.push(self.count(selected, count.min, count.max)?);
        }
        combine("allOf", clauses)
    }
    fn value(&mut self, field: &Field, path: &str) -> Result<Json, Error> {
        if matches!(field.representation, Representation::Dictionary) {
            return object([
                ("type", data("object")?),
                (
                    "additionalProperties",
                    combine(
                        "anyOf",
                        vec![
                            typed("string")?,
                            object([("type", data("array")?), ("items", typed("string")?)])?,
                        ],
                    )?,
                ),
            ]);
        }
        let scalar = self.scalar(field, path)?;
        if matches!(field.domain, Domain::Json) {
            return Ok(scalar);
        }
        if matches!(field.representation, Representation::DatePair) {
            let pair = object([
                ("type", data("array")?),
                (
                    "prefixItems",
                    data(&[
                        combine("allOf", vec![scalar.clone(), typed("number")?])?,
                        combine("allOf", vec![scalar.clone(), typed("string")?])?,
                    ])?,
                ),
                ("minItems", data(&2_u64)?),
                ("maxItems", data(&2_u64)?),
                ("items", data(&false)?),
            ])?;
            return combine("anyOf", vec![scalar, pair]);
        }
        if let Representation::KeywordTuple(slots) = &field.representation {
            let mut items = Vec::new();
            for (index, slot) in slots.iter().enumerate() {
                let mut clauses = vec![scalar.clone()];
                if !slot.choices.is_empty() {
                    clauses.push(object([("enum", data(&slot.choices)?)])?);
                }
                if slot.lexical.is_some() {
                    self.native(&format!("{path}[{index}]"), "lexical");
                }
                items.push(combine("allOf", clauses)?);
            }
            return object([
                ("type", data("array")?),
                ("prefixItems", data(&items)?),
                ("items", data(&false)?),
                ("minItems", data(&slots.len())?),
                ("maxItems", data(&slots.len())?),
            ]);
        }
        let scalar_with_contains = match &field.contains {
            Some(values) => combine("allOf", vec![scalar.clone(), enumeration(values)?])?,
            None => scalar.clone(),
        };
        if field.shape == Shape::Scalar {
            return Ok(scalar_with_contains);
        }
        let mut array = BTreeMap::from([("type", data("array")?), ("items", scalar)]);
        for (keyword, bound) in [("minItems", field.min_items), ("maxItems", field.max_items)] {
            if let Some(bound) = bound {
                array.insert(keyword, data(&bound)?);
            }
        }
        if let Some(values) = &field.contains {
            array.insert("contains", enumeration(values)?);
        }
        let array = data(&array)?;
        if field.shape == Shape::Array {
            Ok(array)
        } else {
            combine("anyOf", vec![scalar_with_contains, array])
        }
    }
}
impl Export {
    fn schema(&mut self, plan: &SchemaPlan) -> Result<Json, Error> {
        self.relations("json_text", &plan.json_text)?;
        self.relations("environment", &plan.environment)?;
        self.relations("graphs", &plan.graphs)?;
        self.relations("links", &plan.links)?;
        self.relations("references", &plan.references)?;
        self.relations("trees", &plan.trees)?;
        self.body(&plan.body, "")
    }
    fn relations<T: Serialize>(&mut self, kind: &'static str, values: &[T]) -> Result<(), Error> {
        if !values.is_empty() {
            self.native("", kind);
            self.relations
                .push(object([("kind", data(kind)?), ("items", data(values)?)])?);
        }
        Ok(())
    }
    fn document(
        &self,
        body: Json,
        scope: &str,
        mut fields: BTreeMap<&str, Json>,
    ) -> Result<String, Error> {
        if !self.relations.is_empty() {
            fields.insert(
                "x-ecspect-native-relations",
                object([
                    ("format_version", data(&1_u32)?),
                    ("validation_required", data(&true)?),
                    ("groups", data(&self.relations)?),
                ])?,
            );
        }
        fields.extend([
            (
                "$schema",
                data("https://json-schema.org/draft/2020-12/schema")?,
            ),
            ("allOf", data(&[body])?),
            ("x-ecspect-native-checks", data(&self.checks)?),
            ("x-ecspect-scope", data(scope)?),
        ]);
        Ok(data(&fields)?.get().to_owned())
    }
    fn event(&mut self, plan: &EventPlan) -> Result<Json, Error> {
        let mut clauses = vec![
            self.schema(&plan.categories)?,
            place(
                "ecspect.class",
                object([("const", data(&plan.class)?)])?,
                true,
            )?,
            place(
                "ecspect.activity",
                object([("enum", data(&plan.activities)?)])?,
                true,
            )?,
        ];
        if let Some(fields) = &plan.fields {
            clauses.push(self.schema(fields)?);
        }
        combine("allOf", clauses)
    }
    fn required(&mut self, need: &requirements::Required) -> Result<Json, Error> {
        let path = need
            .route
            .iter()
            .map(|step| step.field.as_str())
            .collect::<Vec<_>>()
            .join(".");
        let mut clauses = vec![self.domain(&need.domain, &path, false)?];
        if need.domain.is_string() {
            clauses.push(object([("minLength", data(&1_u64)?)])?);
        }
        if !need.native_values.is_empty() {
            clauses.push(object([("enum", data(&need.native_values)?)])?);
        }
        if !need.allowed_values.is_empty() {
            clauses.push(enumeration(&need.allowed_values)?);
        }
        let scalar = combine("allOf", clauses)?;
        let array = object([
            ("type", data("array")?),
            ("minItems", data(&1_u64)?),
            ("items", scalar.clone()),
        ])?;
        let mut value = if need.array_only {
            array
        } else {
            combine("anyOf", vec![scalar, array])?
        };
        for step in need.route.iter().rev() {
            if step.array {
                value = object([
                    ("type", data("array")?),
                    ("minItems", data(&1_u64)?),
                    ("items", value),
                ])?;
            }
            value = place(&step.field, value, true)?;
        }
        Ok(value)
    }
    fn requirements(&mut self, plan: &RequirementsPlan) -> Result<Json, Error> {
        let mut clauses = vec![typed("object")?];
        for need in &plan.all {
            clauses.push(self.required(need)?);
        }
        if !plan.alternatives.is_empty() {
            let mut alternatives = Vec::new();
            for group in &plan.alternatives {
                let mut fields = Vec::new();
                for need in group {
                    fields.push(self.required(need)?);
                }
                alternatives.push(combine("allOf", fields)?);
            }
            clauses.push(combine("anyOf", alternatives)?);
        }
        combine("allOf", clauses)
    }
}
pub(super) fn raw_schema(text: String) -> Result<Json, Error> {
    Ok(RawValue::from_string(text)?)
}
pub(super) fn unclassified() -> Result<Json, Error> {
    let names = |prefix: &str, pattern: &str| -> Result<Json, Error> {
        object([(
            "not",
            combine(
                "anyOf",
                vec![
                    object([(
                        "enum",
                        data(&[format!("{prefix}class"), format!("{prefix}activity")])?,
                    )])?,
                    object([("pattern", data(pattern)?)])?,
                ],
            )?,
        )])
    };
    // Exact names use enum. The prefix pattern has no end anchor, so a trailing
    // newline cannot turn a distinct literal key into a reserved classification.
    object([
        ("type", data("object")?),
        (
            "propertyNames",
            names("ecspect.", r"^ecspect\.(class|activity)\.")?,
        ),
        (
            "properties",
            object([(
                "ecspect",
                object([
                    ("type", data("object")?),
                    ("propertyNames", names("", r"^(class|activity)\.")?),
                ])?,
            )])?,
        ),
    ])
}
impl SchemaPlan {
    /// Export derived field assertions; named native checks still require Rust.
    /// Nested ECS objects are expected; flat-key compatibility is separate.
    /// # Errors
    /// Returns serialization errors; annotated relation checks still require native Rust.
    pub fn export_json_schema(&self) -> Result<String, Error> {
        let mut export = Export::default();
        let body = export.schema(self)?;
        export.document(
            body,
            "field-plan; native class/publication admission required",
            BTreeMap::new(),
        )
    }
}
impl EventPlan {
    /// Export the class's activities, category and field constraints.
    /// This does not select one exact activity or prove producer semantics.
    /// # Errors
    /// Returns serialization errors; annotated relation checks still require native Rust.
    pub fn export_json_schema(&self) -> Result<String, Error> {
        let mut export = Export::default();
        let body = export.event(self)?;
        export.document(
            body,
            "event-plan; producer semantics and publication not evaluated",
            BTreeMap::new(),
        )
    }
}
impl RecordPlan {
    /// Export record constraints, including nested and literal classification bans.
    /// # Errors
    /// Returns serialization errors; annotated relation checks still require native Rust.
    pub fn export_json_schema(&self) -> Result<String, Error> {
        let mut export = Export::default();
        let body = combine("allOf", vec![export.schema(&self.fields)?, unclassified()?])?;
        export.document(
            body,
            "record-plan; no event classification asserted",
            BTreeMap::new(),
        )
    }
}
impl RequirementsPlan {
    /// Export structural requirements and retain semantic needs as annotations.
    /// No event-value predicate proves those semantic commitments.
    /// # Errors
    /// Returns serialization errors.
    pub fn export_json_schema(&self) -> Result<String, Error> {
        let mut export = Export::default();
        let body = export.requirements(self)?;
        let source = self.requirements();
        export.document(
            body,
            "requirements-plan; producer semantics not evaluated",
            BTreeMap::from([
                ("x-ecspect-semantic-status", data("not_evaluated")?),
                (
                    "x-ecspect-requirements",
                    object([
                        ("format_version", data(&source.format_version)?),
                        ("domain", data(&source.domain)?),
                        ("fields", data(&source.fields)?),
                        ("any_of", data(&source.any_of)?),
                    ])?,
                ),
            ]),
        )
    }
}
#[cfg(test)]
#[path = "json_schema_plan_tests.rs"]
mod plan_tests;
#[cfg(test)]
#[path = "json_schema_export_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "json_schema_relation_tests.rs"]
mod relation_tests;
