//! Typed comparison of original observable evidence, without a Value/f64 bridge.
//!
//! These checks do not replace dataset/recipe admission. Float/double comparisons
//! use exact native decimals, not an engine's IEEE quantization. Physical adapters
//! must retain these semantics or explicitly refuse an unsupported representation.
pub use crate::conversion::temporal_values::Error as TemporalComparisonError;
use crate::{
    conversion::temporal_values,
    json_number::ExactDecimal,
    observables::extract::ExtractedAtom,
    validation::{domain::Domain, geo::Geo},
};
use serde::Serialize;
use std::{
    cmp::Ordering,
    error::Error,
    fmt,
    net::{AddrParseError, IpAddr, Ipv6Addr},
    string::FromUtf8Error,
};

const MAX_TEXT_BYTES: usize = 32_000;
const MAX_KEY_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValueKind {
    Keyword,
    Wildcard,
    Geo,
    Ip,
    Long,
    Integer,
    Short,
    Byte,
    Unsigned,
    Bool,
    Double,
    Float,
    Date,
}
impl ValueKind {
    fn parse(kind: &str) -> Result<Self, ValueError> {
        Ok(match kind {
            "keyword" => Self::Keyword,
            "wildcard" => Self::Wildcard,
            "geo_point" => Self::Geo,
            "ip" => Self::Ip,
            "long" => Self::Long,
            "integer" => Self::Integer,
            "short" => Self::Short,
            "byte" => Self::Byte,
            "unsigned_long" => Self::Unsigned,
            "boolean" => Self::Bool,
            "double" => Self::Double,
            "float" => Self::Float,
            "date" => Self::Date,
            _ => return Err(ValueError::UnsupportedType),
        })
    }
    fn name(self) -> &'static str {
        match self {
            Self::Keyword => "keyword",
            Self::Wildcard => "wildcard",
            Self::Geo => "geo_point",
            Self::Ip => "ip",
            Self::Long => "long",
            Self::Integer => "integer",
            Self::Short => "short",
            Self::Byte => "byte",
            Self::Unsigned => "unsigned_long",
            Self::Bool => "boolean",
            Self::Double => "double",
            Self::Float => "float",
            Self::Date => "date",
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub enum ValueError {
    UnsupportedType,
    InvalidValue(&'static str),
    Limit(&'static str),
    UnsupportedOrder,
    TypeMismatch,
    Native(crate::Error),
    Temporal(TemporalComparisonError),
    Address(AddrParseError),
    Encoding(super::PreparationError),
    Utf8(FromUtf8Error),
}
impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedType => {
                f.write_str("unsupported observable storage type or missing mapping parameters")
            }
            Self::InvalidValue(kind) => write!(f, "invalid observable value for {kind}"),
            Self::Limit(kind) => write!(f, "observable comparison exceeds {kind}"),
            Self::UnsupportedOrder => f.write_str("observable value supports equality only"),
            Self::TypeMismatch => {
                f.write_str("observable comparison requires identical native types")
            }
            Self::Native(e) => write!(f, "native comparison plan: {e}"),
            Self::Temporal(e) => write!(f, "temporal comparison: {e}"),
            Self::Address(e) => write!(f, "IP comparison: {e}"),
            Self::Encoding(e) => write!(f, "comparison encoding: {e}"),
            Self::Utf8(e) => write!(f, "comparison text encoding: {e}"),
        }
    }
}
impl Error for ValueError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Native(e) => Some(e),
            Self::Temporal(e) => Some(e),
            Self::Address(e) => Some(e),
            Self::Encoding(e) => Some(e),
            Self::Utf8(e) => Some(e),
            _ => None,
        }
    }
}

/// Reusable native primitive domain. Resolve the type from the admitted
/// association before constructing this plan; a type name alone is not authority.
pub struct ValuePlan {
    kind: ValueKind,
    domain: Domain,
}
impl ValuePlan {
    /// # Errors
    /// Refuses unsupported types instead of treating them as strings. Scaled
    /// floats need mapping parameters and are intentionally not inferred here.
    pub fn new(kind: &str) -> Result<Self, ValueError> {
        let kind = ValueKind::parse(kind)?;
        let domain = if kind == ValueKind::Geo {
            Domain::GeoPoint(Box::new(Geo::new().map_err(ValueError::Native)?))
        } else {
            Domain::from_kind(kind.name()).ok_or(ValueError::UnsupportedType)?
        };
        Ok(Self { kind, domain })
    }
    pub fn kind(&self) -> &'static str {
        self.kind.name()
    }

    /// Keep original evidence borrowed. Dates use exact epoch milliseconds;
    /// text requires a known offset, years 0001–9999 and no nonzero submillisecond
    /// fraction/leap second. Native event validation may admit a broader domain.
    /// Geo equality preserves representation and numeric spelling, not location.
    ///
    /// # Errors
    /// Refuses coercion, primitive overflow, uncertain/too precise text dates,
    /// unsupported shapes and oversized strings/numeric comparison tokens.
    pub fn check<'a>(&self, atom: &'a ExtractedAtom<'a>) -> Result<CheckedValue<'a>, ValueError> {
        let invalid = || ValueError::InvalidValue(self.kind.name());
        let comparison = match self.kind {
            ValueKind::Keyword | ValueKind::Wildcard => {
                let text = atom.string().ok_or_else(invalid)?;
                if text.len() > MAX_TEXT_BYTES {
                    return Err(ValueError::Limit("32000 text bytes"));
                }
                Comparison::Text(text)
            }
            ValueKind::Ip => {
                let address: IpAddr = atom
                    .string()
                    .ok_or_else(invalid)?
                    .parse()
                    .map_err(ValueError::Address)?;
                Comparison::Ip(match address {
                    IpAddr::V4(v) => v.to_ipv6_mapped(),
                    IpAddr::V6(v) => v,
                })
            }
            ValueKind::Date => {
                let epoch = if let Some(text) = atom.string() {
                    temporal_values::text_epoch_millis(text).map_err(ValueError::Temporal)?
                } else if let ExtractedAtom::Original(node) = atom {
                    node.number()
                        .and_then(ExactDecimal::as_i64)
                        .ok_or_else(invalid)?
                } else {
                    return Err(invalid());
                };
                Comparison::Date(epoch)
            }
            _ => {
                let ExtractedAtom::Original(node) = atom else {
                    return Err(invalid());
                };
                if !self.domain.valid(*node) {
                    return Err(invalid());
                }
                match self.kind {
                    ValueKind::Geo => Comparison::Geo(
                        String::from_utf8(
                            super::encode(atom, MAX_TEXT_BYTES, "geo comparison bytes")
                                .map_err(ValueError::Encoding)?,
                        )
                        .map_err(ValueError::Utf8)?,
                    ),
                    ValueKind::Bool => Comparison::Bool(node.boolean().ok_or_else(invalid)?),
                    _ => {
                        let token = node.number_token().ok_or_else(invalid)?;
                        if token.len() > MAX_TEXT_BYTES {
                            return Err(ValueError::Limit("32000 numeric token bytes"));
                        }
                        Comparison::Number(node.number().ok_or_else(invalid)?)
                    }
                }
            }
        };
        Ok(CheckedValue {
            kind: self.kind,
            original: atom,
            comparison,
        })
    }
}

#[derive(Debug)]
enum Comparison<'a> {
    Text(&'a str),
    Number(&'a ExactDecimal),
    Ip(Ipv6Addr),
    Bool(bool),
    Date(i64),
    Geo(String),
}

/// A value checked for one native primitive, not a stored record or trusted
/// event. There is no unchecked external constructor or deserialization path.
#[derive(Debug)]
pub struct CheckedValue<'a> {
    kind: ValueKind,
    original: &'a ExtractedAtom<'a>,
    comparison: Comparison<'a>,
}
impl<'a> CheckedValue<'a> {
    pub fn original(&self) -> &'a ExtractedAtom<'a> {
        self.original
    }
    pub fn kind(&self) -> &'static str {
        self.kind.name()
    }
    pub fn equals(&self, other: &CheckedValue<'_>) -> bool {
        self.kind == other.kind
            && match (&self.comparison, &other.comparison) {
                (Comparison::Text(a), Comparison::Text(b)) => a == b,
                (Comparison::Number(a), Comparison::Number(b)) => a == b,
                (Comparison::Ip(a), Comparison::Ip(b)) => a == b,
                (Comparison::Bool(a), Comparison::Bool(b)) => a == b,
                (Comparison::Date(a), Comparison::Date(b)) => a == b,
                (Comparison::Geo(a), Comparison::Geo(b)) => a == b,
                _ => false,
            }
    }
    /// Ordered comparison supports numbers, dates and IP addresses only.
    /// No lexical order is substituted for a geographic/spatial operation.
    ///
    /// # Errors
    /// Refuses different native types or values supporting equality only.
    pub fn compare(&self, other: &CheckedValue<'_>) -> Result<Ordering, ValueError> {
        if self.kind != other.kind {
            return Err(ValueError::TypeMismatch);
        }
        match (&self.comparison, &other.comparison) {
            (Comparison::Number(a), Comparison::Number(b)) => Ok(a.cmp(b)),
            (Comparison::Ip(a), Comparison::Ip(b)) => Ok(a.cmp(b)),
            (Comparison::Date(a), Comparison::Date(b)) => Ok(a.cmp(b)),
            _ => Err(ValueError::UnsupportedOrder),
        }
    }
    /// Versioned ASCII key for binary lexical range comparison within the same
    /// native kind. Native type must remain a separate predicate; these keys do
    /// not authorize comparison across types. No locale or case-folded collation.
    /// Equality-only text, boolean and geo values return None.
    ///
    /// # Errors
    /// Refuses an exact numeric key exceeding the comparison key bound or whose
    /// output allocation fails. No Float64 conversion or decimal expansion.
    pub fn order_key(&self) -> Result<Option<String>, ValueError> {
        Ok(match &self.comparison {
            Comparison::Number(value) => Some(
                value
                    .order_key(MAX_KEY_BYTES)
                    .ok_or(ValueError::Limit("numeric order key bytes/allocation"))?,
            ),
            Comparison::Date(value) => {
                // Bias the two's-complement i64 domain to monotone unsigned order.
                let biased = (*value as u64) ^ (1_u64 << 63);
                Some(format!("t1{biased:016x}"))
            }
            Comparison::Ip(value) => Some(format!("p1{:032x}", value.to_bits())),
            _ => None,
        })
    }
    /// Bounded stable JSON equality key including native type. It is not original
    /// evidence and its lexical ordering is not numeric ordering. Query values
    /// must be bound as parameters, never interpolated into SQL.
    ///
    /// # Errors
    /// Refuses encoding failure or an encoded key exceeding 256 KiB.
    pub fn comparison_key(&self) -> Result<Vec<u8>, ValueError> {
        let key = match &self.comparison {
            Comparison::Text(v) => KeyValue::Text(v),
            Comparison::Number(v) => KeyValue::Number(v.canonical_token()),
            Comparison::Ip(v) => KeyValue::Ip(v.to_string()),
            Comparison::Bool(v) => KeyValue::Bool(*v),
            Comparison::Date(v) => KeyValue::Date(*v),
            Comparison::Geo(v) => KeyValue::Geo(v),
        };
        super::encode(
            &("ecspect-native-comparison-v1", self.kind.name(), key),
            MAX_KEY_BYTES,
            "comparison key bytes",
        )
        .map_err(ValueError::Encoding)
    }
}
#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum KeyValue<'a> {
    Text(&'a str),
    Number(String),
    Ip(String),
    Bool(bool),
    Date(i64),
    Geo(&'a str),
}
