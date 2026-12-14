//! Compose the Config State Device projections before returning any candidate.

#[path = "reported_device_hardware_project.rs"]
pub(crate) mod hardware;

use super::{
    Refusal, SourceObjectSelector, anchored_records::RecordPair, invalid,
    reported_device_fresh_host::bind_or_construct_host, reported_device_group_project::GroupPlan,
    reported_device_imei_project, reported_device_type::DeviceTypePlan, reported_device_type_edit,
    source_presence,
};
use crate::{
    Error,
    raw_document::{Limits, RawDocument, RawNode},
    reported_device_owner::match_config_state,
    validation::{ValidationPlan, resolve_pointer},
};
use serde_json::Value;
use std::net::IpAddr;

pub(crate) struct DevicePlan {
    selector: SourceObjectSelector,
    vocabulary: DeviceTypePlan,
    groups: GroupPlan,
    group_source: source_presence::Plan,
    hardware: Option<hardware::Rules>,
}

pub(crate) struct DeviceProjection {
    pub(crate) candidate: String,
    pub(crate) fields: Vec<RecordPair>,
    pub(crate) unconverted: Vec<String>,
}

impl DevicePlan {
    pub(crate) fn compile(
        source: &Value,
        allowed_types: &[Value],
        group_declarations: &Value,
        hardware: Option<&Value>,
        native: &ValidationPlan,
    ) -> Result<Self, Error> {
        let selector = SourceObjectSelector::from_reference(source, "config_state", &["device"])?;
        if !selector.is_singleton()
            || selector.object_type() != "device"
            || source["classes"]["config_state"]["attributes"]["device"]["requirement"]
                != "required"
        {
            return Err(invalid(
                "Config State projection requires its declared singleton Device",
            ));
        }
        Ok(Self {
            selector,
            hardware: hardware
                .map(|rules| hardware::Rules::compile(rules, source, native))
                .transpose()?,
            vocabulary: DeviceTypePlan::compile(source, allowed_types)?,
            groups: GroupPlan::compile(
                serde_json::from_value(group_declarations.clone())?,
                source,
                "config_state",
                native,
            )?,
            group_source: source_presence::Plan::compile_projection(
                source,
                "group",
                &[("group", "uid_numeric", "uid")],
            )?,
        })
    }

    pub(crate) fn project(
        &self,
        event: &RawDocument<'_>,
        original: &RawDocument<'_>,
        native: &ValidationPlan,
    ) -> Result<DeviceProjection, Refusal> {
        let selected = self
            .selector
            .select(event)
            .map_err(|_| Refusal::SourceValue)?;
        let [device] = selected.occurrences.as_slice() else {
            return Err(Refusal::SourceValue);
        };
        self.validate_group_source(device.value)?;
        let bound = bind_or_construct_host(native, device.value, original)?;
        let bound_doc = parse_edit(bound.as_deref())?;
        let bound_branch = bound_doc.as_ref().unwrap_or(original);
        let observation = match_config_state(native, bound_branch, device.value)
            .map_err(|_| Refusal::Association)?;
        let typed = reported_device_type_edit::project(
            &self.vocabulary,
            native,
            device.value,
            bound_branch,
        )?;
        let typed_doc = parse_edit(typed.as_deref())?;
        let typed_branch = typed_doc.as_ref().unwrap_or(bound_branch);
        let imei = reported_device_imei_project::project(native, device.value, typed_branch)?;
        let imei_doc = parse_edit(imei.as_deref())?;
        let imei_branch = imei_doc.as_ref().unwrap_or(typed_branch);
        let hardware = self
            .hardware
            .as_ref()
            .map(|plan| {
                plan.project(
                    device.value,
                    &device.pointer,
                    imei_branch,
                    observation,
                    native,
                    original,
                )
            })
            .transpose()?
            .unwrap_or_default();
        let hardware_doc = parse_edit(hardware.candidate.as_deref())?;
        let (candidate, mut fields) = self.groups.project(
            device.value,
            hardware_doc.as_ref().unwrap_or(imei_branch),
            native,
        )?;
        fields.extend(hardware.fields);

        let output =
            RawDocument::parse(candidate.as_bytes()).map_err(|_| Refusal::Representation)?;
        let output_root = output.root();
        let row = resolve_pointer(output_root, observation).ok_or(Refusal::TargetInvalid)?;
        let identity = row
            .get("identity_ref")
            .and_then(RawNode::string)
            .and_then(|pointer| resolve_pointer(output_root, pointer));
        let mut claimed = vec!["type_id", "type", "imei", "groups", "pool"];
        for (source_member, reference, owner) in [
            ("uid", "uid_ref", Some(row)),
            ("hostname", "hostname_ref", Some(row)),
            ("name", "name_ref", Some(row)),
            ("ip", "ip_ref", Some(row)),
            ("instance_uid", "instance_uid_ref", identity),
            ("interface_uid", "interface_uid_ref", identity),
            ("interface_name", "interface_name_ref", identity),
        ] {
            if let (Some(expected), Some(target)) = (
                device.value.get(source_member).and_then(RawNode::string),
                owner
                    .and_then(|node| node.get(reference))
                    .and_then(RawNode::string),
            ) && resolve_pointer(output_root, target)
                .and_then(RawNode::string)
                .is_some_and(|present| {
                    if source_member == "ip" {
                        expected
                            .parse::<IpAddr>()
                            .is_ok_and(|ip| present.parse::<IpAddr>().ok() == Some(ip))
                    } else {
                        present == expected
                    }
                })
            {
                fields.push(RecordPair {
                    source: format!("{}/{source_member}", device.pointer),
                    target: target.to_owned(),
                });
                claimed.push(source_member);
            }
        }
        for (source, reference, fallback) in [
            ("type_id", "type_ref", "unmapped_type_code"),
            ("type", "type_label_ref", "reported_type_label"),
            ("imei", "imei_ref", "imei"),
        ] {
            if device.value.get(source).is_none() {
                continue;
            }
            let target = match row.get(reference).and_then(|node| node.string()) {
                Some(pointer) => pointer.to_owned(),
                None if row.get(fallback).is_some() => format!("{observation}/{fallback}"),
                None => return Err(Refusal::TargetInvalid),
            };
            fields.push(RecordPair {
                source: format!("{}/{source}", device.pointer),
                target,
            });
        }
        if self.hardware.is_some() {
            claimed.push("hw_info");
        }
        let mut unconverted = hardware.unconverted;
        let mut remaining = Limits::default().max_bytes;
        for (member, _) in device.value.members().ok_or(Refusal::SourceValue)? {
            if claimed.contains(&member) {
                continue;
            }
            remaining = remaining
                .checked_sub(device.pointer.len() + 1 + member.len().saturating_mul(2))
                .ok_or(Refusal::OutputLimit)?;
            unconverted.push(format!(
                "{}/{}",
                device.pointer,
                member.replace('~', "~0").replace('/', "~1")
            ));
        }
        Ok(DeviceProjection {
            candidate,
            fields,
            unconverted,
        })
    }

    fn validate_group_source(&self, device: RawNode<'_>) -> Result<(), Refusal> {
        if let Some(groups) = device.get("groups") {
            for group in groups.items().ok_or(Refusal::SourceValue)? {
                self.group_source
                    .validate(group)
                    .map_err(|_| Refusal::SourceValue)?;
            }
        }
        if let Some(pool) = device.get("pool") {
            self.group_source
                .validate(pool)
                .map_err(|_| Refusal::SourceValue)?;
        }
        Ok(())
    }
}

fn parse_edit(text: Option<&str>) -> Result<Option<RawDocument<'_>>, Refusal> {
    text.map(|raw| RawDocument::parse(raw.as_bytes()).map_err(|_| Refusal::Representation))
        .transpose()
}
