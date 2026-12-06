//! Physical Arrow values only; native record admission remains mandatory outside this layer.
use arrow_array::builder::{
    ArrayBuilder, BooleanBuilder, Decimal128Builder, Float64Builder, Int32Builder, Int64Builder,
    ListBuilder, StringBuilder, StructBuilder,
};
use arrow_array::{
    Array, BooleanArray, Decimal128Array, Float64Array, Int32Array, Int64Array, ListArray,
    RecordBatch, StringArray, StructArray,
};
use arrow_schema::{DataType, Field, Fields, Schema};
use ecspect_core::Error;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub enum Value<'a> {
    Null,
    Bool(bool),
    I32(i32),
    I64(i64),
    F64(f64),
    Decimal(i128),
    Text(&'a str),
    List(Vec<Value<'a>>),
    Struct(Vec<Value<'a>>),
}

#[derive(Clone, Copy)]
pub struct Limits {
    pub max_rows: usize,
    pub max_values: usize,
    pub max_bytes: usize,
    pub max_fields: usize,
    pub max_depth: usize,
    pub max_schema_bytes: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_rows: 4096,
            max_values: 1_048_576,
            max_bytes: 64 * 1024 * 1024,
            max_fields: 262144,
            max_depth: 256,
            max_schema_bytes: 16 * 1024 * 1024,
        }
    }
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

fn add(total: &mut usize, amount: usize, maximum: usize) -> Result<(), Error> {
    *total = total
        .checked_add(amount)
        .ok_or_else(|| invalid("Arrow budget overflow"))?;
    if *total > maximum {
        return Err(invalid("Arrow resource limit exceeded"));
    }
    Ok(())
}

fn check_limits(limits: Limits) -> Result<(), Error> {
    let cap = Limits::default();
    for (value, maximum) in [
        (limits.max_rows, cap.max_rows),
        (limits.max_values, cap.max_values),
        (limits.max_bytes, cap.max_bytes),
        (limits.max_fields, cap.max_fields),
        (limits.max_depth, cap.max_depth),
        (limits.max_schema_bytes, cap.max_schema_bytes),
    ] {
        if value == 0 || value > maximum {
            return Err(invalid("invalid Arrow resource limits"));
        }
    }
    Ok(())
}

fn metadata(
    map: &std::collections::HashMap<String, String>,
    bytes: &mut usize,
    limits: Limits,
) -> Result<(), Error> {
    for (key, value) in map {
        add(bytes, key.len(), limits.max_schema_bytes)?;
        add(bytes, value.len(), limits.max_schema_bytes)?;
    }
    Ok(())
}

fn check_fields(
    fields: &Fields,
    depth: usize,
    count: &mut usize,
    bytes: &mut usize,
    limits: Limits,
) -> Result<(), Error> {
    if fields.is_empty() || depth > limits.max_depth {
        return Err(invalid("empty or too deep Arrow structure"));
    }
    // Reserve the complete sibling population before allocating its name set.
    add(count, fields.len(), limits.max_fields)?;
    let mut names = std::collections::BTreeSet::new();
    for field in fields {
        add(bytes, field.name().len(), limits.max_schema_bytes)?;
        metadata(field.metadata(), bytes, limits)?;
        if !names.insert(field.name()) {
            return Err(invalid("duplicate Arrow field name"));
        }
        match field.data_type() {
            DataType::Boolean
            | DataType::Int32
            | DataType::Int64
            | DataType::Float64
            | DataType::Decimal128(20, 0)
            | DataType::Utf8 => {}
            DataType::Struct(children) => check_fields(children, depth + 1, count, bytes, limits)?,
            DataType::List(child) => check_fields(
                &Fields::from(vec![child.clone()]),
                depth + 1,
                count,
                bytes,
                limits,
            )?,
            _ => return Err(invalid("unsupported native Arrow datatype")),
        }
    }
    Ok(())
}

fn check_schema(schema: &Schema, rows: usize, limits: Limits) -> Result<(), Error> {
    check_limits(limits)?;
    if rows > limits.max_rows {
        return Err(invalid("Arrow row limit exceeded"));
    }
    let mut bytes = 0;
    metadata(schema.metadata(), &mut bytes, limits)?;
    check_fields(schema.fields(), 1, &mut 0, &mut bytes, limits)
}

struct Budget {
    values: usize,
    bytes: usize,
    limits: Limits,
}
impl Budget {
    fn new(limits: Limits) -> Self {
        Self {
            values: 0,
            bytes: 0,
            limits,
        }
    }
    fn touch(&mut self) -> Result<(), Error> {
        add(&mut self.values, 1, self.limits.max_values)?;
        // A logical slot budget, not an allocator/RSS estimate.
        add(&mut self.bytes, 16, self.limits.max_bytes)
    }
    fn text(&mut self, text: &str) -> Result<(), Error> {
        add(&mut self.bytes, text.len(), self.limits.max_bytes)
    }
    fn hidden(&mut self, field: &Field) -> Result<(), Error> {
        self.touch()?;
        if let DataType::Struct(children) = field.data_type() {
            for child in children {
                self.hidden(child)?;
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Stats {
    slots: usize,
    bytes: usize,
    children: Vec<Stats>,
}
impl Stats {
    fn new(field: &Field) -> Self {
        Self {
            children: match field.data_type() {
                DataType::Struct(fields) => fields.iter().map(|f| Self::new(f)).collect(),
                DataType::List(child) => vec![Self::new(child)],
                _ => Vec::new(),
            },
            ..Self::default()
        }
    }
}

fn finite(value: f64) -> Result<(), Error> {
    if !value.is_finite() {
        return Err(invalid("nonfinite native Arrow number"));
    }
    Ok(())
}
fn decimal(value: i128) -> Result<(), Error> {
    const LIMIT: i128 = 100_000_000_000_000_000_000;
    if value <= -LIMIT || value >= LIMIT {
        return Err(invalid("native Arrow decimal exceeds precision 20"));
    }
    Ok(())
}

fn inspect(
    field: &Field,
    value: &Value<'_>,
    hidden: bool,
    stats: &mut Stats,
    budget: &mut Budget,
) -> Result<(), Error> {
    budget.touch()?;
    stats.slots += 1;
    if matches!(value, Value::Null) {
        if !hidden && !field.is_nullable() {
            return Err(invalid("null in required native Arrow field"));
        }
        if let DataType::Struct(fields) = field.data_type() {
            for (field, stats) in fields.iter().zip(&mut stats.children) {
                inspect(field, &Value::Null, true, stats, budget)?;
            }
        }
        return Ok(());
    }
    match (field.data_type(), value) {
        (DataType::Boolean, Value::Bool(_))
        | (DataType::Int32, Value::I32(_))
        | (DataType::Int64, Value::I64(_)) => {}
        (DataType::Float64, Value::F64(number)) => finite(*number)?,
        (DataType::Decimal128(20, 0), Value::Decimal(number)) => decimal(*number)?,
        (DataType::Utf8, Value::Text(text)) => {
            budget.text(text)?;
            stats.bytes += text.len();
        }
        (DataType::List(child), Value::List(values)) => {
            let stats = stats
                .children
                .first_mut()
                .ok_or_else(|| invalid("missing list statistics"))?;
            for value in values {
                inspect(child, value, false, stats, budget)?;
            }
        }
        (DataType::Struct(fields), Value::Struct(values)) => {
            if fields.len() != values.len() {
                return Err(invalid("native Arrow struct width mismatch"));
            }
            for ((field, value), stats) in fields.iter().zip(values).zip(&mut stats.children) {
                inspect(field, value, false, stats, budget)?;
            }
        }
        _ => return Err(invalid("native Arrow value/type mismatch")),
    }
    Ok(())
}

type DynamicList = ListBuilder<Box<dyn ArrayBuilder>>;
fn builder(field: &Field, stats: &Stats) -> Result<Box<dyn ArrayBuilder>, Error> {
    Ok(match field.data_type() {
        DataType::Boolean => Box::new(BooleanBuilder::with_capacity(stats.slots)),
        DataType::Int32 => Box::new(Int32Builder::with_capacity(stats.slots)),
        DataType::Int64 => Box::new(Int64Builder::with_capacity(stats.slots)),
        DataType::Float64 => Box::new(Float64Builder::with_capacity(stats.slots)),
        DataType::Decimal128(20, 0) => Box::new(
            Decimal128Builder::with_capacity(stats.slots)
                .with_data_type(DataType::Decimal128(20, 0)),
        ),
        DataType::Utf8 => Box::new(StringBuilder::with_capacity(stats.slots, stats.bytes)),
        DataType::List(child) => Box::new(
            ListBuilder::with_capacity(
                builder(
                    child,
                    stats
                        .children
                        .first()
                        .ok_or_else(|| invalid("missing list statistics"))?,
                )?,
                stats.slots,
            )
            .with_field(child.clone()),
        ),
        DataType::Struct(fields) => {
            let children = fields
                .iter()
                .zip(&stats.children)
                .map(|(field, stats)| builder(field, stats))
                .collect::<Result<Vec<_>, _>>()?;
            Box::new(StructBuilder::new(fields.clone(), children))
        }
        _ => return Err(invalid("unsupported native Arrow builder")),
    })
}
fn downcast_builder<T: 'static>(builder: &mut dyn ArrayBuilder) -> Result<&mut T, Error> {
    builder
        .as_any_mut()
        .downcast_mut::<T>()
        .ok_or_else(|| invalid("native Arrow builder mismatch"))
}
fn append(builder: &mut dyn ArrayBuilder, field: &Field, value: &Value<'_>) -> Result<(), Error> {
    macro_rules! primitive {
        ($builder:ty, $variant:ident) => {{
            let builder = downcast_builder::<$builder>(builder)?;
            match value {
                Value::$variant(value) => builder.append_value(*value),
                Value::Null => builder.append_null(),
                _ => return Err(invalid("native Arrow primitive mismatch")),
            }
        }};
    }
    match field.data_type() {
        DataType::Boolean => primitive!(BooleanBuilder, Bool),
        DataType::Int32 => primitive!(Int32Builder, I32),
        DataType::Int64 => primitive!(Int64Builder, I64),
        DataType::Float64 => primitive!(Float64Builder, F64),
        DataType::Decimal128(20, 0) => primitive!(Decimal128Builder, Decimal),
        DataType::Utf8 => {
            let builder = downcast_builder::<StringBuilder>(builder)?;
            match value {
                Value::Text(text) => builder.append_value(text),
                Value::Null => builder.append_null(),
                _ => return Err(invalid("native Arrow text mismatch")),
            }
        }
        DataType::List(child) => {
            let builder = downcast_builder::<DynamicList>(builder)?;
            match value {
                Value::List(values) => {
                    for value in values {
                        append(builder.values().as_mut(), child, value)?;
                    }
                    builder.append(true);
                }
                Value::Null => builder.append(false),
                _ => return Err(invalid("native Arrow list mismatch")),
            }
        }
        DataType::Struct(fields) => {
            let builder = downcast_builder::<StructBuilder>(builder)?;
            match value {
                Value::Struct(values) => {
                    for ((child, field), value) in builder
                        .field_builders_mut()
                        .iter_mut()
                        .zip(fields)
                        .zip(values)
                    {
                        append(child.as_mut(), field, value)?;
                    }
                    builder.append(true);
                }
                Value::Null => {
                    for (child, field) in builder.field_builders_mut().iter_mut().zip(fields) {
                        append(child.as_mut(), field, &Value::Null)?;
                    }
                    builder.append(false);
                }
                _ => return Err(invalid("native Arrow struct mismatch")),
            }
        }
        _ => return Err(invalid("unsupported native Arrow append")),
    }
    Ok(())
}

pub fn encode(
    schema: Arc<Schema>,
    rows: &[Vec<Value<'_>>],
    limits: Limits,
) -> Result<RecordBatch, Error> {
    check_schema(&schema, rows.len(), limits)?;
    let mut stats = schema
        .fields()
        .iter()
        .map(|f| Stats::new(f))
        .collect::<Vec<_>>();
    let mut budget = Budget::new(limits);
    for row in rows {
        if row.len() != schema.fields().len() {
            return Err(invalid("native Arrow row width mismatch"));
        }
        for ((field, value), stats) in schema.fields().iter().zip(row).zip(&mut stats) {
            inspect(field, value, false, stats, &mut budget)?;
        }
    }
    // All value/offset/capacity bounds are checked before allocating buffers.
    let mut builders = schema
        .fields()
        .iter()
        .zip(&stats)
        .map(|(field, stats)| builder(field, stats))
        .collect::<Result<Vec<_>, _>>()?;
    for row in rows {
        for ((builder, field), value) in builders.iter_mut().zip(schema.fields()).zip(row) {
            append(builder.as_mut(), field, value)?;
        }
    }
    RecordBatch::try_new(schema, builders.iter_mut().map(|b| b.finish()).collect())
        .map_err(|e| invalid(&format!("native Arrow batch: {e}")))
}

fn array<T: 'static>(array: &dyn Array) -> Result<&T, Error> {
    array
        .as_any()
        .downcast_ref::<T>()
        .ok_or_else(|| invalid("native Arrow array mismatch"))
}

fn read<'a>(
    field: &Field,
    column: &'a dyn Array,
    index: usize,
    budget: &mut Budget,
    materialize: bool,
) -> Result<Value<'a>, Error> {
    if column.data_type() != field.data_type() || index >= column.len() {
        return Err(invalid("native Arrow array type or length mismatch"));
    }
    budget.touch()?;
    if column.is_null(index) {
        if !field.is_nullable() {
            return Err(invalid("null in required native Arrow field"));
        }
        if let DataType::Struct(fields) = field.data_type() {
            for child in fields {
                budget.hidden(child)?;
            }
        }
        return Ok(Value::Null);
    }
    Ok(match field.data_type() {
        DataType::Boolean => Value::Bool(array::<BooleanArray>(column)?.value(index)),
        DataType::Int32 => Value::I32(array::<Int32Array>(column)?.value(index)),
        DataType::Int64 => Value::I64(array::<Int64Array>(column)?.value(index)),
        DataType::Float64 => {
            let value = array::<Float64Array>(column)?.value(index);
            finite(value)?;
            Value::F64(value)
        }
        DataType::Decimal128(20, 0) => {
            let value = array::<Decimal128Array>(column)?.value(index);
            decimal(value)?;
            Value::Decimal(value)
        }
        DataType::Utf8 => {
            let text = array::<StringArray>(column)?.value(index);
            budget.text(text)?;
            Value::Text(text)
        }
        DataType::List(child) => {
            let list = array::<ListArray>(column)?;
            let offsets = list.value_offsets();
            let start = usize::try_from(offsets[index])
                .map_err(|_| invalid("negative Arrow list offset"))?;
            let end = usize::try_from(offsets[index + 1])
                .map_err(|_| invalid("negative Arrow list offset"))?;
            if start > end || end > list.values().len() {
                return Err(invalid("invalid Arrow list range"));
            }
            let mut values = Vec::new();
            for offset in start..end {
                let value = read(child, list.values().as_ref(), offset, budget, materialize)?;
                if materialize {
                    values.push(value);
                }
            }
            Value::List(values)
        }
        DataType::Struct(fields) => {
            let structure = array::<StructArray>(column)?;
            if fields.len() != structure.num_columns() {
                return Err(invalid("native Arrow struct width mismatch"));
            }
            let mut values = Vec::new();
            for (field, column) in fields.iter().zip(structure.columns()) {
                let value = read(field, column.as_ref(), index, budget, materialize)?;
                if materialize {
                    values.push(value);
                }
            }
            Value::Struct(values)
        }
        _ => return Err(invalid("unsupported native Arrow read")),
    })
}

pub fn decode<'a>(
    batch: &'a RecordBatch,
    expected: &Schema,
    limits: Limits,
) -> Result<Vec<Vec<Value<'a>>>, Error> {
    check_schema(expected, batch.num_rows(), limits)?;
    if batch.schema().as_ref() != expected {
        return Err(invalid("native Arrow schema or metadata mismatch"));
    }
    // Validate the entire batch before allocating any output row or nested vector.
    let mut budget = Budget::new(limits);
    for index in 0..batch.num_rows() {
        for (field, column) in expected.fields().iter().zip(batch.columns()) {
            read(field, column.as_ref(), index, &mut budget, false)?;
        }
    }
    let mut budget = Budget::new(limits);
    let mut rows = Vec::with_capacity(batch.num_rows());
    for index in 0..batch.num_rows() {
        let mut row = Vec::with_capacity(expected.fields().len());
        for (field, column) in expected.fields().iter().zip(batch.columns()) {
            row.push(read(field, column.as_ref(), index, &mut budget, true)?);
        }
        rows.push(row);
    }
    Ok(rows)
}
