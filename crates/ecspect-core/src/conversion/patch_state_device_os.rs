//! Read the pinned Patch State OS operands on the reported Device.
use super::{Error, Refusal, SourceObjectSelector, invalid, source_presence};
use crate::raw_document::RawNode;
use serde_json::{Value, json};

const CLASS: &str = "patch_state";
const OS_OPERANDS: [&str; 3] = ["version", "sp_name", "sp_ver"];

pub(super) struct SourcePlan {
    device: source_presence::Plan,
    os: source_presence::Plan,
}

#[derive(Debug, PartialEq)]
pub(super) enum ServicePackVersion {
    Long(i64),
    Decimal(String),
}

pub(super) struct Observation<'a> {
    pub device: RawNode<'a>,
    pub name: &'a str,
    pub type_id: u64,
    pub version: Option<&'a str>,
    pub service_pack: Option<&'a str>,
    pub service_pack_version: Option<ServicePackVersion>,
}

impl SourcePlan {
    pub(super) fn compile(reference: &Value) -> Result<Self, Error> {
        let class = &reference["classes"][CLASS];
        let device = SourceObjectSelector::from_reference(reference, CLASS, &["device"])?;
        let os = SourceObjectSelector::from_reference(reference, CLASS, &["device", "os"])?;
        let requirement = super::OcsfRelease::from_reference(reference)?.os_version_requirement();
        let operands = &reference["objects"]["os"]["attributes"];
        if device.object_type() != "device"
            || !device.is_singleton()
            || os.object_type() != "os"
            || !os.is_singleton()
            || class["attributes"]["device"]["requirement"] != "required"
            || class["constraints"]
                != json!({
                    "at_least_one": ["device.os.sp_name", "device.os.sp_ver", "device.os.version"]
                })
            || OS_OPERANDS
                .into_iter()
                .zip(["string_t", "string_t", "integer_t"])
                .any(|(field, kind)| {
                    let operand = &operands[field];
                    operand["type"] != kind
                        || operand["requirement"] != requirement
                        || !matches!(operand.get("is_array"), None | Some(Value::Bool(false)))
                        || operand.get("enum").is_some()
                })
        {
            return Err(invalid("Patch State Device OS source contract differs"));
        }
        Ok(Self {
            device: source_presence::Plan::compile_with_record_domains(reference, "device")?,
            os: source_presence::Plan::compile_with_record_domains(reference, "os")?,
        })
    }

    pub(super) fn read<'a>(&self, source: RawNode<'a>) -> Result<Observation<'a>, Refusal> {
        let device = source.get("device").ok_or(Refusal::SourceValue)?;
        let os = device.get("os").ok_or(Refusal::SourceValue)?;
        self.device
            .validate(device)
            .map_err(|_| Refusal::SourceValue)?;
        self.os.validate(os).map_err(|_| Refusal::SourceValue)?;
        let name = os
            .get("name")
            .and_then(RawNode::string)
            .ok_or(Refusal::SourceValue)?;
        let type_id = os
            .get("type_id")
            .and_then(RawNode::number)
            .and_then(|code| code.as_u64())
            .ok_or(Refusal::SourceValue)?;
        let [version, service_pack] = ["version", "sp_name"].map(|field| {
            os.get(field)
                .map(|value| value.string().ok_or(Refusal::SourceValue))
                .transpose()
        });
        let service_pack_version = os
            .get("sp_ver")
            .map(|value| {
                let number = value
                    .number()
                    .filter(|number| number.is_integer())
                    .ok_or(Refusal::SourceValue)?;
                if let Some(value) = number.as_i64() {
                    Ok(ServicePackVersion::Long(value))
                } else {
                    number
                        .integer_text(32_766)
                        .map(ServicePackVersion::Decimal)
                        .ok_or(Refusal::OutputLimit)
                }
            })
            .transpose()?;
        let (version, service_pack) = (version?, service_pack?);
        if version.is_none() && service_pack.is_none() && service_pack_version.is_none() {
            return Err(Refusal::SourceValue);
        }
        Ok(Observation {
            device,
            name,
            type_id,
            version,
            service_pack,
            service_pack_version,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{conversion::OcsfRelease, raw_document::RawDocument};
    use std::path::Path;

    #[test]
    fn patch_state_os_binds_recommendations_and_preserves_the_class_constraint() -> Result<(), Error>
    {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        for (release, expected, other) in [
            (OcsfRelease::V1_9_0, "optional", "recommended"),
            (OcsfRelease::V1_10_0, "recommended", "optional"),
        ] {
            let mut reference = release.load(&root)?;
            let plan = SourcePlan::compile(&reference)?;
            for field in OS_OPERANDS {
                assert_eq!(
                    reference["objects"]["os"]["attributes"][field]["requirement"],
                    expected
                );
                reference["objects"]["os"]["attributes"][field]["requirement"] = json!(other);
                assert!(SourcePlan::compile(&reference).is_err());
                reference["objects"]["os"]["attributes"][field]["requirement"] = json!(expected);
            }
            for field in OS_OPERANDS {
                let mut os = json!({"name":"Example OS","type_id":100});
                os[field] = match field {
                    "sp_ver" => json!(0),
                    _ => json!("observed"),
                };
                let bytes =
                    serde_json::to_vec(&json!({"device":{"name":"device","type_id":0,"os":os}}))?;
                let raw = RawDocument::parse(&bytes)?;
                let facts = plan
                    .read(raw.root())
                    .map_err(|why| invalid(format!("OS rejected: {why:?}")))?;
                assert_eq!(facts.version, (field == "version").then_some("observed"));
                assert_eq!(
                    facts.service_pack,
                    (field == "sp_name").then_some("observed")
                );
                assert_eq!(
                    facts.service_pack_version,
                    (field == "sp_ver").then_some(ServicePackVersion::Long(0))
                );
            }
            let missing = RawDocument::parse(br#"{"device":{"name":"device","type_id":0,"os":{"name":"Example OS","type_id":100}}}"#)?;
            assert!(matches!(
                plan.read(missing.root()),
                Err(Refusal::SourceValue)
            ));
            reference["classes"][CLASS]["constraints"]["at_least_one"] =
                json!(["device.os.version"]);
            assert!(SourcePlan::compile(&reference).is_err());
        }
        Ok(())
    }
}
