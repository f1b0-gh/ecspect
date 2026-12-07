//! Declarative selector syntax and output types; no string is interpreted here.
use super::*;
fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
}

impl ValueSelector {
    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Header { name, part } => {
                token(name)
                    && (*part != HeaderPart::MessageIds
                        || ["message-id", "in-reply-to", "references"]
                            .iter()
                            .any(|expected| name.eq_ignore_ascii_case(expected)))
            }
            Self::HeaderParameter { name, parameter } => token(name) && token(parameter),
            Self::Mailbox { .. } | Self::SpfIdentity { .. } => true,
            Self::Reference {
                schema,
                binding,
                target,
            } => schema_id(schema) && identifier(&binding.replace('_', "-")) && dotted(target),
        }
    }

    pub(super) fn output_type(&self) -> Option<ValueType> {
        match self {
            Self::Header {
                part: HeaderPart::IpLiteral,
                ..
            } => Some(ValueType::Ip),
            Self::Reference { .. } => None,
            _ => Some(ValueType::String),
        }
    }
}

pub(super) fn schema_id(id: &str) -> bool {
    let parts: Vec<_> = id.split('/').collect();
    parts.len() == 3
        && parts[0] == "events"
        && parts[1..].iter().all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        })
}
pub(super) fn is_reference_path(path: &str) -> bool {
    path.rsplit('.').next().is_some_and(|leaf| {
        matches!(leaf, "ref" | "refs") || leaf.ends_with("_ref") || leaf.ends_with("_refs")
    })
}
