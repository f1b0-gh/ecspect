//! Physical schema for native typed cells; admission and batch encoding are external.
use super::layout::{Layout, Node};
use arrow_schema::{DataType, Field, Schema};
use ecspect_core::{
    Error,
    raw_document::KeyBoundary,
    validation::{MappingCardinality as Cardinality, MappingRepresentation as Representation},
};
use std::{collections::HashMap, sync::Arc};

pub const LAYOUT_REVISION: &str = "ecspect-native-typed-v1";
#[derive(Clone, Copy, Debug)]
pub struct ArrowLimits {
    pub max_fields: usize,
    pub max_depth: usize,
    pub max_metadata_bytes: usize,
}
impl Default for ArrowLimits {
    fn default() -> Self {
        Self {
            max_fields: 262144,
            max_depth: 256,
            max_metadata_bytes: 16 * 1024 * 1024,
        }
    }
}
pub struct ArrowPlan {
    pub schema: Schema,
    pub fields: usize,
    pub depth: usize,
    pub metadata_bytes: usize,
}
impl ArrowPlan {
    pub fn compile(layout: &Layout) -> Result<Self, Error> {
        Self::compile_with_limits(layout, ArrowLimits::default())
    }
    pub fn compile_with_limits(layout: &Layout, limits: ArrowLimits) -> Result<Self, Error> {
        let ceiling = ArrowLimits::default();
        if limits.max_fields == 0
            || limits.max_fields > ceiling.max_fields
            || limits.max_depth == 0
            || limits.max_depth > ceiling.max_depth
            || limits.max_metadata_bytes == 0
            || limits.max_metadata_bytes > ceiling.max_metadata_bytes
        {
            return Err(invalid("invalid Arrow schema limits"));
        }
        if !layout.root.path.is_empty() || layout.root.field.is_some() {
            return Err(invalid("invalid native storage root"));
        }
        let mut budget = Budget {
            limits,
            fields: 0,
            depth: 0,
            bytes: 0,
        };
        let metadata = HashMap::from([("ecspect.native.layout".into(), LAYOUT_REVISION.into())]);
        budget.metadata(&metadata)?;
        let mut fields = Vec::new();
        for (name, child) in &layout.root.children {
            fields.push(logical(name, child, 1, &mut budget)?);
        }
        if fields.is_empty() {
            return Err(invalid("empty native physical schema"));
        }
        Ok(Self {
            schema: Schema::new_with_metadata(fields, metadata),
            fields: budget.fields,
            depth: budget.depth,
            metadata_bytes: budget.bytes,
        })
    }
    pub fn verify(&self, schema: &Schema) -> Result<(), Error> {
        if self.schema == *schema {
            Ok(())
        } else {
            Err(invalid(
                "physical schema differs from the admitted native layout",
            ))
        }
    }
}
fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
struct Budget {
    limits: ArrowLimits,
    fields: usize,
    depth: usize,
    bytes: usize,
}
impl Budget {
    fn at_depth(&mut self, depth: usize) -> Result<(), Error> {
        if depth > self.limits.max_depth {
            return Err(invalid("physical Arrow depth limit exceeded"));
        }
        self.depth = self.depth.max(depth);
        Ok(())
    }
    fn bytes(&mut self, count: usize) -> Result<(), Error> {
        if count > self.limits.max_metadata_bytes.saturating_sub(self.bytes) {
            return Err(invalid("physical Arrow name/metadata byte limit exceeded"));
        }
        self.bytes += count;
        Ok(())
    }
    fn metadata(&mut self, metadata: &HashMap<String, String>) -> Result<(), Error> {
        for (key, value) in metadata {
            self.bytes(key.len())?;
            self.bytes(value.len())?;
        }
        Ok(())
    }
    fn field(
        &mut self,
        name: &str,
        data_type: DataType,
        nullable: bool,
        depth: usize,
    ) -> Result<Field, Error> {
        self.at_depth(depth)?;
        if self.fields >= self.limits.max_fields {
            return Err(invalid("physical Arrow field count limit exceeded"));
        }
        self.fields += 1;
        self.bytes(name.len())?;
        Ok(Field::new(name, data_type, nullable))
    }
}
fn has(node: &Node, representation: Representation) -> bool {
    node.field
        .as_ref()
        .is_some_and(|field| field.representations.contains(&representation))
}
fn boundary(node: &Node) -> KeyBoundary {
    node.field
        .as_ref()
        .map_or(KeyBoundary::Structural, |field| field.boundary)
}
fn kind(node: &Node) -> &str {
    node.field.as_ref().map_or("object", |field| field.kind)
}
fn cardinality(node: &Node) -> Cardinality {
    node.field
        .as_ref()
        .map_or(Cardinality::Scalar, |field| field.cardinality)
}
fn logical(name: &str, node: &Node, depth: usize, budget: &mut Budget) -> Result<Field, Error> {
    budget.at_depth(depth)?;
    if boundary(node) != KeyBoundary::Structural && !node.children.is_empty() {
        return Err(invalid("children cross an atomic native boundary"));
    }
    let mut fields = vec![budget.field("state", DataType::Int32, false, depth + 1)?];
    if boundary(node) == KeyBoundary::Opaque || has(node, Representation::Dictionary) {
        let value = scalar(node, depth + 1, budget)?;
        fields.push(budget.field("value", value, true, depth + 1)?);
    } else {
        if cardinality(node) != Cardinality::Array {
            let value = scalar(node, depth + 1, budget)?;
            fields.push(budget.field("value", value, true, depth + 1)?);
        }
        if cardinality(node) != Cardinality::Scalar
            && (!has(node, Representation::DatePair) || has(node, Representation::Native))
        {
            let value = scalar(node, depth + 2, budget)?;
            let element = budget.field("element", value, false, depth + 2)?;
            fields.push(budget.field(
                "items",
                DataType::List(Arc::new(element)),
                true,
                depth + 1,
            )?);
        }
        if has(node, Representation::DatePair) {
            if kind(node) != "date" {
                return Err(invalid("date pair attached to a non-date native field"));
            }
            let epoch = numeric(DataType::Int64, false, depth + 2, budget)?;
            let pair = vec![
                budget.field("epoch", epoch, false, depth + 2)?,
                budget.field("text", DataType::Utf8, false, depth + 2)?,
            ];
            fields.push(budget.field("pair", DataType::Struct(pair.into()), true, depth + 1)?);
        }
    }
    if fields.len() == 1 {
        return Err(invalid("native field has no physical payload branch"));
    }
    let metadata = HashMap::from([
        ("ecspect.native.path".into(), node.path.clone()),
        ("ecspect.native.type".into(), kind(node).into()),
    ]);
    budget.metadata(&metadata)?;
    Ok(budget
        .field(name, DataType::Struct(fields.into()), false, depth)?
        .with_metadata(metadata))
}
fn scalar(node: &Node, depth: usize, budget: &mut Budget) -> Result<DataType, Error> {
    budget.at_depth(depth)?;
    match boundary(node) {
        KeyBoundary::Structural => {
            if !matches!(kind(node), "object" | "nested") {
                return Err(invalid("non-object structural native type"));
            }
            let mut fields = Vec::new();
            for (name, child) in &node.children {
                fields.push(logical(name, child, depth + 1, budget)?);
            }
            if fields.is_empty() {
                // Parquet needs a leaf even when the admitted object is empty.
                fields.push(budget.field("empty", DataType::Boolean, false, depth + 1)?);
            }
            Ok(DataType::Struct(fields.into()))
        }
        KeyBoundary::Dictionary => dictionary(depth, budget),
        KeyBoundary::Opaque if kind(node) == "json" => Ok(DataType::Utf8),
        KeyBoundary::Opaque => Err(invalid("unsupported opaque native type")),
        KeyBoundary::Leaf => match kind(node) {
            "boolean" => Ok(DataType::Boolean),
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" | "ip" => Ok(DataType::Utf8),
            "byte" | "short" | "integer" => numeric(DataType::Int32, false, depth, budget),
            "long" => numeric(DataType::Int64, false, depth, budget),
            "unsigned_long" => numeric(DataType::Decimal128(20, 0), false, depth, budget),
            "float" | "double" | "half_float" | "scaled_float" => {
                numeric(DataType::Float64, true, depth, budget)
            }
            "date" => date(node, depth, budget),
            "geo_point" => geo(depth, budget),
            _ => Err(invalid("unsupported physical native type")),
        },
    }
}
fn numeric(
    value: DataType,
    floating: bool,
    depth: usize,
    budget: &mut Budget,
) -> Result<DataType, Error> {
    Ok(DataType::Struct(
        vec![
            // Overflowing JSON decimals have no finite binary approximation.
            budget.field("value", value, floating, depth + 1)?,
            budget.field("token", DataType::Utf8, !floating, depth + 1)?,
        ]
        .into(),
    ))
}
fn date(node: &Node, depth: usize, budget: &mut Budget) -> Result<DataType, Error> {
    if node.field.as_ref().is_some_and(|field| {
        field.representations.len() == 1 && has(node, Representation::EpochMillis)
    }) {
        return numeric(DataType::Int64, false, depth, budget);
    }
    let epoch = numeric(DataType::Int64, false, depth + 1, budget)?;
    Ok(DataType::Struct(
        vec![
            budget.field("kind", DataType::Int32, false, depth + 1)?,
            budget.field("epoch", epoch, true, depth + 1)?,
            budget.field("text", DataType::Utf8, true, depth + 1)?,
        ]
        .into(),
    ))
}
fn geo(depth: usize, budget: &mut Budget) -> Result<DataType, Error> {
    let number = numeric(DataType::Float64, true, depth + 2, budget)?;
    let element = budget.field("element", number, false, depth + 2)?;
    Ok(DataType::Struct(
        vec![
            budget.field("kind", DataType::Int32, false, depth + 1)?,
            budget.field("hash", DataType::Utf8, true, depth + 1)?,
            budget.field(
                "coordinates",
                DataType::List(Arc::new(element)),
                true,
                depth + 1,
            )?,
        ]
        .into(),
    ))
}
fn dictionary(depth: usize, budget: &mut Budget) -> Result<DataType, Error> {
    let mut fields = Vec::new();
    for (name, data_type, nullable) in [
        ("parent", DataType::Int32, true),
        ("key", DataType::Utf8, true),
        ("kind", DataType::Int32, false),
        ("boolean", DataType::Boolean, true),
        ("text", DataType::Utf8, true),
        ("number", DataType::Float64, true),
        ("token", DataType::Utf8, true),
    ] {
        fields.push(budget.field(name, data_type, nullable, depth + 2)?);
    }
    let element = budget.field("element", DataType::Struct(fields.into()), false, depth + 1)?;
    Ok(DataType::List(Arc::new(element)))
}
