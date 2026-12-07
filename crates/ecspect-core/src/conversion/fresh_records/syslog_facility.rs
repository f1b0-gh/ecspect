//! Admit the original syslog facility independently of per-hop logger metadata.
use super::reporting_metadata::Member;
use crate::{
    Error,
    conversion::{Refusal, invalid},
    raw_document::RawNode,
};
use serde_json::Value;

pub(in crate::conversion) const MEMBERS: [Member; 2] = [
    Member {
        source: "log_facility_id",
        target: "log.syslog.facility.code",
        kind: "long",
    },
    Member {
        source: "log_facility",
        target: "log.syslog.facility.name",
        kind: "keyword",
    },
];
const NAMES: [&str; 24] = [
    "kern", "user", "mail", "daemon", "auth", "syslog", "lpr", "news", "uucp", "cron", "authpriv",
    "ftp", "ntp", "audit", "console", "cron2", "local0", "local1", "local2", "local3", "local4",
    "local5", "local6", "local7",
];
pub(super) fn check(reference: &Value) -> Result<(), Error> {
    let source = &reference["objects"]["metadata"]["attributes"];
    let code = &source["log_facility_id"];
    let name = &source["log_facility"];
    let scalar = |field: &Value| {
        field["requirement"] == "optional"
            && matches!(field.get("is_array"), None | Some(Value::Bool(false)))
    };
    let domain = code["enum"]
        .as_object()
        .ok_or_else(|| invalid("missing original syslog facility domain"))?;
    if !scalar(code)
        || !scalar(name)
        || name["type"] != "string_t"
        || name.get("enum").is_some()
        || code["type"] != "integer_t"
        || domain.len() != 25
        || domain.get("99").is_none_or(|v| v["caption"] != "Other")
        || NAMES.iter().enumerate().any(|(i, n)| {
            domain
                .get(&i.to_string())
                .is_none_or(|v| v["caption"] != *n)
        })
    {
        return Err(invalid(
            "original syslog facility domain differs from the 24 standard codes and Other",
        ));
    }
    Ok(())
}
/// True means the two optional source members can be emitted on the original message.
pub(super) fn standard(metadata: RawNode<'_>, context: RawNode<'_>) -> Result<bool, Refusal> {
    let label = metadata
        .get("log_facility")
        .map(|v| {
            v.string()
                .filter(|s| !s.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()?;
    let Some(value) = metadata.get("log_facility_id") else {
        return Ok(false);
    };
    let code = value
        .number()
        .and_then(|n| n.as_i64())
        .ok_or(Refusal::SourceValue)?;
    if code == 99 {
        return Ok(false);
    }
    let name = usize::try_from(code)
        .ok()
        .and_then(|i| NAMES.get(i))
        .ok_or(Refusal::SourceValue)?;
    if label.is_some_and(|s| s != *name) {
        return Err(Refusal::SourceValue);
    }
    if let Some(syslog) = context.get("log").and_then(|log| log.get("syslog")) {
        if syslog.get("priority").is_some_and(|p| {
            p.number()
                .and_then(|n| n.as_i64())
                .is_none_or(|n| !(0..192).contains(&n) || n / 8 != code)
        }) || syslog
            .get("facility")
            .and_then(|f| f.get("name"))
            .is_some_and(|v| v.string() != Some(*name))
        {
            return Err(Refusal::TargetConflict);
        }
    }
    Ok(true)
}
