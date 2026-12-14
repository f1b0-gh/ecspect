//! Bind OCSF service names to explicit, already validated observation roles.
use crate::{conversion::Refusal, raw_document::RawNode};

const OBSERVATIONS: &str = "/ecspect/target/service_observation/";
const EVENT_CONTEXT: &str = "/event/ecspect/windows_service";
const SERVICE_NAME: &str = "/service/name";

#[derive(Copy, Clone, PartialEq, Eq)]
enum Role {
    Current,
    Previous,
    Intended,
}

impl Role {
    fn anchor(self) -> &'static str {
        match self {
            Self::Current => "current_ref",
            Self::Previous => "previous_ref",
            Self::Intended => "intended_ref",
        }
    }

    fn native_scope(self) -> &'static str {
        match self {
            Self::Current | Self::Previous => "primary",
            Self::Intended => "primary_intended",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Evidence<'a> {
    pub(super) source_owner: &'static str,
    pub(super) anchor: &'static str,
    pub(super) observation: &'a str,
    pub(super) target_name: String,
}

pub(super) fn select<'a>(
    source: RawNode<'_>,
    original: RawNode<'_>,
    staged: RawNode<'a>,
) -> Result<Vec<Evidence<'a>>, Refusal> {
    let name = source_name(source, "win_service")?.ok_or(Refusal::SourceValue)?;
    let original_anchors = anchors(original)?;
    let staged_anchors = anchors(staged)?;
    if !original_anchors.same_value(staged_anchors) {
        return Err(Refusal::TargetConflict);
    }
    let intended = staged_anchors.get(Role::Intended.anchor()).is_some();
    let current = if intended {
        let expected = match integer(source, "status_id") {
            Some(0) => "unknown",
            Some(2) => "failure",
            _ => return Err(Refusal::SourceContextIdentity),
        };
        if staged_anchors.get(Role::Current.anchor()).is_some()
            || integer(source, "activity_id") != Some(2)
            || [original, staged].into_iter().any(|event| {
                at(event, &["event", "outcome"]).and_then(RawNode::string) != Some(expected)
            })
        {
            return Err(Refusal::SourceContextIdentity);
        }
        Role::Intended
    } else {
        Role::Current
    };
    let current = verify(
        original,
        staged,
        staged_anchors,
        current,
        "win_service",
        name,
    )?;
    let Some(previous_name) = source_name(source, "prev_win_service")? else {
        return Ok(vec![current]);
    };
    let previous = verify(
        original,
        staged,
        staged_anchors,
        Role::Previous,
        "prev_win_service",
        previous_name,
    )?;
    if previous.observation == current.observation {
        return Err(Refusal::Association);
    }
    Ok(vec![current, previous])
}

fn source_name<'a>(source: RawNode<'a>, owner: &str) -> Result<Option<&'a str>, Refusal> {
    source
        .get(owner)
        .map(|record| {
            record
                .get("name")
                .and_then(RawNode::string)
                .filter(|value| !value.trim().is_empty())
                .ok_or(Refusal::SourceValue)
        })
        .transpose()
}

fn integer(source: RawNode<'_>, field: &str) -> Option<u64> {
    source.get(field)?.number()?.as_u64()
}

fn anchors(event: RawNode<'_>) -> Result<RawNode<'_>, Refusal> {
    at(event, &["event", "ecspect", "windows_service"]).ok_or(Refusal::ContextRequirement)
}

fn verify<'a>(
    original: RawNode<'_>,
    staged: RawNode<'a>,
    anchors: RawNode<'a>,
    role: Role,
    source_owner: &'static str,
    name: &str,
) -> Result<Evidence<'a>, Refusal> {
    let anchor = role.anchor();
    let observation = anchors
        .get(anchor)
        .and_then(RawNode::string)
        .ok_or(Refusal::SourceContextIdentity)?;
    let suffix = observation
        .strip_prefix(OBSERVATIONS)
        .ok_or(Refusal::Association)?;
    let index = suffix.parse::<usize>().map_err(|_| Refusal::Association)?;
    if index.to_string() != suffix {
        return Err(Refusal::Association);
    }
    let before = row(original, index).ok_or(Refusal::Association)?;
    let after = row(staged, index).ok_or(Refusal::Association)?;
    if !before.same_value(after) {
        return Err(Refusal::TargetConflict);
    }
    if after.get("native_scope").and_then(RawNode::string) != Some(role.native_scope())
        || after.get("native_ref").and_then(RawNode::string) != Some("/service")
        || (role == Role::Intended
            && (after.get("event_ref").and_then(RawNode::string) != Some(EVENT_CONTEXT)
                || after.get("state_mode").and_then(RawNode::string) != Some("intended_update")))
    {
        return Err(Refusal::Association);
    }
    let target_name = match (after.get("name_ref"), after.get("desired_name")) {
        (Some(reference), None) if reference.string() == Some(SERVICE_NAME) => {
            if [original, staged].into_iter().any(|event| {
                at(event, &["service", "name"]).and_then(RawNode::string) != Some(name)
            }) {
                return Err(Refusal::SourceContextIdentity);
            }
            SERVICE_NAME.into()
        }
        (None, Some(desired)) if role == Role::Intended && desired.string() == Some(name) => {
            format!("{observation}/desired_name")
        }
        _ => return Err(Refusal::SourceContextIdentity),
    };
    Ok(Evidence {
        source_owner,
        anchor,
        observation,
        target_name,
    })
}

fn row(event: RawNode<'_>, index: usize) -> Option<RawNode<'_>> {
    at(event, &["ecspect", "target", "service_observation"])?.at(index)
}

fn at<'a>(root: RawNode<'a>, path: &[&str]) -> Option<RawNode<'a>> {
    path.iter().copied().try_fold(root, RawNode::get)
}

#[cfg(test)]
#[path = "windows_service_name_evidence_tests.rs"]
mod tests;
