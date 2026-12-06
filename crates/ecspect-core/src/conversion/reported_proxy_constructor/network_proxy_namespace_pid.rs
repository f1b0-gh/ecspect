//! Preserve a reported namespace PID through an independently selected ECS process.
use crate::{Error, conversion::Refusal, raw_document::RawNode};
use serde_json::{Value, json};

#[derive(Clone, Copy)]
pub(in crate::conversion) enum ProcessOwner {
    Process,
    Parent,
}

impl ProcessOwner {
    fn owner_parts(self) -> &'static [&'static str] {
        match self {
            Self::Process => &["process"],
            Self::Parent => &["process", "parent"],
        }
    }

    fn references(self) -> (&'static str, &'static str) {
        match self {
            Self::Process => ("/process", "/process/vpid"),
            Self::Parent => ("/process/parent", "/process/parent/vpid"),
        }
    }
}

pub(super) fn check_source(definition: &Value) -> Result<(), Error> {
    if definition["type"] != "integer_t"
        || definition["requirement"] != "recommended"
        || definition["profiles"] != json!(["container"])
        || !matches!(definition.get("is_array"), None | Some(Value::Bool(false)))
        || definition.get("enum").is_some()
    {
        return Err(Error::Invalid(
            "Expected the pinned scalar Proxy namespace PID".into(),
        ));
    }
    Ok(())
}

pub(super) fn stage(
    relay: RawNode<'_>,
    original: RawNode<'_>,
    owner: Option<ProcessOwner>,
) -> Result<Option<Value>, Refusal> {
    let Some(value) = relay.get("namespace_pid") else {
        return match owner {
            None => Ok(None),
            Some(_) => Err(Refusal::Association),
        };
    };
    let pid = value
        .number()
        .and_then(|value| value.as_i64())
        .filter(|value| (0..=i64::from(i32::MAX)).contains(value))
        .ok_or(Refusal::SourceValue)?;
    let owner = owner.ok_or(Refusal::Association)?;
    let process = owner.owner_parts().iter().try_fold(original, |node, key| {
        node.get(key).ok_or(Refusal::SourceContextIdentity)
    })?;
    let native_pid = process
        .get("vpid")
        .and_then(RawNode::number)
        .and_then(|value| value.as_i64());
    if native_pid != Some(pid) {
        return Err(Refusal::SourceContextIdentity);
    }
    let (process_ref, pid_ref) = owner.references();
    Ok(Some(
        json!({"namespace_process_ref": process_ref, "namespace_pid_ref": pid_ref}),
    ))
}
