//! Exact reported timezone offsets; no geographical zone or clock inference.

use crate::raw_document::RawNode;
use std::fmt;

/// Refusal of a supplied source offset, before modifying a target document.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    SourceType,
    Range,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SourceType => "timezone offset requires an exact integer number of minutes",
            Self::Range => "timezone offset is outside -1080 through 1080 minutes",
        })
    }
}

impl std::error::Error for Error {}

/// Preserve absence and convert a known source offset to an ECS differential.
///
/// # Errors
/// Non-numeric or non-integral values refuse with `SourceType`; integers outside
/// the pinned OCSF minute domain refuse with `Range`. No zone is inferred.
pub fn offset_minutes(value: Option<RawNode<'_>>) -> Result<Option<String>, Error> {
    let Some(value) = value else {
        return Ok(None);
    };
    let number = value
        .number()
        .filter(|number| number.is_integer())
        .ok_or(Error::SourceType)?;
    let minutes = number
        .as_i64()
        .filter(|minutes| (-1080..=1080).contains(minutes))
        .ok_or(Error::Range)?;
    let sign = if minutes < 0 { '-' } else { '+' };
    let magnitude = minutes.unsigned_abs();
    Ok(Some(format!(
        "{sign}{:02}:{:02}",
        magnitude / 60,
        magnitude % 60
    )))
}

/// Check the entire finite output domain, including conditional constraints.
pub(super) fn check_target(
    path: &str,
    plan: &crate::validation::ValidationPlan,
) -> Result<(), crate::Error> {
    if !plan.replacement_is_current_base_field(path) {
        return Err(super::invalid(
            "timezone target must be a current unconditionally covered ECS field",
        ));
    }
    for minute in -1080_i32..=1080 {
        let bytes = minute.to_string();
        let raw = crate::raw_document::RawDocument::parse(bytes.as_bytes())?;
        let text = offset_minutes(Some(raw.root()))
            .map_err(|_| super::invalid("invalid timezone domain"))?
            .ok_or_else(|| super::invalid("missing timezone domain value"))?;
        let bytes = serde_json::to_vec(&text)?;
        let doc = crate::raw_document::RawDocument::parse(&bytes)?;
        if !plan.admits_projection_scalar(path, doc.root()) {
            return Err(super::invalid(
                "timezone target excludes part of the source offset domain",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "timezone_tests.rs"]
mod tests;
