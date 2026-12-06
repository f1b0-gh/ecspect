//! Native cells to physical columns. RecordCodec must still admit the dataset.
use super::{
    arrow_schema::ArrowPlan,
    arrow_values::{self, Limits, Value},
    dictionary_nodes::{DictionaryNodes, NodeKind, TreeLimits, TreeNode},
    layout::{Layout, Node},
    numbers::{NumericCell, PhysicalNumber},
    rows::{Cell, GeoCell, RowLimits, Rows},
};
use arrow_array::RecordBatch;
use arrow_schema::{DataType, Field, Fields};
use ecspect_core::{Error, raw_document::KeyBoundary};
use std::sync::Arc;

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}
fn fields(data_type: &DataType) -> Result<&Fields, Error> {
    match data_type {
        DataType::Struct(fields) => Ok(fields),
        _ => Err(invalid("physical struct required")),
    }
}
fn structure<'a, 'b>(value: &'a Value<'b>, width: usize) -> Result<&'a [Value<'b>], Error> {
    match value {
        Value::Struct(values) if values.len() == width => Ok(values),
        _ => Err(invalid("physical struct width mismatch")),
    }
}
fn list<'a, 'b>(value: &'a Value<'b>) -> Result<&'a [Value<'b>], Error> {
    match value {
        Value::List(values) => Ok(values),
        _ => Err(invalid("physical list required")),
    }
}
fn text<'a>(value: &Value<'a>) -> Result<&'a str, Error> {
    match value {
        Value::Text(text) => Ok(text),
        _ => Err(invalid("physical text required")),
    }
}
fn integer(value: &Value<'_>) -> Result<i32, Error> {
    match value {
        Value::I32(number) => Ok(*number),
        _ => Err(invalid("physical discriminator required")),
    }
}
fn null(value: &Value<'_>) -> Result<(), Error> {
    if matches!(value, Value::Null) {
        Ok(())
    } else {
        Err(invalid("inactive physical payload must be null"))
    }
}
fn kind(node: &Node) -> &str {
    node.field.as_ref().map_or("object", |f| f.kind)
}

pub struct PhysicalRows<'a> {
    layout: &'a Layout,
    rows: Rows<'a>,
    plan: ArrowPlan,
}
impl<'a> PhysicalRows<'a> {
    /// Preserve published IDs without changing the admitted native shape or values.
    pub fn with_table_schema(
        layout: &'a Layout,
        limits: RowLimits,
        table: &::arrow_schema::Schema,
    ) -> Result<Self, Error> {
        let mut codec = Self::new(layout, limits)?;
        codec.plan.schema = super::field_ids::bind(&codec.plan.schema, table)?;
        Ok(codec)
    }

    pub fn new(layout: &'a Layout, limits: RowLimits) -> Result<Self, Error> {
        Ok(Self {
            layout,
            rows: Rows::new(layout, limits)?,
            plan: ArrowPlan::compile(layout)?,
        })
    }
    pub fn encode(&self, cells: &[Cell], limits: Limits) -> Result<RecordBatch, Error> {
        if cells.len() > limits.max_rows.min(Limits::default().max_rows) {
            return Err(invalid("physical row count exceeded"));
        }
        // Preflight one bounded logical row at a time. No full-batch intermediate
        // values are retained until the aggregate intermediate budget passes.
        let mut budget = IntermediateBudget::new(limits);
        for cell in cells {
            self.rows.decode(cell)?;
            for value in self.lower_root(cell)? {
                budget.visit(&value)?;
            }
        }
        let values = cells
            .iter()
            .map(|cell| self.lower_root(cell))
            .collect::<Result<Vec<_>, _>>()?;
        arrow_values::encode(Arc::new(self.plan.schema.clone()), &values, limits)
    }
    pub fn decode(&self, batch: &RecordBatch, limits: Limits) -> Result<Vec<Cell>, Error> {
        let values = arrow_values::decode(batch, &self.plan.schema, limits)?;
        let mut cells = Vec::with_capacity(values.len());
        for row in &values {
            let cell = Cell::Struct(
                self.layout
                    .root
                    .children
                    .values()
                    .zip(self.plan.schema.fields())
                    .zip(row)
                    .map(|((node, field), value)| lift(node, field, value))
                    .collect::<Result<Vec<_>, _>>()?,
            );
            self.rows.decode(&cell)?;
            cells.push(cell);
        }
        Ok(cells)
    }
    fn lower_root<'b>(&self, cell: &'b Cell) -> Result<Vec<Value<'b>>, Error> {
        let Cell::Struct(children) = cell else {
            return Err(invalid("native root struct required"));
        };
        if children.len() != self.layout.root.children.len() {
            return Err(invalid("native root width mismatch"));
        }
        self.layout
            .root
            .children
            .values()
            .zip(self.plan.schema.fields())
            .zip(children)
            .map(|((node, field), cell)| lower(node, field, cell))
            .collect()
    }
}

struct IntermediateBudget {
    values: usize,
    bytes: usize,
    max_values: usize,
    max_bytes: usize,
}
impl IntermediateBudget {
    fn new(limits: Limits) -> Self {
        let ceiling = Limits::default();
        Self {
            values: 0,
            bytes: 0,
            max_values: limits.max_values.min(ceiling.max_values),
            max_bytes: limits.max_bytes.min(ceiling.max_bytes),
        }
    }
    fn visit(&mut self, value: &Value<'_>) -> Result<(), Error> {
        self.values += 1;
        self.bytes = self
            .bytes
            .checked_add(16)
            .ok_or_else(|| invalid("physical byte overflow"))?;
        if let Value::Text(text) = value {
            self.bytes = self
                .bytes
                .checked_add(text.len())
                .ok_or_else(|| invalid("physical byte overflow"))?;
        }
        if self.values > self.max_values || self.bytes > self.max_bytes {
            return Err(invalid("physical intermediate budget exceeded"));
        }
        if let Value::List(values) | Value::Struct(values) = value {
            for value in values {
                self.visit(value)?;
            }
        }
        Ok(())
    }
}

// Presence tags are part of ecspect-native-typed-v1, independent of Cell enum order.
fn lower<'a>(node: &Node, field: &Field, cell: &'a Cell) -> Result<Value<'a>, Error> {
    let (state, branch) = match cell {
        Cell::Missing => (0, ""),
        Cell::Null => (1, ""),
        Cell::List(_) => (3, "items"),
        Cell::DatePair(..) => (4, "pair"),
        _ => (2, "value"),
    };
    let schema = fields(field.data_type())?;
    let mut values = vec![Value::I32(state)];
    let mut selected = branch.is_empty();
    for payload in schema.iter().skip(1) {
        if payload.name() != branch {
            values.push(Value::Null);
            continue;
        }
        selected = true;
        values.push(match cell {
            Cell::List(items) => {
                let DataType::List(element) = payload.data_type() else {
                    return Err(invalid("physical items schema required"));
                };
                Value::List(
                    items
                        .iter()
                        .map(|cell| lower_scalar(node, element.data_type(), cell))
                        .collect::<Result<_, _>>()?,
                )
            }
            Cell::DatePair(epoch, text) => Value::Struct(vec![
                lower_number(epoch, &DataType::Int64)?,
                Value::Text(text),
            ]),
            _ => lower_scalar(node, payload.data_type(), cell)?,
        });
    }
    if !selected {
        return Err(invalid("native cell has no physical branch"));
    }
    Ok(Value::Struct(values))
}
fn lift(node: &Node, field: &Field, value: &Value<'_>) -> Result<Cell, Error> {
    let schema = fields(field.data_type())?;
    let values = structure(value, schema.len())?;
    let state = integer(
        values
            .first()
            .ok_or_else(|| invalid("missing presence state"))?,
    )?;
    let branch = match state {
        0 | 1 => "",
        2 => "value",
        3 => "items",
        4 => "pair",
        _ => return Err(invalid("unknown physical presence state")),
    };
    let mut selected = None;
    for (payload, value) in schema.iter().skip(1).zip(values.iter().skip(1)) {
        if payload.name() == branch {
            selected = Some((payload, value));
        } else {
            null(value)?;
        }
    }
    if state == 0 {
        return Ok(Cell::Missing);
    }
    if state == 1 {
        return Ok(Cell::Null);
    }
    let (payload, value) =
        selected.ok_or_else(|| invalid("presence state has no physical branch"))?;
    if matches!(value, Value::Null) {
        return Err(invalid("active physical branch is null"));
    }
    match state {
        2 => lift_scalar(node, payload.data_type(), value),
        3 => {
            let DataType::List(element) = payload.data_type() else {
                return Err(invalid("physical items schema required"));
            };
            Ok(Cell::List(
                list(value)?
                    .iter()
                    .map(|v| lift_scalar(node, element.data_type(), v))
                    .collect::<Result<_, _>>()?,
            ))
        }
        4 => {
            let values = structure(value, 2)?;
            Ok(Cell::DatePair(
                lift_number(&values[0])?,
                text(&values[1])?.to_owned(),
            ))
        }
        _ => Err(invalid("invalid active presence state")),
    }
}

fn lower_number<'a>(cell: &'a NumericCell, data_type: &DataType) -> Result<Value<'a>, Error> {
    let value = match (&cell.value, data_type) {
        (PhysicalNumber::Signed(value), DataType::Int32) => {
            Value::I32(i32::try_from(*value).map_err(|_| invalid("int32 overflow"))?)
        }
        (PhysicalNumber::Signed(value), DataType::Int64) => Value::I64(*value),
        (PhysicalNumber::UnsignedDecimal(value), DataType::Decimal128(20, 0)) => {
            Value::Decimal(*value)
        }
        (PhysicalNumber::Approximate(value), DataType::Float64) => {
            value.map_or(Value::Null, Value::F64)
        }
        _ => return Err(invalid("numeric physical representation mismatch")),
    };
    Ok(Value::Struct(vec![
        value,
        cell.token.as_deref().map_or(Value::Null, Value::Text),
    ]))
}
fn lift_number(value: &Value<'_>) -> Result<NumericCell, Error> {
    let values = structure(value, 2)?;
    let value = match &values[0] {
        Value::I32(n) => PhysicalNumber::Signed(i64::from(*n)),
        Value::I64(n) => PhysicalNumber::Signed(*n),
        Value::Decimal(n) => PhysicalNumber::UnsignedDecimal(*n),
        Value::F64(n) => PhysicalNumber::Approximate(Some(*n)),
        Value::Null => PhysicalNumber::Approximate(None),
        _ => return Err(invalid("numeric column required")),
    };
    let token = match &values[1] {
        Value::Null => None,
        value => Some(text(value)?.to_owned()),
    };
    Ok(NumericCell { value, token })
}
fn numeric_type(data_type: &DataType) -> Result<&DataType, Error> {
    fields(data_type)?
        .first()
        .map(|f| f.data_type())
        .ok_or_else(|| invalid("missing numeric column"))
}
fn date_is_epoch(data_type: &DataType) -> Result<bool, Error> {
    Ok(fields(data_type)?
        .first()
        .is_some_and(|field| field.name() == "value"))
}
fn lower_scalar<'a>(node: &Node, data_type: &DataType, cell: &'a Cell) -> Result<Value<'a>, Error> {
    Ok(match cell {
        Cell::Struct(children) => {
            let schema = fields(data_type)?;
            if children.len() != node.children.len() {
                return Err(invalid("native struct width mismatch"));
            }
            if children.is_empty() {
                Value::Struct(vec![Value::Bool(true)])
            } else {
                Value::Struct(
                    node.children
                        .values()
                        .zip(schema)
                        .zip(children)
                        .map(|((child, field), cell)| lower(child, field, cell))
                        .collect::<Result<_, _>>()?,
                )
            }
        }
        Cell::Dictionary(entries) => {
            let nodes = DictionaryNodes::new(TreeLimits::default())?.encode(entries)?;
            Value::List(
                nodes
                    .iter()
                    .map(|node| {
                        Value::Struct(vec![
                            node.parent.map_or(Value::Null, Value::I32),
                            node.key.map_or(Value::Null, Value::Text),
                            Value::I32(node.kind as i32),
                            node.boolean.map_or(Value::Null, Value::Bool),
                            node.text.map_or(Value::Null, Value::Text),
                            node.number.map_or(Value::Null, Value::F64),
                            node.token.map_or(Value::Null, Value::Text),
                        ])
                    })
                    .collect(),
            )
        }
        Cell::Bool(value) => Value::Bool(*value),
        Cell::Text(value) if kind(node) == "date" => {
            if date_is_epoch(data_type)? {
                return Err(invalid("text in epoch-only date"));
            }
            Value::Struct(vec![Value::I32(1), Value::Null, Value::Text(value)])
        }
        Cell::Text(value) | Cell::Opaque(value) => Value::Text(value),
        Cell::Number(number) if kind(node) == "date" && !date_is_epoch(data_type)? => {
            Value::Struct(vec![
                Value::I32(0),
                lower_number(number, &DataType::Int64)?,
                Value::Null,
            ])
        }
        Cell::Number(number) => lower_number(number, numeric_type(data_type)?)?,
        Cell::Geo(geo) => lower_geo(geo)?,
        _ => return Err(invalid("non-scalar cell in physical scalar branch")),
    })
}
fn lift_scalar(node: &Node, data_type: &DataType, value: &Value<'_>) -> Result<Cell, Error> {
    let boundary = node
        .field
        .as_ref()
        .map_or(KeyBoundary::Structural, |f| f.boundary);
    match boundary {
        KeyBoundary::Structural => {
            let schema = fields(data_type)?;
            let values = structure(value, schema.len())?;
            if node.children.is_empty() {
                if values != [Value::Bool(true)] {
                    return Err(invalid("invalid empty-object marker"));
                }
                return Ok(Cell::Struct(Vec::new()));
            }
            Ok(Cell::Struct(
                node.children
                    .values()
                    .zip(schema)
                    .zip(values)
                    .map(|((child, field), value)| lift(child, field, value))
                    .collect::<Result<_, _>>()?,
            ))
        }
        KeyBoundary::Dictionary => lift_dictionary(value),
        KeyBoundary::Opaque => Ok(Cell::Opaque(text(value)?.to_owned())),
        KeyBoundary::Leaf => match kind(node) {
            "boolean" => match value {
                Value::Bool(value) => Ok(Cell::Bool(*value)),
                _ => Err(invalid("boolean column required")),
            },
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" | "ip" => Ok(Cell::Text(text(value)?.to_owned())),
            "date" if !date_is_epoch(data_type)? => {
                let values = structure(value, 3)?;
                match integer(&values[0])? {
                    0 => {
                        null(&values[2])?;
                        Ok(Cell::Number(lift_number(&values[1])?))
                    }
                    1 => {
                        null(&values[1])?;
                        Ok(Cell::Text(text(&values[2])?.to_owned()))
                    }
                    _ => Err(invalid("unknown date representation")),
                }
            }
            "geo_point" => Ok(Cell::Geo(lift_geo(value)?)),
            _ => Ok(Cell::Number(lift_number(value)?)),
        },
    }
}
fn lower_geo(geo: &GeoCell) -> Result<Value<'_>, Error> {
    let (tag, hash, numbers) = match geo {
        GeoCell::Hash(text) => (0, Value::Text(text), Vec::new()),
        GeoCell::Coordinates(values) => (1, Value::Null, values.iter().collect()),
        // All physical coordinate vectors use lon/lat order, including lat/lon objects.
        GeoCell::LatLon { lat, lon } => (2, Value::Null, vec![lon, lat]),
        GeoCell::Point(values) => (3, Value::Null, values.iter().collect()),
    };
    let coordinates = if tag == 0 {
        Value::Null
    } else {
        Value::List(
            numbers
                .into_iter()
                .map(|n| lower_number(n, &DataType::Float64))
                .collect::<Result<_, _>>()?,
        )
    };
    Ok(Value::Struct(vec![Value::I32(tag), hash, coordinates]))
}
fn lift_geo(value: &Value<'_>) -> Result<GeoCell, Error> {
    let values = structure(value, 3)?;
    let tag = integer(&values[0])?;
    if tag == 0 {
        null(&values[2])?;
        return Ok(GeoCell::Hash(text(&values[1])?.to_owned()));
    }
    null(&values[1])?;
    let coordinates = list(&values[2])?
        .iter()
        .map(lift_number)
        .collect::<Result<Vec<_>, _>>()?;
    match tag {
        1 => Ok(GeoCell::Coordinates(coordinates)),
        2 => {
            let [lon, lat]: [NumericCell; 2] = coordinates
                .try_into()
                .map_err(|_| invalid("lat/lon pair width mismatch"))?;
            Ok(GeoCell::LatLon { lat, lon })
        }
        3 => Ok(GeoCell::Point(coordinates)),
        _ => Err(invalid("unknown geo representation")),
    }
}
fn lift_dictionary(value: &Value<'_>) -> Result<Cell, Error> {
    let mut nodes = Vec::new();
    for value in list(value)? {
        let values = structure(value, 7)?;
        nodes.push(TreeNode {
            parent: match &values[0] {
                Value::Null => None,
                v => Some(integer(v)?),
            },
            key: match &values[1] {
                Value::Null => None,
                v => Some(text(v)?),
            },
            kind: NodeKind::try_from(integer(&values[2])?)?,
            boolean: match &values[3] {
                Value::Null => None,
                Value::Bool(v) => Some(*v),
                _ => return Err(invalid("dictionary boolean column")),
            },
            text: match &values[4] {
                Value::Null => None,
                v => Some(text(v)?),
            },
            number: match &values[5] {
                Value::Null => None,
                Value::F64(v) => Some(*v),
                _ => return Err(invalid("dictionary numeric column")),
            },
            token: match &values[6] {
                Value::Null => None,
                v => Some(text(v)?),
            },
        });
    }
    Ok(Cell::Dictionary(
        DictionaryNodes::new(TreeLimits::default())?.decode(&nodes)?,
    ))
}
