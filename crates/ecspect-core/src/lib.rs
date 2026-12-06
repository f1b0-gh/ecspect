//! Nickel source evaluation and checked catalogue primitives.
//! Reconstruction staging: full catalogue/event parity is not yet qualified.
//!
//! Trusted local Nickel programs only. Source evaluation is not a sandbox and
//! does not validate event data. No YAML or JSON Schema is loaded.
//! Events must use native Rust validation plans, never interpreter contracts.
//! The former event-contract evaluator is deliberately not exported:
//! ```compile_fail
//! use ecspect_core::validate;
//! ```
#![forbid(unsafe_code)]

use nickel_lang::{Context, ErrorFormat};
use serde_json::Value;
use std::{fmt, path::Path};

pub mod admission;
pub mod analytics;
pub mod catalogue;
pub mod compact;
pub mod compatibility;
pub mod compilation;
pub mod consultation;
pub mod conversion;
pub mod crosswalk;
pub mod dataset;
mod discovery;
pub mod documentation;
pub mod ecs;
pub mod elastic;
mod evaluation;
#[cfg(test)]
mod evaluation_tests;
pub mod json_number;
pub mod model;
mod numeric_export;
pub mod observables;
pub mod optional_exports;
pub mod packages;
pub mod publication;
pub mod raw_document;
pub mod site_export;
pub mod snapshot;
mod strict_json;
pub mod validation;

/// Failure to evaluate, export, or validate; never interpreted as acceptance.
#[derive(Debug)]
pub enum Error {
    /// Explicit key adaptation refusal, distinct from schema validation findings.
    FlatKey {
        code: &'static str,
        canonical_path: String,
        source_paths: Vec<String>,
    },
    /// Filesystem failure with its original source.
    Io(std::io::Error),
    /// Definition identity with the original evaluation or decoding error.
    Definition { id: String, source: Box<Error> },
    /// Dataset selection identity with its original resolution error.
    Selection {
        configuration: String,
        selection: String,
        source: Box<Error>,
    },
    /// Input/output JSON failure with its original source.
    Json(serde_json::Error),
    /// Invalid compiled catalogue regular expression, preserving the cause.
    Regex(regex::Error),
    /// Nickel's formatted diagnostic (including contract violations).
    Nickel(String),
    /// A trusted-input or preservation requirement was not met.
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FlatKey {
                code,
                canonical_path,
                source_paths,
            } => write!(f, "flat key {code} at {canonical_path}: {source_paths:?}"),
            Self::Definition { id, source } => write!(f, "definition {id}: {source}"),
            Self::Selection {
                configuration,
                selection,
                source,
            } => write!(
                f,
                "configuration {configuration}, selection {selection}: {source}"
            ),
            Self::Io(e) => write!(f, "I/O: {e}"),
            Self::Json(e) => write!(f, "JSON: {e}"),
            Self::Regex(e) => write!(f, "catalogue regex: {e}"),
            Self::Nickel(e) | Self::Invalid(e) => f.write_str(e),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Definition { source, .. } | Self::Selection { source, .. } => {
                Some(source.as_ref())
            }
            Self::Io(e) => Some(e),
            Self::Json(e) => Some(e),
            Self::Regex(e) => Some(e),
            Self::Nickel(_) | Self::Invalid(_) | Self::FlatKey { .. } => None,
        }
    }
}
impl From<std::io::Error> for Error {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
impl From<serde_json::Error> for Error {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

fn diagnostic(error: nickel_lang::Error) -> Error {
    let mut out = Vec::new();
    match error.format(&mut out, ErrorFormat::Text) {
        Ok(()) => Error::Nickel(String::from_utf8_lossy(&out).into_owned()),
        Err(format_error) => Error::Nickel(format!("{error:?}; diagnostic: {format_error}")),
    }
}

// Import paths are code; refuse characters requiring Nickel escaping instead of
// interpolating user data. Event contents never become executable Nickel text.
fn import(path: &Path, extension: &str) -> Result<String, Error> {
    let path = path.canonicalize()?;
    if path.extension().and_then(|s| s.to_str()) != Some(extension) {
        return Err(Error::Invalid(format!("expected .{extension} input")));
    }
    let text = path
        .to_str()
        .ok_or_else(|| Error::Invalid("non-UTF8 import path".into()))?;
    if text
        .chars()
        .any(|c| c.is_control() || matches!(c, '"' | '\\' | '%'))
    {
        return Err(Error::Invalid(
            "unsupported characters in import path".into(),
        ));
    }
    Ok(format!("import \"{text}\""))
}

/// Evaluate a trusted Nickel definition, or one dot-separated identifier member.
/// A fresh context drops per-evaluation caches. Nickel also interns identifiers
/// globally for the process lifetime: bulk compilation must recycle processes.
pub fn evaluate(path: &Path, member: Option<&str>) -> Result<Value, Error> {
    let mut expression = format!("({})", import(path, "ncl")?);
    if let Some(member) = member {
        if member.is_empty()
            || member.split('.').any(|part| {
                part.is_empty()
                    || !part.chars().enumerate().all(|(i, c)| {
                        c == '_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit())
                    })
            })
        {
            return Err(Error::Invalid(
                "member must contain only dot-separated identifiers".into(),
            ));
        }
        expression.push('.');
        expression.push_str(member);
    }
    evaluate_expression(&expression)
}

fn evaluate_expression(source: &str) -> Result<Value, Error> {
    evaluate_in(&mut Context::new(), source)
}

fn evaluate_in(context: &mut Context, source: &str) -> Result<Value, Error> {
    let result = context.eval_deep_for_export(source).map_err(diagnostic)?;
    let json = context.expr_to_json(&result).map_err(diagnostic)?;
    let value = serde_json::from_str(&json)?;
    numeric_export::check(&result, &value)?;
    Ok(value)
}

#[cfg(test)]
mod ticket_registered_tests;

mod reported_device_identity;
mod reported_device_owner;

mod network_proxy_reported_autonomous_system;
mod network_proxy_reported_os;
