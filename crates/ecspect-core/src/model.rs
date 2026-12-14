//! Strict typed source declarations. Successful decoding does not admit events.
//! No JSON Schema or YAML input participates in this model.
use crate::{Error, catalogue::Kind};
use serde::Deserialize;
use serde_json::Value;
// JSON's externally tagged unit representation is not part of Nickel's grammar.
// All unit-enum decoders first require a string, then match the declared spelling.
macro_rules! string_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl TryFrom<String> for $name {
            type Error = String;
            fn try_from(value: String) -> Result<Self, Self::Error> {
                match value.as_str() {
                    $($text => Ok(Self::$variant),)+
                    _ => Err(format!("unknown {} value: {value}", stringify!($name))),
                }
            }
        }
    };
}
pub(super) use string_enum;

pub mod definitions;
pub mod fields;
pub mod observables;
pub mod relations;
use definitions::{EventSchema, ObjectDef, ProfileDef, RecordSchema, StateDef};

fn present<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}
#[derive(Debug)]
pub enum Definition {
    Event(Box<EventSchema>),
    NativeObject(ObjectDef),
    ExtensionObject(ObjectDef),
    Profile(Box<ProfileDef>),
    State(Box<StateDef>),
    Record(Box<RecordSchema>),
    Observables(Box<observables::ObservableCatalogue>),
}
impl Definition {
    pub fn schema(&self) -> Option<&fields::FieldSchema> {
        match self {
            Self::Event(v) => v.schema.as_ref(),
            Self::Profile(v) => v.schema.as_ref(),
            Self::State(v) => v.schema.as_ref(),
            Self::Record(v) => Some(&v.schema),
            Self::NativeObject(_) | Self::ExtensionObject(_) | Self::Observables(_) => None,
        }
    }
}
pub fn supported(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Event
            | Kind::NativeObject
            | Kind::ExtensionObject
            | Kind::Profile
            | Kind::State
            | Kind::Record
            | Kind::Observables
    )
}
pub fn decode(kind: Kind, value: Value) -> Result<Definition, Error> {
    Ok(match kind {
        Kind::Event => Definition::Event(Box::new(serde_json::from_value(value)?)),
        Kind::NativeObject => Definition::NativeObject(serde_json::from_value(value)?),
        Kind::ExtensionObject => Definition::ExtensionObject(serde_json::from_value(value)?),
        Kind::Profile => Definition::Profile(Box::new(serde_json::from_value(value)?)),
        Kind::State => Definition::State(Box::new(serde_json::from_value(value)?)),
        Kind::Record => Definition::Record(Box::new(serde_json::from_value(value)?)),
        Kind::Observables => Definition::Observables(Box::new(serde_json::from_value(value)?)),
        _ => {
            return Err(Error::Invalid(format!(
                "typed model not yet supported for {kind:?}"
            )));
        }
    })
}
