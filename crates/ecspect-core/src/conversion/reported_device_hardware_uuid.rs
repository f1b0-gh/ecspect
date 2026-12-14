//! Reference only an independently established manufacturer UUID on the same host.

use crate::{
    Error,
    conversion::{Refusal, invalid},
    raw_document::{RawDocument, RawNode},
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;

const SOURCE_OBJECT: &str = "device_hw_info";
const SOURCE_MEMBER: &str = "uuid";
const BINDING: &str = "host_hardware_hardware_uuid_ref";
const NATIVE_REFERENCE: &str = "ecspect.target.host_observation.hardware.uuid_ref";
pub(super) const TARGET: &str = "/host/id";
pub(crate) const TARGET_FIELD: &str = "host.id";

pub(super) fn compile(reference: &Value, native: &ValidationPlan) -> Result<(), Error> {
    let field = &reference["objects"][SOURCE_OBJECT]["attributes"][SOURCE_MEMBER];
    if field["type"] != "uuid_t"
        || !matches!(field.get("is_array"), None | Some(Value::Bool(false)))
        || field["requirement"] != "optional"
    {
        return Err(invalid(
            "Hardware UUID requires the pinned optional manufacturer UUID",
        ));
    }
    native.check_inline_text_alternative(BINDING, NATIVE_REFERENCE, TARGET_FIELD)
}

pub(super) fn admits(
    report: RawNode<'_>,
    device: RawNode<'_>,
    original: &RawDocument<'_>,
    prepared: &RawDocument<'_>,
) -> Result<bool, Refusal> {
    let Some(uuid) = report.get(SOURCE_MEMBER) else {
        return Ok(false);
    };
    let text = uuid
        .string()
        .filter(|value| !value.trim().is_empty())
        .ok_or(Refusal::SourceValue)?;
    let matches = |document: &RawDocument<'_>| {
        resolve_pointer(document.root(), TARGET).and_then(RawNode::string) == Some(text)
    };
    // A prior execution can have populated host.id from Device.uid. The
    // resulting equality would survive replay without proving its provenance.
    let could_be_copied = device.get("uid").and_then(RawNode::string) == Some(text);
    Ok(!could_be_copied && matches(original) && matches(prepared))
}

pub(super) fn verify(
    native: &ValidationPlan,
    candidate: &RawDocument<'_>,
    owner: &str,
) -> Result<(), Refusal> {
    let pointer = format!("{owner}/uuid_ref");
    native
        .verify_constructed_inline_links(BINDING, &[(&pointer, TARGET)], candidate)
        .map_err(|_| Refusal::TargetInvalid)
}
