//! Strict current release declarations; editorial labels are not certification.
use super::{date, invalid};
use crate::{Error, conversion::OcsfRelease, ecs::EcsReference};
use serde::Deserialize;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    format_version: u32,
    version: String,
    stage: String,
    #[serde(default)]
    predecessor: Option<String>,
    ecs: Pin,
    ocsf: Pin,
    alignment: String,
    notes: Notes,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    version: String,
    sha256: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Notes {
    summary: String,
    scope: Vec<String>,
    changes: Vec<String>,
    compatibility: Compatibility,
    migration: Vec<String>,
    exceptions: Vec<Exception>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Compatibility {
    status: String,
    detail: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Exception {
    scope: String,
    disposition: String,
    reason: String,
    impact: String,
}
pub(crate) fn version(value: &str) -> bool {
    let Some(v) = value.strip_prefix('V') else {
        return false;
    };
    let (day, revision) = v.split_once('.').map_or((v, None), |(d, r)| (d, Some(r)));
    day.len() == 8
        && day.bytes().all(|b| b.is_ascii_digit())
        && date(&format!("{}-{}-{}", &day[..4], &day[4..6], &day[6..])).is_ok()
        && revision.is_none_or(|r| {
            !r.is_empty() && !r.starts_with('0') && r.bytes().all(|b| b.is_ascii_digit())
        })
}
impl Release {
    pub fn version(&self) -> &str {
        &self.version
    }
    pub fn ecs_version(&self) -> &str {
        &self.ecs.version
    }
    pub fn ocsf_version(&self) -> &str {
        &self.ocsf.version
    }
    /// Editorial declaration only.
    pub fn stage(&self) -> &str {
        &self.stage
    }
    /// Editorial declaration only; no semantic equivalence follows from this label.
    pub fn alignment(&self) -> &str {
        &self.alignment
    }
    pub(crate) fn check(&self) -> Result<(), Error> {
        if self.format_version != 2
            || !version(&self.version)
            || self.version.len() > 128
            || !matches!(self.stage.as_str(), "candidate" | "published")
            || !matches!(self.alignment.as_str(), "in_progress" | "aligned")
            || self
                .predecessor
                .as_ref()
                .is_some_and(|p| p == &self.version || !version(p) || p.len() > 128)
        {
            return Err(invalid(
                "invalid release version/stage/alignment/predecessor",
            ));
        }
        let ecs = EcsReference::load()?;
        let pin_error = || invalid("release ECS/OCSF pins differ from SDK references");
        let release = OcsfRelease::parse(&self.ocsf.version).map_err(|_| pin_error())?;
        let provenance = match release {
            OcsfRelease::V1_9_0 => include_str!("../../reference/ocsf/provenance.ncl"),
            OcsfRelease::V1_10_0 => include_str!("../../reference/ocsf/1.10.0.provenance.ncl"),
        };
        let ocsf = crate::evaluate_expression(provenance)?;
        if self.ecs.version != ecs.version()
            || self.ecs.sha256 != ecs.source_sha256()
            || ocsf["version"] != self.ocsf.version
            || ocsf["source_decoded_sha256"] != self.ocsf.sha256
        {
            return Err(pin_error());
        }
        let n = &self.notes;
        if n.summary.trim().is_empty()
            || n.scope.is_empty()
            || n.changes.is_empty()
            || n.compatibility.detail.trim().is_empty()
            || !matches!(
                n.compatibility.status.as_str(),
                "unassessed" | "compatible" | "breaking"
            )
            || n.scope
                .iter()
                .chain(&n.changes)
                .chain(&n.migration)
                .any(|s| s.trim().is_empty())
            || n.exceptions.iter().any(|e| {
                [&e.scope, &e.reason, &e.impact]
                    .iter()
                    .any(|s| s.trim().is_empty())
                    || !matches!(
                        e.disposition.as_str(),
                        "excluded" | "native_conflict" | "pending"
                    )
            })
        {
            return Err(invalid(
                "release notes require explicit scope, consequences and known dispositions",
            ));
        }
        let pending = n.exceptions.iter().any(|e| e.disposition == "pending");
        if (self.alignment == "in_progress") != pending {
            return Err(invalid("release alignment contradicts pending exceptions"));
        }
        Ok(())
    }
}
