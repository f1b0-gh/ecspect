//! Bind an admitted physical layout to a trusted table's IDs, without allocating IDs.
use arrow_schema::{DataType, Field, Fields, Schema};
use ecspect_core::Error;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

pub const FIELD_ID_KEY: &str = "PARQUET:field_id";
#[derive(Clone, Copy)]
pub struct BindingLimits {
    pub max_fields: usize,
    pub max_depth: usize,
    pub max_metadata_bytes: usize,
}
impl Default for BindingLimits {
    fn default() -> Self {
        Self {
            max_fields: 262144,
            max_depth: 256,
            max_metadata_bytes: 16 * 1024 * 1024,
        }
    }
}
pub fn bind(native: &Schema, table: &Schema) -> Result<Schema, Error> {
    bind_with_limits(native, table, BindingLimits::default())
}
pub fn bind_with_limits(
    native: &Schema,
    table: &Schema,
    limits: BindingLimits,
) -> Result<Schema, Error> {
    let ceiling = BindingLimits::default();
    if limits.max_fields == 0
        || limits.max_fields > ceiling.max_fields
        || limits.max_depth == 0
        || limits.max_depth > ceiling.max_depth
        || limits.max_metadata_bytes == 0
        || limits.max_metadata_bytes > ceiling.max_metadata_bytes
    {
        return Err(invalid("invalid field ID binding limits"));
    }
    if native.fields().is_empty() {
        return Err(invalid("empty physical schema"));
    }
    let mut budget = Budget {
        limits,
        fields: 0,
        bytes: 0,
        ids: BTreeSet::new(),
    };
    for (key, value) in native.metadata() {
        budget.charge(key.len())?;
        budget.charge(value.len())?;
    }
    let fields = budget.fields(native.fields(), table.fields(), 1)?;
    Ok(Schema::new_with_metadata(fields, native.metadata().clone()))
}

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

struct Budget {
    limits: BindingLimits,
    fields: usize,
    bytes: usize,
    ids: BTreeSet<i32>,
}
impl Budget {
    fn reserve(&mut self, count: usize) -> Result<(), Error> {
        if count > self.limits.max_fields.saturating_sub(self.fields) {
            return Err(invalid("field ID binding field limit exceeded"));
        }
        self.fields += count;
        Ok(())
    }
    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        if bytes > self.limits.max_metadata_bytes.saturating_sub(self.bytes) {
            return Err(invalid("field ID binding name/metadata limit exceeded"));
        }
        self.bytes += bytes;
        Ok(())
    }

    fn fields(&mut self, native: &Fields, table: &Fields, depth: usize) -> Result<Fields, Error> {
        if depth > self.limits.max_depth
            || native.len() != table.len()
            || native.len() > self.limits.max_fields.saturating_sub(self.fields)
        {
            return Err(invalid(
                "physical field population or depth differs or exceeds limits",
            ));
        }
        // Include siblings still pending in ancestor scopes before allocating
        // another name index or output vector. List elements reserve separately.
        self.reserve(native.len())?;
        // Bound name comparisons before building the borrowed-name index.
        for fields in [native, table] {
            let mut bytes = 0_usize;
            for f in fields {
                if f.name().len()
                    > self
                        .limits
                        .max_metadata_bytes
                        .saturating_sub(self.bytes)
                        .saturating_sub(bytes)
                {
                    return Err(invalid("field ID binding names exceed byte limit"));
                }
                bytes += f.name().len();
            }
        }
        let mut by_name = BTreeMap::new();
        for f in table {
            if by_name.insert(f.name().as_str(), f.as_ref()).is_some() {
                return Err(invalid("duplicate physical table field name"));
            }
        }
        let mut result = Vec::with_capacity(native.len());
        for f in native {
            let other = by_name
                .remove(f.name().as_str())
                .ok_or_else(|| invalid("physical field is missing or duplicated"))?;
            result.push(Arc::new(self.field(f, other, depth)?));
        }
        Ok(result.into())
    }

    fn field(&mut self, native: &Field, table: &Field, depth: usize) -> Result<Field, Error> {
        if depth > self.limits.max_depth {
            return Err(invalid("field ID binding depth limit exceeded"));
        }
        self.charge(native.name().len())?;
        if native.name() != table.name() || native.is_nullable() != table.is_nullable() {
            return Err(invalid("physical field name or nullability differs"));
        }
        let token = table
            .metadata()
            .get(FIELD_ID_KEY)
            .ok_or_else(|| invalid("published physical field ID missing"))?;
        if token.is_empty() || token.len() > 10 {
            return Err(invalid("invalid physical field ID length"));
        }
        let id = token
            .parse::<i32>()
            .map_err(|_| invalid("invalid physical field ID"))?;
        if id <= 0 || id.to_string() != *token || !self.ids.insert(id) {
            return Err(invalid(
                "physical field ID is noncanonical, nonpositive or duplicated",
            ));
        }
        if native
            .metadata()
            .get(FIELD_ID_KEY)
            .is_some_and(|previous| previous != token)
        {
            return Err(invalid(
                "physical field ID conflicts with the bound native schema",
            ));
        }
        for (key, value) in native.metadata() {
            if key != FIELD_ID_KEY {
                self.charge(key.len())?;
                self.charge(value.len())?;
            }
        }
        self.charge(FIELD_ID_KEY.len())?;
        self.charge(token.len())?;
        let data_type = match (native.data_type(), table.data_type()) {
            (DataType::Struct(n), DataType::Struct(t)) => {
                DataType::Struct(self.fields(n, t, depth + 1)?)
            }
            (DataType::List(n), DataType::List(t)) => {
                self.reserve(1)?;
                DataType::List(Arc::new(self.field(n, t, depth + 1)?))
            }
            (
                n @ (DataType::Boolean
                | DataType::Int32
                | DataType::Int64
                | DataType::Float64
                | DataType::Utf8
                | DataType::Decimal128(20, 0)),
                t,
            ) if n == t => n.clone(),
            _ => {
                return Err(invalid(
                    "physical type differs or is unsupported by the native layout",
                ));
            }
        };
        let mut metadata: HashMap<_, _> = native
            .metadata()
            .iter()
            .filter(|(key, _)| key.as_str() != FIELD_ID_KEY)
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect();
        metadata.insert(FIELD_ID_KEY.into(), token.clone());
        Ok(Field::new(native.name(), data_type, native.is_nullable()).with_metadata(metadata))
    }
}
