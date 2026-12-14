//! Exact numeric cells for the native physical codec; dataset admission is external.
use ecspect_core::{
    Error,
    raw_document::{RawDocument, RawNode},
};

const MAX_TOKEN_BYTES: usize = 1024 * 1024;

fn invalid(message: &str) -> Error {
    Error::Invalid(message.into())
}

#[derive(Clone, Copy, Debug)]
pub enum NumberKind {
    Byte,
    Short,
    Integer,
    Long,
    UnsignedLong,
    Number,
}

#[derive(Clone, Debug)]
pub enum PhysicalNumber {
    Signed(i64),
    UnsignedDecimal(i128),
    Approximate(Option<f64>),
}

#[derive(Clone, Debug)]
pub struct NumericCell {
    pub value: PhysicalNumber,
    pub token: Option<String>,
}

impl NumberKind {
    pub fn from_native(kind: &str) -> Result<Self, Error> {
        match kind {
            "byte" => Ok(Self::Byte),
            "short" => Ok(Self::Short),
            "integer" => Ok(Self::Integer),
            "long" => Ok(Self::Long),
            "unsigned_long" => Ok(Self::UnsignedLong),
            "double" | "float" | "half_float" | "scaled_float" => Ok(Self::Number),
            _ => Err(Error::Invalid("not a native numeric type".into())),
        }
    }
    pub fn encode(self, node: RawNode<'_>) -> Result<NumericCell, Error> {
        let token = node
            .number_token()
            .ok_or_else(|| invalid("numeric value required"))?;
        if token.len() > MAX_TOKEN_BYTES {
            return Err(invalid("numeric token byte limit exceeded"));
        }
        let exact = node
            .number()
            .ok_or_else(|| invalid("exact numeric value required"))?;
        let value = match self {
            Self::UnsignedLong => PhysicalNumber::UnsignedDecimal(i128::from(
                exact
                    .as_u64()
                    .ok_or_else(|| invalid("value outside unsigned_long domain"))?,
            )),
            Self::Number => {
                // This is an analytical approximation only. Overflow has no
                // finite approximation; the original valid JSON token survives.
                PhysicalNumber::Approximate(token.parse::<f64>().ok().filter(|v| v.is_finite()))
            }
            Self::Byte | Self::Short | Self::Integer | Self::Long => {
                let value = exact
                    .as_i64()
                    .ok_or_else(|| invalid("exact signed integer required"))?;
                let fits = match self {
                    Self::Byte => i8::try_from(value).is_ok(),
                    Self::Short => i16::try_from(value).is_ok(),
                    Self::Integer => i32::try_from(value).is_ok(),
                    _ => true,
                };
                if !fits {
                    return Err(invalid("value outside signed native domain"));
                }
                PhysicalNumber::Signed(value)
            }
        };
        let spelling = value.canonical()?;
        let token = (spelling.as_deref() != Some(token)).then(|| token.to_owned());
        Ok(NumericCell { value, token })
    }
    pub fn decode(self, cell: &NumericCell) -> Result<String, Error> {
        if cell
            .token
            .as_ref()
            .is_some_and(|token| token.len() > MAX_TOKEN_BYTES)
        {
            return Err(invalid("numeric token byte limit exceeded"));
        }
        let canonical = cell.value.canonical()?;
        let token = cell
            .token
            .as_deref()
            .or(canonical.as_deref())
            .ok_or_else(|| invalid("missing exact token for absent approximation"))?;
        let document = RawDocument::parse(token.as_bytes())?;
        let checked = self.encode(document.root())?;
        if !checked.value.same(&cell.value) || checked.token != cell.token {
            return Err(invalid(
                "numeric columns and exact token disagree or are noncanonical",
            ));
        }
        Ok(token.to_owned())
    }
}

impl PhysicalNumber {
    fn canonical(&self) -> Result<Option<String>, Error> {
        match self {
            Self::Signed(value) => Ok(Some(value.to_string())),
            Self::UnsignedDecimal(value) => Ok(Some(value.to_string())),
            Self::Approximate(None) => Ok(None),
            // A reader must never infer an original decimal token from binary
            // display formatting. Floating cells always retain their exact token.
            Self::Approximate(Some(value)) if value.is_finite() => Ok(None),
            Self::Approximate(Some(_)) => Err(invalid("nonfinite physical numeric value")),
        }
    }
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Signed(a), Self::Signed(b)) => a == b,
            (Self::UnsignedDecimal(a), Self::UnsignedDecimal(b)) => a == b,
            (Self::Approximate(None), Self::Approximate(None)) => true,
            (Self::Approximate(Some(a)), Self::Approximate(Some(b))) => a.to_bits() == b.to_bits(),
            _ => false,
        }
    }
}
