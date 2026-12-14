use crate::{
    Error,
    json_number::ExactDecimal,
    raw_document::{Kind, RawNode},
};
use serde_json::{Number, Value, value::RawValue};
use std::net::IpAddr;
pub(super) fn decimal(number: &Number) -> Result<ExactDecimal, Error> {
    let token = number.to_string();
    let raw: &RawValue = serde_json::from_str(&token)?;
    ExactDecimal::from_raw_number(raw)
        .ok_or_else(|| Error::Invalid("invalid numeric literal".into()))
}
#[derive(PartialEq)]
pub(super) enum Literal {
    String(String),
    Bool(bool),
    Number(ExactDecimal),
    Array(Vec<Literal>),
    Object(std::collections::BTreeMap<String, Literal>),
}
impl Literal {
    pub(super) fn from_value(value: &Value) -> Result<Self, Error> {
        match value {
            Value::String(s) => Ok(Self::String(s.clone())),
            Value::Bool(b) => Ok(Self::Bool(*b)),
            Value::Number(n) => Ok(Self::Number(decimal(n)?)),
            Value::Array(items) => Ok(Self::Array(
                items
                    .iter()
                    .map(Self::from_value)
                    .collect::<Result<_, _>>()?,
            )),
            Value::Object(fields) => Ok(Self::Object(
                fields
                    .iter()
                    .map(|(key, value)| Ok((key.clone(), Self::from_value(value)?)))
                    .collect::<Result<_, Error>>()?,
            )),
            _ => Err(Error::Invalid("non-null literal required".into())),
        }
    }
    pub(super) fn in_strings(&self, strings: &[String]) -> bool {
        matches!(self,Self::String(s) if strings.contains(s))
    }
    pub(super) fn matches(&self, node: RawNode<'_>) -> bool {
        match self {
            Self::String(s) => node.string() == Some(s),
            Self::Bool(b) => node.boolean() == Some(*b),
            Self::Number(n) => node.number() == Some(n),
            Self::Array(values) => {
                node.items()
                    .is_some_and(|items| items.count() == values.len())
                    && node
                        .items()
                        .is_some_and(|items| values.iter().zip(items).all(|(v, n)| v.matches(n)))
            }
            Self::Object(values) => {
                node.members()
                    .is_some_and(|members| members.count() == values.len())
                    && values
                        .iter()
                        .all(|(key, value)| node.get(key).is_some_and(|n| value.matches(n)))
            }
        }
    }
}
pub(crate) enum Domain {
    String,
    Signed(i64, i64),
    Unsigned,
    Number,
    Bool,
    Ip,
    Date,
    Object,
    Json,
    GeoPoint(Box<super::geo::Geo>),
}
impl Domain {
    pub(super) fn nonempty_integer_domain(
        &self,
        minimum: Option<&Number>,
        maximum: Option<&Number>,
    ) -> Result<bool, Error> {
        let (low, high) = match self {
            Self::Signed(low, high) => (Number::from(*low), Number::from(*high)),
            Self::Unsigned => (Number::from(0), Number::from(u64::MAX)),
            _ => return Ok(true),
        };
        let mut low = decimal(&low)?;
        let mut high = decimal(&high)?;
        let endpoint = |n: &Number, lower: bool| -> Result<ExactDecimal, Error> {
            if n.is_i64() || n.is_u64() {
                return decimal(n);
            }
            let finite = n
                .as_f64()
                .ok_or_else(|| Error::Invalid("nonfinite bound".into()))?;
            // A floating value with a fractional part is below 2^53. Rounding
            // it to an integer is exact; integer JSON tokens never use this path.
            let rounded = if lower { finite.ceil() } else { finite.floor() };
            decimal(
                &Number::from_f64(rounded)
                    .ok_or_else(|| Error::Invalid("nonfinite bound".into()))?,
            )
        };
        if let Some(minimum) = minimum {
            low = low.max(endpoint(minimum, true)?);
        }
        if let Some(maximum) = maximum {
            high = high.min(endpoint(maximum, false)?);
        }
        Ok(low <= high)
    }
    pub(crate) fn from_kind(kind: &str) -> Option<Self> {
        Some(match kind {
            "keyword" | "constant_keyword" | "wildcard" | "text" | "match_only_text"
            | "version" => Self::String,
            "long" => Self::Signed(i64::MIN, i64::MAX),
            "integer" => Self::Signed(i32::MIN.into(), i32::MAX.into()),
            "short" => Self::Signed(i16::MIN.into(), i16::MAX.into()),
            "byte" => Self::Signed(i8::MIN.into(), i8::MAX.into()),
            "unsigned_long" => Self::Unsigned,
            "double" | "float" | "half_float" | "scaled_float" => Self::Number,
            "boolean" => Self::Bool,
            "ip" => Self::Ip,
            "date" => Self::Date,
            "object" | "nested" | "flattened" => Self::Object,
            "json" => Self::Json,
            _ => return None,
        })
    }
    pub(super) fn is_object(&self) -> bool {
        matches!(self, Self::Object)
    }
    pub(super) fn is_numeric(&self) -> bool {
        matches!(
            self,
            Self::Signed(..) | Self::Unsigned | Self::Number | Self::Date
        )
    }
    pub(super) fn is_string(&self) -> bool {
        matches!(self, Self::String)
    }
    /// Source literals preserve the historical declaration contract: integer
    /// tokens, and known-offset timestamps with at most nanosecond precision.
    /// Event numbers instead use mathematical integer equality over raw tokens.
    pub(super) fn source_valid(&self, value: &Value) -> bool {
        match self {
            Self::Signed(min, max) => value.as_i64().is_some_and(|v| v >= *min && v <= *max),
            Self::Unsigned => value.as_u64().is_some(),
            Self::GeoPoint(geo) => geo.source_valid(value),
            Self::Date => {
                value.as_i64().is_some() || value.as_str().is_some_and(super::dates::literal_valid)
            }
            _ => Literal::from_value(value).is_ok_and(|v| self.literal_valid(&v)),
        }
    }
    pub(super) fn literal_valid(&self, value: &Literal) -> bool {
        match (self, value) {
            (Self::String, Literal::String(_))
            | (Self::Bool, Literal::Bool(_))
            | (Self::Number, Literal::Number(_)) => true,
            (Self::Signed(min, max), Literal::Number(n)) => {
                n.as_i64().is_some_and(|v| v >= *min && v <= *max)
            }
            (Self::Unsigned, Literal::Number(n)) => n.as_u64().is_some(),
            (Self::Ip, Literal::String(s)) => s.parse::<IpAddr>().is_ok(),
            (Self::GeoPoint(_), Literal::String(s)) => super::geo::geohash(s),
            (Self::Date, Literal::String(s)) => super::dates::text_valid(s),
            (Self::Date, Literal::Number(n)) => n.as_i64().is_some(),
            _ => false,
        }
    }
    pub(crate) fn valid(&self, node: RawNode<'_>) -> bool {
        match self {
            Self::Json => true,
            Self::String => node.kind() == Kind::String,
            Self::Bool => node.kind() == Kind::Bool,
            Self::Object => node.kind() == Kind::Object,
            Self::GeoPoint(geo) => geo.valid(node),
            Self::Signed(min, max) => node
                .number()
                .and_then(ExactDecimal::as_i64)
                .is_some_and(|v| v >= *min && v <= *max),
            Self::Unsigned => node.number().and_then(ExactDecimal::as_u64).is_some(),
            Self::Number => node.number().is_some(),
            Self::Ip => node.string().is_some_and(|s| s.parse::<IpAddr>().is_ok()),
            Self::Date => {
                node.number().and_then(ExactDecimal::as_i64).is_some()
                    || node.string().is_some_and(super::dates::text_valid)
            }
        }
    }
}
