//! Report exact target owners and reference roles for source attestations.
use super::*;
use crate::conversion::{EnumValue, FreshRecordGroup};

const ROOT: &str = "event.ecspect.attestations";
const HASHES: &str = "related.hash";
const OWNER: &str = "record_attestation_owner";
const LEAF: &str = "record_attestation_leaf";
const HASH_VALUE: &str = "record_attestation_hash_value";
const HASH_REF: &str = "record_attestation_hash_reference";

pub(super) fn branches(source: &str, layout: &Value) -> Result<Vec<RecordProjectionBranch>, Error> {
    let mut rows = Vec::new();
    let path = |member: &str| format!("{source}.{member}");
    rows.push(RecordProjectionBranch {
        field: source.into(),
        target: ROOT.into(),
        role: OWNER,
        predicate: json!({"source_encoding":"object_array","target_encoding":"native_object_array",
            "requires_any_of":["fingerprint","signatures"],"scope":"partial_source_projection",
            "transformation":"append_one_attestation_per_source_occurrence"}),
    });
    for member in ["uid", "authority_uid", "chain_uid"] {
        rows.push(RecordProjectionBranch {
            field: path(member),
            target: format!("{ROOT}.{member}"),
            role: LEAF,
            predicate: json!({"transformation":"copy_scalar_text"}),
        });
    }
    let fingerprints: Vec<EnumValue> =
        serde_json::from_value(layout["fingerprint_algorithms"].clone())?;
    let signatures: Vec<EnumValue> =
        serde_json::from_value(layout["signature_algorithms"].clone())?;
    for (member, algorithms, binding) in [
        (
            "fingerprint",
            &fingerprints,
            Some("attestation_fingerprint_value"),
        ),
        ("signatures", &signatures, None),
        (
            "signatures.digest",
            &fingerprints,
            Some("attestation_signature_digest_value"),
        ),
    ] {
        let object = path(member);
        let target = format!("{ROOT}.{member}");
        let encoding = if member == "signatures" {
            "object_array"
        } else {
            "object"
        };
        let mut owner = RecordProjectionBranch {
            field: object.clone(),
            target: target.clone(),
            role: OWNER,
            predicate: json!({"transformation":"retain_under_exact_owner","source_encoding":encoding,
                "target_encoding":encoding,"required_source_members":if binding.is_some() {
                    vec!["algorithm_id","value"]
                } else { vec!["algorithm_id"] }}),
        };
        if member == "signatures" {
            owner.predicate["source_min_items"] = json!(1);
        }
        rows.push(owner);
        for (field, destination, operation, detail) in [
            (
                "algorithm_id",
                "algorithm",
                "map_pinned_algorithm_id",
                json!(algorithms),
            ),
            (
                "algorithm_id",
                "unmapped_algorithm_code",
                "retain_unmapped_algorithm_id",
                json!([0, 99]),
            ),
            (
                "algorithm",
                "algorithm_label",
                "copy_accepted_source_label",
                Value::Null,
            ),
        ] {
            rows.push(RecordProjectionBranch {
                field: format!("{object}.{field}"),
                target: format!("{target}.{destination}"),
                role: LEAF,
                predicate: json!({"transformation":operation,"domain":detail,
                    "source_caption_check":"pinned_except_other"}),
            });
        }
        if let Some(binding) = binding {
            let reference = format!("{target}.value_ref");
            let predicate = json!({"binding":binding,"reference":reference,"carrier":HASHES,
                "value_type":"string","allocation":"new_exact_hash_position_per_source_occurrence",
                "verification":"resolve_exact_native_reference_before_publication",
                "existing_hashes":"retain_all_prior_values_and_positions"});
            for (destination, role) in [(HASHES.to_owned(), HASH_VALUE), (reference, HASH_REF)] {
                rows.push(RecordProjectionBranch {
                    field: format!("{object}.value"),
                    target: destination,
                    role,
                    predicate: predicate.clone(),
                });
            }
        }
    }
    Ok(rows)
}

pub(super) fn metadata(
    group: &FreshRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
) -> Value {
    json!({"operation":"attestation_evidence","group_id":group.id,"meaning":group.meaning,
        "role":branch.role,"predicate":branch.predicate,"source_requirement":attribute["requirement"],
        "atomic":true,"unconverted_members":"reported_by_source_occurrence",
        "hash_preconditions":"original_source_and_context_bytes",
        "verification_claim":"reported_evidence_only","occurrence_reuse":"none"})
}

pub(super) fn authority(
    branch: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    if branch.role != OWNER {
        if matches!(branch.role, HASH_REF | HASH_VALUE) {
            for name in ["reference", "carrier"] {
                let path = branch.predicate[name]
                    .as_str()
                    .ok_or_else(|| invalid("missing attestation reference authority path"))?;
                let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
                context["binding_authorities"][name] = json!({"path":path,"type":kind,
                    "nickel_definitions":definitions,"ecs_reference":ecs.field_provenance(path, inputs)?});
            }
        }
        return record_field_authority(&branch.target, authorities, ecs, inputs);
    }
    let prefix = format!("{}.", branch.field);
    let paths: BTreeSet<_> = branches
        .iter()
        .filter(|row| row.role != OWNER && row.field.starts_with(&prefix))
        .map(|row| row.target.as_str())
        .collect();
    let mut definitions = BTreeSet::new();
    let mut members = Vec::new();
    for path in paths {
        let (kind, files) = record_field_authority(path, authorities, ecs, inputs)?;
        definitions.extend(files.iter().cloned());
        members.push(json!({"path":path,"type":kind,"nickel_definitions":files,
            "ecs_reference":ecs.field_provenance(path, inputs)?}));
    }
    if members.is_empty() {
        return Err(invalid(
            "attestation owner has no projected field authorities",
        ));
    }
    context["member_authorities"] = Value::Array(members);
    Ok(("object".into(), definitions.into_iter().collect()))
}
