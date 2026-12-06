//! Structural links from executable native declarations, separately from legacy pins.
use super::{Error, invalid, resolve_source};
use crate::{
    catalogue::Catalogue,
    conversion::{
        AnchoredRecordGroup, RecordField, RecordTimestamp, ReferenceValueGroup,
        ReferenceValueMember, Rule, TemporalCondition, registry,
    },
    validation::Selection,
};
use serde_json::{Value, json};
use std::{collections::BTreeSet, path::Path};

#[path = "anchored_child_export.rs"]
mod anchored_child_export;

#[path = "anchored_linked_export.rs"]
mod anchored_linked_export;
#[path = "connection_export.rs"]
mod connection_export;
#[path = "fresh_record_export.rs"]
mod fresh_record_export;
pub(crate) use fresh_record_export::iam_privilege_descriptions;
#[cfg(test)]
#[path = "peer_authority_tests.rs"]
mod peer_authority_tests;
#[path = "peer_export.rs"]
mod peer_export;
#[path = "query_parent_export.rs"]
mod query_parent_export;
#[cfg(test)]
#[path = "reuse_export_tests.rs"]
mod reuse_export_tests;
#[path = "scan_parent_export.rs"]
mod scan_parent_export;
#[path = "source_owned_export.rs"]
mod source_owned_export;
#[cfg(test)]
#[path = "source_owned_export_tests.rs"]
mod source_owned_export_tests;

enum OwnedProjection<'a> {
    Text(&'a RecordField),
    Timestamp(&'a RecordTimestamp, usize),
}
fn owned_projection_metadata(projection: OwnedProjection<'_>, owner: &str) -> Value {
    match projection {
        OwnedProjection::Text(field) => json!({"source_encoding":field.source_encoding,
            "target_encoding":"scalar_text","empty_collection":null}),
        OwnedProjection::Timestamp(pair, index) => json!({
            "source_encoding":{"kind":"paired_timestamp_millis",
                "epoch_field":format!("{owner}.{}",pair.source_field),
                "datetime_field":format!("{owner}.{}",pair.source_datetime_field)},
            "target_encoding":if index==0 {"signed_i64"} else {"scalar_text"},
            "empty_collection":null,"output":"copy_only_supplied_representations",
            "epoch_unit":"milliseconds","datetime_output":"original_text_with_offset",
            "agreement":"same_exact_instant_when_both_present","missing_partner":"not_synthesized",
            "calendar_range":"UTC years 0001 through 9999","submillisecond_precision":"refused_unless_zero",
            "unknown_offset":"refused","leap_second":"refused","invalid_calendar":"refused"
        }),
    }
}

pub(super) struct Links {
    pub rows: Vec<Value>,
    pub groups: Vec<Value>,
    pub selected_modules: BTreeSet<String>,
}

pub(super) fn collect(
    catalogue: &Catalogue,
    source: &Value,
    first_id: usize,
    evaluator: &Path,
    inputs: &crate::snapshot::Snapshot,
) -> Result<Links, Error> {
    collect_with_workers(catalogue, source, first_id, evaluator, inputs, false)
}

pub(super) fn collect_parallel(
    catalogue: &Catalogue,
    source: &Value,
    first_id: usize,
    evaluator: &Path,
    inputs: &crate::snapshot::Snapshot,
) -> Result<Links, Error> {
    collect_with_workers(catalogue, source, first_id, evaluator, inputs, true)
}

fn collect_with_workers(
    catalogue: &Catalogue,
    source: &Value,
    first_id: usize,
    evaluator: &Path,
    inputs: &crate::snapshot::Snapshot,
    parallel_native: bool,
) -> Result<Links, Error> {
    let ecs = crate::ecs::EcsReference::load()?;
    let mut result = Links {
        rows: Vec::new(),
        groups: Vec::new(),
        selected_modules: BTreeSet::new(),
    };
    let module = |id: &str| -> Result<String, Error> {
        catalogue
            .entry(id)
            .and_then(|e| e.module.to_str())
            .map(str::to_owned)
            .ok_or_else(|| invalid("missing native correspondence module"))
    };
    let mut record_authorities = None;
    let entries = registry::list(catalogue)?;
    let repository = catalogue.repository_root()?;
    // Each worker admits declarations in order. Verify and emit each batch
    // in registry order, even when workers finish in a different order.
    for (chunk, receipts) in
        super::native_worker::ordered_batches(&entries, repository, evaluator, parallel_native)
    {
        for (entry, receipt) in chunk.iter().zip(receipts?) {
            let group = format!("native:{}", entry.id);
            let path = format!("correspondences/native/{}", entry.file);
            let rule_sha = inputs
                .files
                .get(&path)
                .ok_or_else(|| invalid("native declaration missing from snapshot"))?;
            let declaration = read_declaration(catalogue.repository_root()?, inputs, &path)?;
            let plan = super::native_worker::verify(
                &receipt,
                &entry.id,
                &inputs.sha256,
                &declaration,
                rule_sha,
                source,
            )?;
            let source_class = plan.identity["source"]["class"]
                .as_str()
                .ok_or_else(|| invalid("native source class missing"))?;
            for route in &plan.routes {
                match &route.target {
                    Selection::Event {
                        definition,
                        profiles,
                        ..
                    } => {
                        result.selected_modules.insert(module(definition)?);
                        for profile in profiles {
                            result.selected_modules.insert(module(profile)?);
                        }
                    }
                    Selection::Record { definition } | Selection::State { definition } => {
                        result.selected_modules.insert(module(definition)?);
                    }
                }
            }
            for rule in &plan.rules {
                let required_source_id = matches!(rule, Rule::PairedEnumeration(r)
                if source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required");
                let occurrence_path;
                let fingerprint_paths;
                let hassh_paths;
                let pair_paths;
                let geographic_paths;
                let branches = match rule {
                Rule::ObjectGeographic(r) => {
                    geographic_paths = [r.source_path("coordinates"), r.source_path("lat"), r.source_path("long")];
                    geographic_branches(r, &geographic_paths, &source["objects"][&r.source_object]["attributes"])
                }
                Rule::SingletonGeographic(r) => {
                    geographic_paths = [r.source_path("coordinates"), r.source_path("lat"), r.source_path("long")];
                    geographic_branches_for(&r.source_object, [&r.target_path, &r.target_latitude_path, &r.target_longitude_path], &geographic_paths,
                        &source["objects"][&r.source_object]["attributes"], json!({
                            "association":"static_singleton_paths", "source_and_target_parents":"scalar_only",
                            "source_presence":"required_and_at_least_one_nonempty_scalar_text",
                            "target_owner_creation":"at_authored_static_path", "arrays":"refused",
                            "witnesses_inferred":false
                        }))
                }
                Rule::ObjectPairedEnumeration(r) => {
                    pair_paths = [r.source_path(&r.source_id_field), r.source_path(&r.source_label_field)];
                    object_enum_branches(r, &pair_paths, &source["objects"][&r.source_object]["attributes"])
                }
                Rule::ReportedHassh(r) => {
                    let hash = &r.fingerprint;
                    let prefix = format!("{}.fingerprint", r.source_field);
                    hassh_paths = [format!("{}.algorithm", r.source_field), prefix.clone(),
                        format!("{prefix}.value")].into_iter()
                        .chain(hash.components().into_iter().flat_map(|(id, label, _)|
                            [format!("{prefix}.{id}"), format!("{prefix}.{label}")]))
                        .collect::<Vec<_>>();
                    let mut branches = vec![
                        (r.source_field.as_str(), hash.target_path.as_str(), "keyword", Some(json!({
                            "field":r.source_field,"role":"ssh_hassh_object","required_members":["fingerprint"],
                            "algorithm_suite":r.target_path,"role_inferred":false,"atomic":true
                        }))),
                        (hassh_paths[0].as_str(), r.target_path.as_str(), "wildcard", Some(json!({
                            "field":hassh_paths[0],"role":"offered_algorithms","encoding":"unchanged_reported_text"
                        }))),
                        (hassh_paths[1].as_str(), hash.target_path.as_str(), "keyword", Some(json!({
                            "field":hassh_paths[1],"role":"fingerprint_object",
                            "required_members":["value","algorithm_id"],"atomic":true
                        }))),
                        (hassh_paths[2].as_str(), hash.target_path.as_str(), "keyword", Some(json!({
                            "field":hassh_paths[2],"role":"value_projection","encoding":"unchanged_reported_text"
                        }))),
                    ];
                    for (index, (_, _, component)) in hash.components().into_iter().enumerate() {
                        let id = hassh_paths[3 + index * 2].as_str();
                        let label = hassh_paths[4 + index * 2].as_str();
                        branches.extend([
                            (id, component.target_path.as_str(), "keyword", Some(json!({
                                "field":id,"role":"known_value_projection",
                                "in":component.known_values.iter().map(|value|value.source_id).collect::<Vec<_>>()
                            }))),
                            (id, component.target_unmapped_path.as_str(), "long", Some(json!({
                                "field":id,"role":"unmapped_code_projection","in":[0,99]
                            }))),
                            (label, component.target_label_path.as_str(), "wildcard", Some(json!({
                                "field":label,"role":"observed_label_projection","paired_id":id,
                                "known_caption":"exact_pinned_caption_represented_by_native_value",
                                "preserve":"reported_for_reserved_or_missing_id"
                            }))),
                        ]);
                    }
                    branches
                }
                Rule::RawDataFingerprint(r) => {
                    fingerprint_paths = std::iter::once(r.source_field.clone())
                        .chain(std::iter::once(format!("{}.value", r.source_field)))
                        .chain(r.components().into_iter().flat_map(|(id, label, _)| [format!("{}.{id}", r.source_field), format!("{}.{label}", r.source_field)]))
                        .collect::<Vec<_>>();
                    let mut branches = vec![
                        (fingerprint_paths[0].as_str(), r.target_path.as_str(), "keyword", Some(json!({
                            "field":r.source_field,"type":"object","role":"object_conversion","source_object":r.source_object,
                            "value_source":fingerprint_paths[1],"atomic":true,"required_members":["value","algorithm_id"],
                            "projected_members":["value","algorithm_id","algorithm","encoding_id","encoding","serialization_id","serialization"],
                            "targets":rule.targets().map(|(path, _)|path).collect::<Vec<_>>(),
                            "unknown_members":"refused","missing":"absent","null":"refused","integrity_verified":false
                        }))),
                        (fingerprint_paths[1].as_str(), r.target_path.as_str(), "keyword", Some(json!({
                            "field":fingerprint_paths[1],"type":"string","role":"value_projection","required_when_parent_present":true,
                            "encoding":"unchanged_reported_text","digest_format_imposed":false,"integrity_verified":false,"null":"refused"
                        }))),
                    ];
                    for (index, (id, _, component)) in r.components().into_iter().enumerate() {
                        let source_id = fingerprint_paths[2 + index * 2].as_str();
                        let source_label = fingerprint_paths[3 + index * 2].as_str();
                        let required = source["objects"][&r.source_object]["attributes"][id]["requirement"] == "required";
                        branches.extend([
                            (source_id, component.target_path.as_str(), "keyword", Some(json!({
                                "field":source_id,"role":"known_value_projection","in":component.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>(),
                                "required_when_parent_present":required,"missing":"absent_unless_required","null":"refused","outside_pinned_enum":"refused"
                            }))),
                            (source_id, component.target_unmapped_path.as_str(), "long", Some(json!({
                                "field":source_id,"role":"unmapped_code_projection","in":[0,99],"encoding":"exact_reported_integer",
                                "required_when_parent_present":required,"missing":"absent_unless_required","null":"refused"
                            }))),
                            (source_label, component.target_label_path.as_str(), "wildcard", Some(json!({
                                "field":source_label,"role":"observed_label_projection","present":true,"paired_id":source_id,
                                "missing_id":if required {"refused"} else {"label_only"},"id_inferred":false,
                                "known_caption":"exact_pinned_caption","other_label":"optional_source_text","null":"refused"
                            }))),
                        ]);
                    }
                    branches
                }
                Rule::ObjectSignedIntegerOrDecimal(r) => {
                    occurrence_path = r.source_path();
                    let attr = &source["objects"][&r.source_object]["attributes"][&r.source_value_field];
                    let base = json!({
                        "field":occurrence_path,"source_object":r.source_object,"type":"integer",
                        "declared_source_type":attr["type"],"required_when_parent_present":attr["requirement"]=="required",
                        "missing":"absent_unless_required","null":"refused","fraction":"refused",
                        "association_id":r.association_id,"parent_conversion":"partial",
                        "association":"explicit_source_anchor_with_native_references","reference_route":r.reference_route,
                        "source_validation":"selected_parent_presence_and_exact_integer_shape_with_all_supplied_identity_alternatives",
                        "identity_presence":"at_least_one_declared_alternative","identity_match":"all_supplied_source_alternatives",
                        "reference_resolution":"canonical_declared_native_owners_and_roles","unrelated_target_occurrences":"preserved",
                        "shared_target":"refused","representations":"exclusive_numeric_or_decimal",
                        "unit_conversion":"none","max_decimal_bytes":r.max_decimal_bytes
                    });
                    let mut numeric = base.clone();
                    numeric["when"] = json!("fits_signed_64_bit");
                    numeric["transformation"] = json!("identity");
                    numeric["alternative_must_be_absent"] = json!(r.target_decimal_path);
                    let mut decimal = base;
                    decimal["when"] = json!("outside_signed_64_bit");
                    decimal["transformation"] = json!("exact_integer_to_decimal_text");
                    decimal["alternative_must_be_absent"] = json!(r.target_path);
                    vec![
                        (occurrence_path.as_str(),r.target_path.as_str(),"long",Some(numeric)),
                        (occurrence_path.as_str(),r.target_decimal_path.as_str(),"keyword",Some(decimal)),
                    ]
                }
                Rule::ObjectBoolean(r) => {
                    occurrence_path = r.source_path();
                    let attr = &source["objects"][&r.source_object]["attributes"][&r.source_value_field];
                    vec![(occurrence_path.as_str(), r.target_path.as_str(), "boolean", Some(json!({
                        "field":occurrence_path,"source_object":r.source_object,"type":"boolean",
                        "declared_source_type":attr["type"],"required_when_parent_present":attr["requirement"]=="required",
                        "missing":"absent_unless_required","null":"refused","false":"preserved","true":"preserved",
                        "transformation":"identity","target_equivalence":"exact_boolean",
                        "association_id":r.association_id,"parent_conversion":"partial",
                        "association":"explicit_source_anchor_with_native_references",
                        "reference_route":r.reference_route,
                        "source_validation":"selected_parent_presence_and_boolean_shape_with_all_supplied_identity_alternatives",
                        "identity_presence":"at_least_one_declared_alternative",
                        "identity_match":"all_supplied_source_alternatives",
                        "reference_resolution":"canonical_declared_native_owners_and_roles",
                        "unrelated_target_occurrences":"preserved","shared_target":"refused"
                    })))]
                }
                Rule::ObjectText(r) => {
                    occurrence_path = r.source_path();
                    let attr = &source["objects"][&r.source_object]["attributes"][&r.source_value_field];
                    let (kind, condition) = object_text_projection(r, attr, &occurrence_path);
                    vec![(occurrence_path.as_str(), r.target_path.as_str(), kind, Some(condition))]
                }
                Rule::ObjectString(r) => {
                    occurrence_path = r.source_path();
                    let mut attributes = &source["classes"][source_class]["attributes"];
                    let mut parents = Vec::new();
                    let mut parent_path = String::new();
                    for key in std::iter::once(r.source_field.as_str()).chain(r.source_descend.iter().map(String::as_str)) {
                        if !parent_path.is_empty() { parent_path.push('.'); }
                        parent_path.push_str(key);
                        let attr = &attributes[key];
                        let object = attr["object_type"].as_str().ok_or_else(|| invalid("missing referenced source object"))?;
                        let members = source["objects"][object]["attributes"].as_object()
                            .ok_or_else(|| invalid("missing referenced source members"))?;
                        let required_members = members.iter().filter(|(_, value)| value["requirement"] == "required")
                            .map(|(name, value)| json!({"field":name,"type":value["type"],"null":"refused",
                                "domain":if value["type"] == "string_t" {"nonempty_text"} else {"signed_integer"}}))
                            .collect::<Vec<_>>();
                        parents.push(json!({"field":parent_path,"source_object":object,"required":attr["requirement"] == "required",
                            "required_members":required_members,"array":"refused","null":"refused"}));
                        attributes = &source["objects"][object]["attributes"];
                    }
                    vec![(occurrence_path.as_str(), r.target_path.as_str(), "keyword", Some(json!({
                        "field":occurrence_path,"source_object":r.source_object,"type":"string","source_parents":parents,
                        "missing":"absent_unless_required","required_when_parent_present":attributes[&r.source_value_field]["requirement"] == "required",
                        "null":"refused","empty":"preserved","transformation":"none","target_equivalence":"exact_text",
                        "association_id":r.association_id,"witnesses":r.witnesses,"reference_witnesses":r.reference_witnesses,
                        "parent_conversion":"partial","association": if r.preserve_unmatched_targets {
                            "explicit_exhaustive_source_with_preserved_native_owners"
                        } else {"explicit_exhaustive_bijection"},
                        "reference_resolution":"canonical_selected_owner_with_unique_matching_identity"
                    })))]
                }
                Rule::SingletonUidPair(r) => {
                    pair_paths = [r.source_path("uid"), r.source_path("uid_numeric")];
                    let mut attributes=&source["classes"][source_class]["attributes"];
                    let mut parents=Vec::new();let mut parent_path=String::new();
                    for key in std::iter::once(r.source_field.as_str()).chain(r.source_descend.iter().map(String::as_str)) {
                        if !parent_path.is_empty(){parent_path.push('.');}parent_path.push_str(key);
                        let attr=&attributes[key];let object=attr["object_type"].as_str().ok_or_else(||invalid("missing UID source parent"))?;
                        parents.push(json!({"field":parent_path,"source_object":object,"required":attr["requirement"]=="required","null":"refused","array":"refused"}));
                        attributes=&source["objects"][object]["attributes"];
                    }
                    let required=attributes.as_object().ok_or_else(||invalid("missing UID source members"))?.iter()
                        .filter(|(_,v)|v["requirement"]=="required").map(|(key,_)|key).collect::<Vec<_>>();
                    let presence=crate::conversion::uid_presence_metadata(source,&r.source_object)?;
                    [0usize,1].into_iter().map(|index| {
                        let member=if index==0 {"uid"}else{"uid_numeric"};
                        let mut predicate=json!({"field":pair_paths[index],"type":if index==0 {"string"}else{"signed_integer"},
                            "source_object":r.source_object,"source_parents":parents,"required_when_parent_present":attributes[member]["requirement"]=="required",
                            "required_owner_members":required,"owner_constraints":source["objects"][&r.source_object].get("constraints"),"owner_presence_plan":presence,
                            "target_pair":[r.target_path,r.target_numeric_path],"atomic":true,"null":"refused","missing":"absent_unless_required",
                            "parent_conversion":"partial","decimal_equivalence_asserted":false,"transformation":"none",
                            "existing_other_facts":"require_independently_supplied_nonempty_equal_uid"});
                        if index==1 {
                            predicate["minimum"]=json!(i64::MIN);predicate["maximum"]=json!(i64::MAX);
                            predicate["requires_uid"]=json!(pair_paths[0]);predicate["encoding"]=json!("exact_reported_number");
                        } else {predicate["empty"]=json!("preserved");predicate["required_when_present"]=json!(pair_paths[1]);}
                        (pair_paths[index].as_str(),if index==0 {r.target_path.as_str()} else {r.target_numeric_path.as_str()},if index==0 {"keyword"} else {"long"},Some(predicate))
                    }).collect()
                }
                Rule::ObjectUidPair(r) => {
                    pair_paths = [r.source_path("uid"), r.source_path("uid_numeric")];
                    let mut attributes=&source["classes"][source_class]["attributes"];
                    let mut parents=Vec::new();let mut parent_path=String::new();
                    for key in std::iter::once(r.source_field.as_str()).chain(r.source_descend.iter().map(String::as_str)) {
                        if !parent_path.is_empty(){parent_path.push('.');}parent_path.push_str(key);
                        let attr=&attributes[key];let object=attr["object_type"].as_str().ok_or_else(||invalid("missing UID source parent"))?;
                        parents.push(json!({"field":parent_path,"source_object":object,"required":attr["requirement"]=="required","null":"refused","array":if attr["is_array"]==true {"preserved_occurrences"}else{"refused"}}));
                        attributes=&source["objects"][object]["attributes"];
                    }
                    let required=attributes.as_object().ok_or_else(||invalid("missing UID source members"))?.iter()
                        .filter(|(_,v)|v["requirement"]=="required").map(|(key,_)|key).collect::<Vec<_>>();
                    let presence=crate::conversion::uid_presence_metadata(source,&r.source_object)?;
                    [0usize,1].into_iter().map(|index| {
                        let member=if index==0 {"uid"}else{"uid_numeric"};
                        let mut predicate=json!({"field":pair_paths[index],"type":if index==0 {"string"}else{"signed_integer"},
                            "source_object":r.source_object,"source_parents":parents,"required_when_parent_present":attributes[member]["requirement"]=="required",
                            "required_owner_members":required,"owner_constraints":source["objects"][&r.source_object].get("constraints"),"owner_presence_plan":presence,
                            "target_pair":[r.target_path,r.target_numeric_path],"atomic":true,"null":"refused","missing":"absent_unless_required",
                            "parent_conversion":"partial","decimal_equivalence_asserted":false,"transformation":"none",
                            "existing_other_facts":"require_independently_supplied_nonempty_equal_uid",
                            "association_id":r.association_id,"witnesses":r.witnesses,"association":"explicit_exhaustive_bijection"});
                        if !r.reference_witnesses.is_empty() {
                            predicate["reference_witnesses"]=json!(r.reference_witnesses);
                        }
                        if index==1 {
                            predicate["minimum"]=json!(i64::MIN);predicate["maximum"]=json!(i64::MAX);
                            predicate["requires_uid"]=json!(pair_paths[0]);predicate["encoding"]=json!("exact_reported_number");
                        } else {predicate["empty"]=json!("preserved");predicate["required_when_present"]=json!(pair_paths[1]);}
                        (pair_paths[index].as_str(),if index==0 {r.target_path.as_str()} else {r.target_numeric_path.as_str()},if index==0 {"keyword"} else {"long"},Some(predicate))
                    }).collect()
                }
                Rule::SingletonString(r) => {
                    occurrence_path = r.source_path();
                    let mut attributes = &source["classes"][source_class]["attributes"];
                    let mut parents = Vec::new();
                    let mut parent_path = String::new();
                    for key in std::iter::once(r.source_field.as_str()).chain(r.source_descend.iter().map(String::as_str)) {
                        if !parent_path.is_empty() { parent_path.push('.'); }
                        parent_path.push_str(key);
                        let attribute = &attributes[key];
                        let object = attribute["object_type"].as_str().ok_or_else(|| invalid("missing singleton source parent object"))?;
                        let required = attribute["requirement"] == "required";
                        parents.push(json!({"field":parent_path,"source_object":object,"required":required,
                            "missing":if required {"refused"} else {"absent"},"null":"refused","array":"refused"}));
                        attributes = &source["objects"][object]["attributes"];
                    }
                    vec![(occurrence_path.as_str(), r.target_path.as_str(), "keyword", Some(json!({
                        "field":occurrence_path,"source_object":r.source_object,"type":"string",
                        "source_parents":parents,
                        "missing":"absent_unless_required","required_when_parent_present":attributes[&r.source_value_field]["requirement"] == "required",
                        "owner_witness_required_by_source":attributes[&r.owner_witness.source_field]["requirement"] == "required",
                        "null":"refused","empty":"preserved","transformation":"none","target_equivalence":"exact_text",
                        "parent_conversion":"partial","association":"scalar_paths_fresh_owner_or_matching_witness",
                        "owner_witness":r.owner_witness,"existing_other_facts":"require_nonempty_equal_witness"
                    })))]
                }
                Rule::SingletonNonnegativeInteger(r) => {
                    occurrence_path = r.source_path();
                    vec![(
                        occurrence_path.as_str(),
                        r.target_path.as_str(),
                        "long",
                        Some(json!({
                            "field":occurrence_path,"source_object":r.source_object,"type":"integer","minimum":0,"maximum":i64::MAX,
                            "missing":"absent","null":"refused","parent_conversion":"partial","association":"static_singleton_paths",
                            "source_owner_constraints":"required_and_at_least_one_nonempty_text"
                        })),
                    )]
                }
                Rule::ObjectNonnegativeInteger(r) => {
                    occurrence_path = r.source_path();
                    let mut constraints = json!({
                        "field":occurrence_path,"source_object":r.source_object,"type":"integer","minimum":0,"maximum":i64::MAX,
                        "missing":"absent","null":"refused","association_id":r.association_id,"witnesses":r.witnesses,
                        "forbidden_target_fields":r.forbidden_target_fields,"parent_conversion":"partial","association":"explicit_exhaustive_bijection"
                    });
                    if let Some(route) = &r.reference_route {
                        constraints["association"] = json!("explicit_source_anchor_with_native_references");
                        constraints["reference_route"] = serde_json::to_value(route)?;
                        constraints["source_presence"] = json!("required_and_at_least_one_owner_members");
                    }
                    if r.preserve_unmatched_targets {
                        constraints["association"] = json!("explicit_exhaustive_source_with_preserved_native_owners");
                    }
                    if !r.reference_witnesses.is_empty() {
                        constraints["reference_witnesses"] = serde_json::to_value(&r.reference_witnesses)?;
                        constraints["source_presence"] = json!("required_identity_and_timestamp_members");
                    }
                    vec![(
                        occurrence_path.as_str(),
                        r.target_path.as_str(),
                        "long",
                        Some(constraints),
                    )]
                }
                Rule::ObjectToJsonText(r) => vec![(
                    r.source_field.as_str(),
                    r.target_path.as_str(),
                    "match_only_text",
                    Some(
                        json!({"field":r.source_field,
                        "type":if r.any_json_value {"json_value"} else {"object"},
                        "missing":if r.any_json_value {"absent_unless_required"} else {"absent"},
                        "null":if r.any_json_value {"encoded"} else {"refused"},
                        "encoding":if r.any_json_value {"exact_json_value"} else {"exact_json_object"},
                        "properties_normalized":false}),
                    ),
                )],
                Rule::ObjectPreservedTimestampPair(r) => {
                    pair_paths=[r.source_path(&r.source_value_field),r.source_path(&r.source_datetime_field)];
                    pair_paths.iter().zip([(&r.target_path,"long"),(&r.target_datetime_path,"keyword")]).map(|(field,(target,kind))| {
                        let mut constraints = json!({
                        "field":field,"epoch_field":pair_paths[0],"datetime_field":pair_paths[1],
                        "source_object":r.source_object,"association_id":r.association_id,
                        "association":"explicit_source_anchor_with_native_references","reference_route":r.reference_route,
                        "parent_conversion":"partial","source_presence":"required_and_at_least_one_owner_members",
                        "epoch_unit":"milliseconds","text_format":"rfc3339_explicit_offset",
                        "target_encoding":"supplied_representations_preserved","sibling_inferred":false,
                        "pair":"exact_same_instant","target_equivalence":"exact_integer_value_or_literal_datetime_text",
                        "missing":"absent_unless_individually_required",
                        "epoch_required":source["objects"][&r.source_object]["attributes"][&r.source_value_field]["requirement"]=="required",
                        "datetime_required":source["objects"][&r.source_object]["attributes"][&r.source_datetime_field]["requirement"]=="required",
                        "null":"refused","nonzero_submillisecond":"refused","unknown_offset":"refused",
                        "leap_second":"refused","utc_year_range":[1,9999],"text_max_bytes":64
                        });
                        if r.reference_route.is_none() {
                            constraints["association"] = json!("explicit_exhaustive_bijection");
                            constraints["witnesses"] = serde_json::to_value(&r.witnesses)?;
                            constraints["reference_witnesses"] = serde_json::to_value(&r.reference_witnesses)?;
                        }
                        Ok((field.as_str(),target.as_str(),kind,Some(constraints)))
                    }).collect::<Result<Vec<_>, Error>>()?
                }
                Rule::ObjectPairedTimestampMillis(r) => {
                    pair_paths = [r.source_path(&r.source_value_field), r.source_path(&r.source_datetime_field)];
                    pair_paths.iter().map(|field| (field.as_str(), r.target_path.as_str(), "date", Some(json!({
                        "field":field,"epoch_field":pair_paths[0],"datetime_field":pair_paths[1],
                        "source_object":r.source_object,"association_id":r.association_id,"witnesses":r.witnesses,
                        "association":if r.reference_route.is_some() {"explicit_source_anchor_with_native_references"}
                            else if r.target_wrapper_per_source {"explicit_exhaustive_bijection_with_target_wrapper"}
                            else {"explicit_exhaustive_bijection"},"parent_conversion":"partial",
                        "reference_route":r.reference_route,
                        "source_presence":"required_and_at_least_one_owner_members",
                        "epoch_unit":"milliseconds","text_format":"rfc3339_explicit_offset",
                        "target_encoding":"utc_rfc3339_milliseconds","pair":"exact_same_instant",
                        "missing":"absent_unless_epoch_required",
                        "epoch_required":source["objects"][&r.source_object]["attributes"][&r.source_value_field]["requirement"] == "required",
                        "null":"refused","nonzero_submillisecond":"refused","unknown_offset":"refused",
                        "leap_second":"refused","utc_year_range":[1,9999],"text_max_bytes":64
                    })))).collect()
                }
                Rule::PairedTimestampMillis(r) => [r.source_field.as_str(), r.source_datetime_field.as_str()]
                    .into_iter().map(|field| (field, r.target_path.as_str(), "date", Some(json!({
                        "field":field,"epoch_field":r.source_field,"datetime_field":r.source_datetime_field,
                        "epoch_unit":"milliseconds","text_format":"rfc3339_explicit_offset",
                        "target_encoding":"utc_rfc3339_milliseconds","pair":"exact_same_instant",
                        "missing":"absent_unless_epoch_required","epoch_required":source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required",
                        "null":"refused","nonzero_submillisecond":"refused","unknown_offset":"refused",
                        "leap_second":"refused","utc_year_range":[1,9999],"text_max_bytes":64
                    })))).collect(),
                Rule::TimezoneOffsetMinutes(r) => vec![(r.source_field.as_str(), r.target_path.as_str(), "keyword",
                    Some(json!({"field":r.source_field,"type":"integer","source_unit":"minutes",
                        "minimum":-1080,"maximum":1080,"target_encoding":"signed_hh_mm",
                        "missing":"absent_unless_required","required":source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required",
                        "null":"refused","zero":"+00:00","geographical_zone_inferred":false,
                        "target_equivalence":"exact_text"})))],
                Rule::DurationMillisToNanos(r) => vec![(r.source_field.as_str(), r.target_path.as_str(), "long",
                    Some(json!({"field":r.source_field,"source_unit":"milliseconds","target_unit":"nanoseconds",
                        "minimum":0,"maximum":i64::MAX / 1_000_000,"overflow":"refused","null":"refused",
                        "missing":"absent_unless_required","required":source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required"})))],
                Rule::IdentityByteCount(r) => vec![(
                    r.source_field.as_str(),
                    r.target_path.as_str(),
                    "long",
                    Some(
                        json!({"field":r.source_field,"type":"integer","minimum":0,"maximum":i64::MAX,"unit":"bytes","missing":"absent","null":"refused"}),
                    ),
                )],
                Rule::SignedIntegerOrDecimal(r) => [false, true].into_iter().map(|decimal| (
                    r.source_field.as_str(),
                    if decimal { r.target_decimal_path.as_str() } else { r.target_path.as_str() },
                    if decimal { "keyword" } else { "long" },
                    Some(json!({"field":r.source_field,"type":"signed_integer",
                        "branch":if decimal { "outside_signed64" } else { "signed64" },
                        "signed64_minimum":i64::MIN,"signed64_maximum":i64::MAX,
                        "encoding":if decimal { "canonical_integer_decimal" } else { "exact_reported_number" },
                        "exclusive_targets":[r.target_path,r.target_decimal_path],
                        "max_decimal_bytes":r.max_decimal_bytes,"expansion":"bounded_before_allocation",
                        "missing":"absent_unless_required",
                        "required":source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required",
                        "null":"refused","fraction":"refused","scale":"source_specific"})),
                )).collect(),
                Rule::GuardedSignedInteger(r) => vec![(
                    r.source_field.as_str(), r.target_path.as_str(), "long",
                    Some(json!({"field":r.source_field,"type":"signed_integer",
                        "minimum":i64::MIN,"maximum":i64::MAX,"encoding":"exact_reported_number",
                        "source_activities":r.source_activities,"other_activities":"value_must_be_absent",
                        "source_owner":r.source_owner,"source_object":r.source_object,
                        "source_identity":r.source_identity,"target_identity":r.target_identity,
                        "identity":"independent_nonempty_exact_text_equality_when_value_present",
                        "missing":"absent_unless_required","null":"refused",
                        "required":source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required"})),
                )],
                Rule::IdentityNonnegativeInteger(r) if !r.enum_codes.is_empty() => vec![(
                    r.source_field.as_str(), r.target_path.as_str(), "long",
                    Some(json!({"field":r.source_field,"type":"pinned_nonnegative_enum",
                        "allowed_codes":r.enum_codes,
                        "source_encoding":if r.source_array {"ordered_enum_array"} else {"scalar_enum_code"},
                        "target_encoding":if r.source_array {"ordered_enum_array"} else {"scalar_enum_code"},
                        "missing":"absent_unless_required","null":"refused","unknown_code":"refused"})),
                )],
                Rule::IdentityNonnegativeInteger(r) => vec![(
                    r.source_field.as_str(),
                    r.target_path.as_str(),
                    "long",
                    Some(
                        json!({"field":r.source_field,"type":"integer","minimum":0,"maximum":i64::MAX,"missing":"absent","null":"refused"}),
                    ),
                )],
                Rule::IdentityString(r) | Rule::LowercaseString(r) => scalar_text_branches(
                    r,
                    source["classes"][source_class]["attributes"][&r.source_field]["requirement"] == "required",
                    matches!(rule, Rule::LowercaseString(_)),
                ),
                Rule::IdentityBoolean(r) => vec![(
                    r.source_field.as_str(),
                    r.target_path.as_str(),
                    "boolean",
                    None,
                )],
                Rule::DnsResponseCode(r) => vec![
                    (r.source_field.as_str(), r.target_path.as_str(), "keyword",
                        Some(json!({"field":r.source_field,"in":r.known_values.iter().map(|value| value.source_id).collect::<Vec<_>>()}))),
                    (r.source_label_field.as_str(), r.target_label_path.as_str(), "keyword",
                        Some(json!({"field":r.source_label_field,"present":true,"paired_id":r.source_field}))),
                    (r.source_field.as_str(), r.target_group_path.as_str(), "keyword",
                        Some(json!({"field":r.source_field,"in":r.grouped_values.iter().map(|value| value.source_id).collect::<Vec<_>>()}))),
                    (r.source_field.as_str(), r.target_unmapped_path.as_str(), "long",
                        Some(json!({"field":r.source_field,"in":r.unmapped_codes}))),
                ],
                Rule::PairedIntegerEnumeration(r) => {
                    let mut branches = vec![
                        (r.source_field.as_str(), r.target_path.as_str(), "long",
                            Some(json!({"field":r.source_field,"in":r.source_codes.iter().copied()
                                .filter(|code| !r.fallback_contains(*code)).collect::<Vec<_>>()}))),
                        (r.source_label_field.as_str(), r.target_label_path.as_str(), "keyword",
                            Some(json!({"field":r.source_label_field,"present":true,"paired_id":r.source_field}))),
                    ];
                    if let Some(fallback) = &r.fallback {
                        branches.push((r.source_field.as_str(), fallback.target_path.as_str(), "long",
                            Some(json!({"field":r.source_field,"in":fallback.source_codes}))));
                    }
                    branches
                }
                Rule::PairedEnumeration(r) => {
                    scalar_enum_branches(r, required_source_id)
                }
            };
                let condition = match rule {
                    Rule::PairedTimestampMillis(r) => r.source_condition,
                    Rule::DurationMillisToNanos(r) => r.source_condition,
                    _ => None,
                };
                for (field, target, kind, mut predicate) in branches {
                    if let Some(TemporalCondition::Aggregate) = condition {
                        predicate
                        .as_mut()
                        .and_then(Value::as_object_mut)
                        .ok_or_else(|| invalid("missing temporal source predicate"))?
                        .insert(
                            "source_condition".into(),
                            json!({
                                "kind":"aggregate", "field":"count", "type":"integer",
                            "minimum":2, "upper_bound":"none",
                                "when":"any_rule_source_leaf_present",
                                "missing":"refused", "invalid":"refused",
                                "no_rule_source_leaf":"preserve_absence",
"primary_time":{
    "epoch_field":"time","datetime_field":"time_dt","epoch_required":true,
    "epoch_unit":"milliseconds","text_format":"rfc3339_explicit_offset","pair":"exact_same_instant",
    "start_epoch_field":"start_time","start_datetime_field":"start_time_dt","start_required":false,
    "relation":"same_instant_when_start_present","missing_epoch":"refused","conflict":"refused",
    "null":"refused","nonzero_submillisecond":"refused","unknown_offset":"refused","leap_second":"refused",
    "utc_year_range":[1,9999],"text_max_bytes":64,"target_projection":"none",
    "managed_end_relation":"not_before_primary_time",
    "managed_duration_relation":"elapsed_from_primary_time_when_managed_end_present",
    "missing_start":"not_materialized"
}
                            }),
                        );
                    }
                    let source_path = format!("class:{source_class}.{field}");
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let mut context = json!({"routes":&plan.routes,"operation":rule.operation(),"meaning":rule.meaning(),"source_description":plan.source_descriptions.get(field)});
                    if let Rule::IdentityString(r) | Rule::LowercaseString(r) = rule
                        && r.verify_guarded_target
                    {
                        context["guarded_target"] = json!({
                            "mode":"verify_existing", "guards":"preserved_from_routes",
                            "context":"original_before_projection", "missing_context":"refused",
                            "missing_source":"refused", "source_conflict":"refused",
                            "unguarded_route":"ordinary_projection"
                        });
                    }
                    if matches!(
                        rule,
                        Rule::IdentityByteCount(_)
                            | Rule::IdentityString(_)
                            | Rule::LowercaseString(_)
                            | Rule::SingletonString(_)
                            | Rule::SingletonUidPair(_)
                            | Rule::ObjectUidPair(_)
                            | Rule::ObjectString(_)
                            | Rule::ObjectText(_)
                            | Rule::ObjectPairedTimestampMillis(_)
                            | Rule::ObjectPreservedTimestampPair(_)
                            | Rule::ObjectBoolean(_)
                            | Rule::ObjectSignedIntegerOrDecimal(_)
                            | Rule::IdentityNonnegativeInteger(_)
                            | Rule::GuardedSignedInteger(_)
                            | Rule::SignedIntegerOrDecimal(_)
                            | Rule::ObjectNonnegativeInteger(_)
                            | Rule::ObjectGeographic(_)
                            | Rule::SingletonGeographic(_)
                            | Rule::SingletonNonnegativeInteger(_)
                            | Rule::ObjectToJsonText(_)
                            | Rule::PairedTimestampMillis(_)
                            | Rule::DurationMillisToNanos(_)
                            | Rule::TimezoneOffsetMinutes(_)
                            | Rule::RawDataFingerprint(_)
                            | Rule::ReportedHassh(_)
                    ) {
                        context["source_predicate"] = predicate
                            .clone()
                            .ok_or_else(|| invalid("missing native source predicate"))?;
                    }
                    if let Rule::ObjectPairedEnumeration(r) = rule {
                        context["source_predicate"] = predicate
                            .clone()
                            .ok_or_else(|| invalid("missing occurrence enum predicate"))?;
                        context["pair"] = serde_json::to_value(rule)?;
                        context["source_enum"] = source["objects"][&r.source_object]["attributes"]
                            [&r.source_id_field]["enum"]
                            .clone();
                        context["occurrence"] = json!({"association_id":r.association_id,"witnesses":r.witnesses,
                            "association":"explicit_exhaustive_bijection","parent_conversion":"partial","atomic":true,
                            "source_object":r.source_object,"id_required_when_parent_present":source["objects"][&r.source_object]["attributes"][&r.source_id_field]["requirement"]=="required",
                            "known_caption":match r.label_policy {
                                crate::conversion::EnumerationLabelPolicy::RequireCaption => "exact_pinned_caption",
                                crate::conversion::EnumerationLabelPolicy::PreserveReported => "reported_label_preserved_with_advisory",
                            },"other_label_required":r.require_other_label,
                            "target_validation":"supplied_context","null":"refused","existing_target":"exact_or_refused"});
                        if r.allow_label_without_id {
                            context["occurrence"]["label_without_id"] =
                                json!("preserve_without_classifying");
                        }
                        if let Some(reference) = &r.reference_route {
                            context["occurrence"]["reference_route"] =
                                serde_json::to_value(reference)?;
                            context["occurrence"]["identity_match"] =
                                json!("all_supplied_alternatives_against_original_context");
                        }
                        if let Some(reference) = &r.constructed_anchor_reference {
                            context["occurrence"]["constructed_anchor_reference"] =
                                serde_json::to_value(reference)?;
                            context["occurrence"]["construction_after_identity_verification"] =
                                json!(true);
                        }
                        if r.target_wrapper_per_source {
                            context["occurrence"]["target_wrapper_per_source"] = json!(true);
                        }
                    }
                    if let Rule::DnsResponseCode(r) = rule {
                        context["source_predicate"] = predicate
                            .clone()
                            .ok_or_else(|| invalid("missing DNS response predicate"))?;
                        let attributes = &source["classes"][source_class]["attributes"];
                        context["pair"] = serde_json::to_value(rule)?;
                        context["source_enum"] = attributes[&r.source_field]["enum"].clone();
                        context["source_label_description"] =
                            json!(plan.source_descriptions.get(&r.source_label_field));
                        context["original_header_reference"] = json!({
                            "binding":r.anchor_reference, "source":r.anchor_source, "target":r.anchor_target,
                        });
                    }
                    if let Rule::PairedIntegerEnumeration(r) = rule {
                        let attributes = &source["classes"][source_class]["attributes"];
                        context["source_predicate"] = predicate
                            .clone()
                            .ok_or_else(|| invalid("missing integer enum predicate"))?;
                        context["source_enum"] = attributes[&r.source_field]["enum"].clone();
                        context["pair"] = serde_json::to_value(rule)?;
                        context["source_label_description"] =
                            json!(plan.source_descriptions.get(&r.source_label_field));
                        if attributes[&r.source_field]["requirement"] == "required" {
                            context["source_requirements"] =
                                json!({(r.source_field.as_str()): "required"});
                        }
                    }
                    if let Rule::PairedEnumeration(r) = rule {
                        context["source_predicate"] =
                            predicate.ok_or_else(|| invalid("missing enum branch predicate"))?;
                        context["pair"] = serde_json::to_value(rule)?;
                        context["source_enum"] = source["classes"][source_class]["attributes"]
                            [&r.source_field]["enum"]
                            .clone();
                        context["source_label_description"] =
                            json!(plan.source_descriptions.get(&r.source_label_field));
                        if required_source_id {
                            context["source_requirements"] =
                                json!({(r.source_field.as_str()): "required"});
                        }
                    }
                    if let Rule::RawDataFingerprint(r) = rule {
                        context["atomic_source_object"] = json!({"field":r.source_field,"source_object":r.source_object,
                            "required_members":["value","algorithm_id"],"unknown_members":"refused","integrity_verified":false});
                        for (id, label, component) in r.components() {
                            if component.targets().any(|(path, _)| path == target) {
                                context["source_enum"] =
                                    source["objects"][&r.source_object]["attributes"][id]["enum"]
                                        .clone();
                                context["pair"] = json!({"source_id":format!("{}.{id}",r.source_field),
                                    "source_label":format!("{}.{label}",r.source_field),"known_values":component.known_values,
                                    "target_path":component.target_path,"target_label_path":component.target_label_path,
                                    "target_unmapped_path":component.target_unmapped_path});
                            }
                        }
                    }
                    if let Rule::SingletonUidPair(pair) = rule
                        && target == pair.target_numeric_path
                        && let Some(carrier) = pair.raw_carrier()
                    {
                        let authority = ecs
                            .field_provenance(carrier, inputs)?
                            .ok_or_else(|| invalid("UID pair ECS raw carrier authority missing"))?;
                        context["raw_long_authority"] = json!({
                            "kind":"compiled_native_raw_long","leaf":target,"ecs_carrier":authority
                        });
                    }
                    let authority = field_authority(rule, target, &ecs, inputs)?;
                    let definitions = if let Some(authority) = authority {
                        context["ecs_reference"] = authority;
                        Vec::new()
                    } else {
                        vec![module(
                            match rule {
                                Rule::RawDataFingerprint(r) => r.owner(target),
                                Rule::ReportedHassh(r) => r.owner(target),
                                _ => rule.target_object_at(target),
                            }
                            .ok_or_else(|| invalid("missing native target owner"))?,
                        )?]
                    };
                    result.rows.push(json!({
                    "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                    "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                    "target":target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                    "provenance":{"declaration":path,"identity":&plan.identity,"qualification":"compiled_field_projection"},
                    "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                }));
                }
            }
            if let Some(parent) = query_parent_export::parent(&plan.rules, source, source_class)? {
                let source_path = format!("class:{source_class}.{}", parent.field);
                let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                let mut context = parent.metadata;
                context["routes"] = serde_json::to_value(&plan.routes)?;
                result.rows.push(json!({
                    "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                    "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                    "target":parent.anchor,"target_type":"object","nickel_definitions":[module(&parent.object)?],"target_context":context,
                    "provenance":{"declaration":path,"identity":&plan.identity,"qualification":"compiled_joint_query_projection"},
                    "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                }));
            }
            if let Some(parent) = scan_parent_export::parent(&plan.rules, source, source_class)? {
                let source_path = format!("class:{source_class}.{}", parent.field);
                let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                if record_authorities.is_none() {
                    record_authorities = Some(record_field_authorities(catalogue)?);
                }
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("missing constructed scan reference authority"))?;
                let (kind, definitions) =
                    record_field_authority(&parent.reference, authorities, &ecs, inputs)?;
                if kind != "keyword" {
                    return Err(invalid(
                        "constructed scan reference must have keyword authority",
                    ));
                }
                let mut reference_context = parent.metadata["constructed_reference"].clone();
                reference_context["operation"] = json!("source_bound_anchor_reference");
                reference_context["routes"] = serde_json::to_value(&plan.routes)?;
                reference_context["source_object"] = json!("malware_scan_info");
                reference_context["identity_verification"] =
                    parent.metadata["identity_verification"].clone();
                reference_context["source_parent_null_or_array"] = json!("refused");
                reference_context["whole_source_validated"] = json!(false);
                let mut context = parent.metadata;
                context["routes"] = serde_json::to_value(&plan.routes)?;
                result.rows.push(json!({
                    "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                    "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                    "target":parent.anchor,"target_type":"object","nickel_definitions":[module(&parent.object)?],"target_context":context,
                    "provenance":{"declaration":path,"identity":&plan.identity,"qualification":"compiled_joint_scan_projection"},
                    "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                }));
                result.rows.push(json!({
                    "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                    "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                    "target":parent.reference,"target_type":kind,"nickel_definitions":definitions,"target_context":reference_context,
                    "provenance":{"declaration":path,"identity":&plan.identity,"qualification":"compiled_source_bound_anchor_reference"},
                    "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                }));
            }
            if !plan.record_groups.is_empty() && record_authorities.is_none() {
                record_authorities = Some(record_field_authorities(catalogue)?);
            }
            for owned in &plan.record_groups {
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("missing source-owned field authority"))?;
                let mut collection_definitions = BTreeSet::new();
                for field in std::iter::once(owned.target_discriminator.as_str())
                    .chain(owned.fields.iter().map(|f| f.target.as_str()))
                    .chain(owned.timestamps.iter().flat_map(|p| p.targets()))
                {
                    let field = format!("{}.{}", owned.target_owner, field);
                    let (_, definitions) =
                        record_field_authority(&field, authorities, &ecs, inputs)?;
                    collection_definitions.extend(definitions);
                }
                let collection_kind = authorities
                    .get(&owned.target_owner)
                    .map(|a| a.kind.as_str())
                    .or_else(|| ecs.field_type(&owned.target_owner))
                    .unwrap_or("object");
                if !matches!(collection_kind, "object" | "nested") {
                    return Err(invalid(
                        "source-owned collection authority is not an object",
                    ));
                }
                let parent_authority = owned
                    .parent
                    .as_ref()
                    .map(|parent| {
                        let mut definitions = BTreeSet::new();
                        for member in [&parent.discriminator, &parent.references]
                            .into_iter()
                            .chain(parent.singletons.iter().map(|child| &child.reference))
                        {
                            let (_, owners) = record_field_authority(
                                &format!("{}.{}", parent.target_owner, member),
                                authorities,
                                &ecs,
                                inputs,
                            )?;
                            definitions.extend(owners);
                        }
                        let kind = authorities
                            .get(&parent.target_owner)
                            .map(|a| a.kind.as_str())
                            .or_else(|| ecs.field_type(&parent.target_owner))
                            .unwrap_or("object");
                        if !matches!(kind, "object" | "nested") {
                            return Err(invalid("source-owned parent authority is not an object"));
                        }
                        Ok::<_, Error>((
                            kind.to_owned(),
                            definitions.into_iter().collect::<Vec<_>>(),
                        ))
                    })
                    .transpose()?;
                for partition in &owned.partitions {
                    let mut branches = vec![(
                        partition.source_path.clone(),
                        owned.target_owner.clone(),
                        "record_collection",
                        None,
                    )];
                    if let Some(reference) = &partition.event_reference {
                        branches.push((
                            partition.source_path.clone(),
                            reference.clone(),
                            "generated_reference",
                            None,
                        ));
                    }
                    if partition.parent_tag.is_some() {
                        let parent = owned
                            .parent
                            .as_ref()
                            .ok_or_else(|| invalid("missing parent owner"))?;
                        let (source_parent, _) = partition
                            .source_path
                            .split_once('.')
                            .ok_or_else(|| invalid("missing source parent path"))?;
                        branches.push((
                            source_parent.to_owned(),
                            parent.target_owner.clone(),
                            "parent_occurrence",
                            None,
                        ));
                    }
                    branches.extend(owned.fields.iter().map(|field| {
                        (
                            format!("{}.{}", partition.source_path, field.source),
                            format!("{}.{}", owned.target_owner, field.target),
                            "field_projection",
                            Some(OwnedProjection::Text(field)),
                        )
                    }));
                    branches.extend(owned.timestamps.iter().flat_map(|pair| {
                        pair.sources()
                            .into_iter()
                            .zip(pair.targets())
                            .enumerate()
                            .map(move |(index, (source, target))| {
                                (
                                    format!("{}.{}", partition.source_path, source),
                                    format!("{}.{}", owned.target_owner, target),
                                    "field_projection",
                                    Some(OwnedProjection::Timestamp(pair, index)),
                                )
                            })
                    }));
                    for (field, target, role, projection) in branches {
                        let source_path = format!("class:{source_class}.{field}");
                        let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                        let attribute = resolved_attribute(source, &resolved)?;
                        let description = attribute["description"]
                            .as_str()
                            .ok_or_else(|| invalid("source-owned source meaning missing"))?;
                        let (kind, definitions) = if role == "record_collection" {
                            (
                                collection_kind.to_owned(),
                                collection_definitions.iter().cloned().collect(),
                            )
                        } else if role == "parent_occurrence" {
                            parent_authority
                                .as_ref()
                                .ok_or_else(|| invalid("missing parent metadata authority"))?
                                .clone()
                        } else {
                            record_field_authority(&target, authorities, &ecs, inputs)?
                        };
                        let mut context = json!({
                            "routes":plan.routes,"operation":"source_owned_records","meaning":owned.meaning,
                            "group_id":owned.id,"source_description":description,"source_object":owned.source_object,
                            "partition":partition,"parent":owned.parent,"owned_targets":owned.owned_paths(),
                            "existing_target":"exact_or_refused","missing_target":"insert",
                            "physical_order":"partition_then_source","equal_records":"preserved",
                            "association":"constructed_from_source_not_inferred_against_context",
                            "complete_source_conversion":false,"other_source_members":"retained_and_reported_unconverted",
                            "target_validation":"complete_selected_native_plan_before_publication",
                            "source_predicate":{
                                "field":field,"role":role,"declared_source_type":attribute["type"],
                                "source_array":attribute["is_array"]==true,
                                "required_when_parent_present":attribute["requirement"]=="required",
                                "missing":"absent_unless_required","null":"refused",
                                "empty_collection":"preserved","occurrence_budget":4096,
                                "source_validation":"selected_path_presence_and_encoded_field_shape"
                            }
                        });
                        if let Some(projection) = projection {
                            let details =
                                owned_projection_metadata(projection, &partition.source_path);
                            let values = details.as_object().ok_or_else(|| {
                                invalid("owned projection metadata must be an object")
                            })?;
                            for (key, value) in values {
                                context["source_predicate"][key] = value.clone();
                            }
                        } else if role == "parent_occurrence" {
                            context["source_predicate"]["target_cardinality"] =
                                json!("array_occurrence");
                            context["source_predicate"]["empty_collection"] = Value::Null;
                            context["source_predicate"]["records_source_path"] =
                                json!(partition.source_path);
                            context["source_predicate"]["empty_records"] =
                                json!("parent_and_empty_references_preserved");
                        } else if role == "generated_reference" {
                            context["source_predicate"]["generation"] =
                                json!("canonical_pointer_to_new_occurrence");
                            context["source_predicate"]["target_cardinality"] =
                                json!(if partition.parent_tag.is_some() {
                                    "scalar"
                                } else {
                                    "array"
                                });
                            context["source_predicate"]["points_to"] =
                                json!(if partition.parent_tag.is_some() {
                                    "source_owned_parent"
                                } else {
                                    "source_owned_records"
                                });
                        }
                        if let Some(authority) = ecs.field_provenance(&target, inputs)? {
                            context["ecs_reference"] = authority;
                        }
                        result.rows.push(json!({
                            "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                            "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                            "target":target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                            "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_source_owned_projection"},
                            "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                        }));
                    }
                    if partition.parent_tag.is_some()
                        && let Some(parent) = &owned.parent
                    {
                        let (source_parent, _) = partition
                            .source_path
                            .split_once('.')
                            .ok_or_else(|| invalid("missing singleton source parent"))?;
                        for child in &parent.singletons {
                            let branches = singleton_branches(child, parent, source_parent);
                            let mut child_definitions = BTreeSet::new();
                            for branch in &branches {
                                if branch.target != child.target_owner {
                                    let (_, definitions) = record_field_authority(
                                        &branch.target,
                                        authorities,
                                        &ecs,
                                        inputs,
                                    )?;
                                    child_definitions.extend(definitions);
                                }
                            }
                            for branch in branches {
                                let source_path = format!("class:{source_class}.{}", branch.field);
                                let resolved =
                                    resolve_source(source, &source_path).map_err(invalid)?;
                                let attribute = resolved_attribute(source, &resolved)?;
                                let description = attribute["description"]
                                    .as_str()
                                    .ok_or_else(|| invalid("singleton source meaning missing"))?;
                                let (kind, definitions) = if branch.role == "singleton_occurrence" {
                                    let kind = authorities
                                        .get(&child.target_owner)
                                        .map(|a| a.kind.as_str())
                                        .or_else(|| ecs.field_type(&child.target_owner))
                                        .unwrap_or("object");
                                    if !matches!(kind, "object" | "nested") {
                                        return Err(invalid(
                                            "singleton collection authority is not an object",
                                        ));
                                    }
                                    (kind.to_owned(), child_definitions.iter().cloned().collect())
                                } else {
                                    record_field_authority(
                                        &branch.target,
                                        authorities,
                                        &ecs,
                                        inputs,
                                    )?
                                };
                                let object = &source["objects"][&child.source_object];
                                let attributes =
                                    object["attributes"].as_object().ok_or_else(|| {
                                        invalid("singleton source attributes missing")
                                    })?;
                                let required_members: Vec<_> = attributes
                                    .iter()
                                    .filter(|(_, a)| a["requirement"] == "required")
                                    .map(|(k, _)| k)
                                    .collect();
                                let mut predicate = json!({
                                    "field":branch.field,"role":branch.role,"declared_source_type":attribute["type"],
                                    "source_array":attribute["is_array"]==true,
                                    "required_when_parent_present":attribute["requirement"]=="required",
                                    "missing":"absent_unless_required","null":"refused",
                                    "parent_conversion":"joint_with_records_and_section",
                                    "source_parent":source_parent,"source_constraints":object.get("constraints"),
                                    "required_members":required_members,"projected_members":child.source_fields().collect::<Vec<_>>(),
                                    "source_validation":"selected_path_presence_typed_members_and_object_constraints"
                                });
                                predicate
                                    .as_object_mut()
                                    .ok_or_else(|| invalid("singleton predicate"))?
                                    .extend(
                                        branch
                                            .predicate
                                            .as_object()
                                            .ok_or_else(|| invalid("singleton branch predicate"))?
                                            .clone(),
                                    );
                                let mut context = json!({
                                    "routes":plan.routes,"operation":"source_owned_records","meaning":owned.meaning,
                                    "group_id":owned.id,"source_description":description,"source_object":child.source_object,
                                    "partition":partition,"parent":owned.parent,"singleton":child,"owned_targets":owned.owned_paths(),
                                    "existing_target":"exact_or_refused","missing_target":"insert",
                                    "physical_order":"partition_then_source","equal_records":"preserved",
                                    "association":"constructed_from_source_not_inferred_against_context",
                                    "complete_source_conversion":false,"other_source_members":"retained_and_reported_unconverted",
                                    "target_validation":"complete_selected_native_plan_before_publication",
                                    "source_predicate":predicate
                                });
                                if let Some(authority) =
                                    ecs.field_provenance(&branch.target, inputs)?
                                {
                                    context["ecs_reference"] = authority;
                                }
                                result.rows.push(json!({
                                    "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                                    "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                                    "target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                                    "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_source_owned_projection"},
                                    "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                                }));
                            }
                        }
                    }
                }
            }
            if !plan.reference_value_groups.is_empty() && record_authorities.is_none() {
                record_authorities = Some(record_field_authorities(catalogue)?);
            }
            for coordinated in &plan.reference_value_groups {
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("missing coordinated field authority"))?;
                for branch in value_group_branches(coordinated) {
                    let source_path = format!("class:{source_class}.{}", branch.field);
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let attribute = resolved_attribute(source, &resolved)?;
                    let description = plan
                        .source_descriptions
                        .get(&branch.field)
                        .ok_or_else(|| invalid("coordinated source meaning missing"))?;
                    let (kind, definitions) =
                        record_field_authority(&branch.target, authorities, &ecs, inputs)?;
                    let mut context =
                        value_group_metadata(coordinated, branch.member, attribute, branch.role);
                    context["routes"] = serde_json::to_value(&plan.routes)?;
                    context["source_description"] = json!(description);
                    if let Some(authority) = ecs.field_provenance(&branch.target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({
                        "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                        "target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_coordinated_value_projection"},
                        "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                    }));
                }
            }
            if !plan.anchored_record_groups.is_empty() && record_authorities.is_none() {
                record_authorities = Some(record_field_authorities(catalogue)?);
            }
            for anchored in &plan.anchored_record_groups {
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("missing anchored field authority"))?;
                // The compiled plan admits an object collection on every route.
                // Metadata names its member definitions, not a fabricated parent field.
                let branches = anchored_branches(anchored);
                let mut collections = std::collections::BTreeMap::new();
                for branch in branches
                    .iter()
                    .filter(|b| anchored_child_export::is_collection(b.role))
                {
                    if collections.contains_key(&branch.target) {
                        continue;
                    }
                    let prefix = format!("{}.", branch.target);
                    let mut definitions = BTreeSet::new();
                    for member in branches.iter().filter(|b| {
                        !anchored_child_export::is_collection(b.role)
                            && !b.role.starts_with("record_linked_")
                            && b.target.starts_with(&prefix)
                    }) {
                        definitions.extend(
                            record_field_authority(&member.target, authorities, &ecs, inputs)?.1,
                        );
                    }
                    let kind = authorities
                        .get(&branch.target)
                        .map(|a| a.kind.as_str())
                        .or_else(|| ecs.field_type(&branch.target))
                        .unwrap_or("object");
                    if !matches!(kind, "object" | "nested") {
                        return Err(invalid("anchored collection authority is not an object"));
                    }
                    collections.insert(
                        branch.target.clone(),
                        (kind.to_owned(), definitions.into_iter().collect::<Vec<_>>()),
                    );
                }
                for branch in &branches {
                    let field = &branch.field;
                    let target = &branch.target;
                    let source_path = format!("class:{source_class}.{field}");
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let attribute = resolved_attribute(source, &resolved)?;
                    let description = plan
                        .source_descriptions
                        .get(field)
                        .ok_or_else(|| invalid("anchored source meaning missing"))?;
                    let mut context = anchored_metadata(anchored, branch, attribute, source)?;
                    let (kind, definitions) = if branch.role.starts_with("record_linked_") {
                        anchored_linked_export::target_authority(
                            branch,
                            &branches,
                            authorities,
                            &ecs,
                            inputs,
                            &mut context,
                        )?
                    } else if !anchored_child_export::is_collection(branch.role) {
                        record_field_authority(target, authorities, &ecs, inputs)?
                    } else {
                        collections
                            .get(target)
                            .cloned()
                            .ok_or_else(|| invalid("constructed collection metadata missing"))?
                    };
                    context["routes"] = serde_json::to_value(&plan.routes)?;
                    context["source_description"] = json!(description);
                    if let Some(authority) = ecs.field_provenance(target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({
                        "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                        "target":target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_anchored_record_projection"},
                        "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                    }));
                }
            }
            if !plan.source_owned_groups.is_empty() && record_authorities.is_none() {
                record_authorities = Some(record_field_authorities(catalogue)?);
            }
            for owned in &plan.source_owned_groups {
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("missing source-owned field authority"))?;
                let branches = source_owned_export::branches(owned, source, source_class)?;
                for branch in &branches {
                    let source_path = format!("class:{source_class}.{}", branch.field);
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let attribute = resolved_attribute(source, &resolved)?;
                    let description = plan
                        .source_descriptions
                        .get(&branch.field)
                        .ok_or_else(|| invalid("source-owned source meaning missing"))?;
                    let mut context = source_owned_export::metadata(owned, branch, attribute)?;
                    let (kind, definitions) = if branch.role.starts_with("record_linked_") {
                        anchored_linked_export::metadata(branch, source, &mut context)?;
                        anchored_linked_export::target_authority(
                            branch,
                            &branches,
                            authorities,
                            &ecs,
                            inputs,
                            &mut context,
                        )?
                    } else {
                        source_owned_export::target_authority(
                            branch,
                            &branches,
                            authorities,
                            &ecs,
                            inputs,
                        )?
                    };
                    context["routes"] = serde_json::to_value(&plan.routes)?;
                    context["source_description"] = json!(description);
                    if let Some(authority) = ecs.field_provenance(&branch.target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({
                        "id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                        "target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_source_owned_record_tree"},
                        "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"
                    }));
                }
            }
            if let Some(fresh) = &plan.fresh_records {
                if record_authorities.is_none() {
                    record_authorities = Some(record_field_authorities(catalogue)?);
                }
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("fresh field authority missing"))?;
                let branches = fresh_record_export::branches(fresh)?;
                for branch in &branches {
                    let source_path = format!("class:{source_class}.{}", branch.field);
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let attribute = resolved_attribute(source, &resolved)?;
                    let description =
                        plan.source_descriptions.get(&branch.field).ok_or_else(|| {
                            invalid(format!("fresh source meaning missing: {source_path}"))
                        })?;
                    let mut context =
                        fresh_record_export::metadata(fresh, branch, attribute, source)?;
                    let (kind, definitions) = if branch.predicate.get("linked_ancestry").is_some() {
                        anchored_linked_export::target_authority(
                            branch,
                            &branches,
                            authorities,
                            &ecs,
                            inputs,
                            &mut context,
                        )?
                    } else {
                        fresh_record_export::target_authority(
                            branch,
                            &branches,
                            authorities,
                            &ecs,
                            inputs,
                            &mut context,
                        )?
                    };
                    context["routes"] = serde_json::to_value(&plan.routes)?;
                    context["source_description"] = json!(description);
                    if let Some(authority) = ecs.field_provenance(&branch.target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({"id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,"target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_fresh_record_projection"},"in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"}));
                }
            }
            if let Some(connection) = &plan.connection_records {
                if record_authorities.is_none() {
                    record_authorities = Some(record_field_authorities(catalogue)?);
                }
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("connection field authority missing"))?;
                let proxy_source = connection.scope()?.has_proxy_source(source, source_class);
                let branches = connection_export::branches(connection, proxy_source)?;
                for branch in &branches {
                    let source_path = format!("class:{source_class}.{}", branch.field);
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let attribute = resolved_attribute(source, &resolved)?;
                    let description = plan
                        .source_descriptions
                        .get(&branch.field)
                        .ok_or_else(|| invalid("connection source meaning missing"))?;
                    let mut context = connection_export::metadata(
                        connection,
                        branch,
                        attribute,
                        source,
                        source_class,
                        proxy_source,
                    )?;
                    let (kind, definitions) = connection_export::target_authority(
                        connection,
                        branch,
                        &branches,
                        authorities,
                        &ecs,
                        inputs,
                        &mut context,
                    )?;
                    context["routes"] = serde_json::to_value(&plan.routes)?;
                    context["source_description"] = json!(description);
                    if let Some(authority) = ecs.field_provenance(&branch.target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({"id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                        "target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_connection_record_projection"},
                        "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"}));
                }
            }
            if let Some(peer) = &plan.peer_records {
                if record_authorities.is_none() {
                    record_authorities = Some(record_field_authorities(catalogue)?);
                }
                let authorities = record_authorities
                    .as_ref()
                    .ok_or_else(|| invalid("peer field authority missing"))?;
                let containers = if peer.reported_details {
                    let module = catalogue
                        .entry(peer_export::DETAIL_OWNER)
                        .and_then(|entry| entry.module.to_str())
                        .ok_or_else(|| invalid("reported peer metadata owner missing"))?;
                    peer_export::detail_containers(peer, authorities, module)?
                } else {
                    Default::default()
                };
                for branch in peer_export::branches(peer) {
                    let source_path = format!("class:{source_class}.{}", branch.field);
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let description = plan
                        .source_descriptions
                        .get(&branch.field)
                        .ok_or_else(|| invalid("peer source meaning missing"))?;
                    let (kind, definitions) = if branch.role == "observation_endpoint"
                        && branch.target == crate::conversion::PeerRecordGroup::OBSERVATION_TARGET
                    {
                        observation_endpoint_authority(authorities)?
                    } else if branch.role == "reported_endpoint_detail"
                        && let Some(module) = containers.get(&branch.target)
                    {
                        peer_export::object_authority(
                            &branch.target,
                            resolved_attribute(source, &resolved)?,
                            module,
                        )?
                    } else {
                        record_field_authority(&branch.target, authorities, &ecs, inputs)?
                    };
                    let mut context = json!({"operation":"peer_records","group_id":peer.id,"meaning":peer.meaning,
                        "role":branch.role,"predicate":branch.predicate,"routes":plan.routes,
                        "source_description":description});
                    if let Some(authority) = ecs.field_provenance(&branch.target, inputs)? {
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({"id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,"target":branch.target,"target_type":kind,"nickel_definitions":definitions,"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_peer_record_projection"},"in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"}));
                }
            }
            if let Some(origin) = &plan.cloud_origin {
                use crate::conversion::cloud_origin::{MEMBERS, ROOT};
                const OWNER: &str = "objects/native/cloud";
                let Some(entry) = catalogue.entry(OWNER) else {
                    return Err(invalid("Cloud owner declaration missing"));
                };
                let crate::model::Definition::NativeObject(object) =
                    catalogue.typed_definition(OWNER)?
                else {
                    return Err(invalid("Cloud owner must be a native object"));
                };
                let actor = object
                    .ecs_fields
                    .get("actor")
                    .filter(|_| object.instantiated_as == ROOT)
                    .ok_or_else(|| invalid("Cloud event-origin owner authority missing"))?;
                let module = entry
                    .module
                    .to_str()
                    .ok_or_else(|| invalid("Non-UTF8 Cloud authority module"))?;
                let fields = MEMBERS
                    .iter()
                    .map(|(source, segments)| {
                        (
                            format!("{ROOT}.{source}"),
                            format!("{ROOT}.{}", segments.join(".")),
                        )
                    })
                    .collect::<Vec<_>>();
                if fields.iter().any(|(_, target)| !actor.contains(target)) {
                    return Err(invalid(
                        "Cloud text members lack the native event-origin owner",
                    ));
                }
                for (field, target) in
                    std::iter::once((ROOT.to_owned(), ROOT.to_owned())).chain(fields)
                {
                    let source_path = format!("class:{source_class}.{field}");
                    let resolved = resolve_source(source, &source_path).map_err(invalid)?;
                    let description = plan
                        .source_descriptions
                        .get(&field)
                        .ok_or_else(|| invalid("Cloud source description missing"))?;
                    let parent = field == ROOT;
                    let kind = if parent { "object" } else { "keyword" };
                    let role = if parent {
                        "event_origin_cloud"
                    } else {
                        "exact_text_member"
                    };
                    let mut context = json!({
                        "operation":"cloud_origin", "group_id":origin.id, "meaning":origin.meaning,
                        "role":role, "source_description":description, "routes":plan.routes,
                        "predicate":{"source_cardinality":"singleton","target_cardinality":"singleton",
                            "source_profile":"cloud","profile_field":"metadata.profiles",
                            "required_when_profile_declared":true,"required_member":"provider",
                            "owner":"event_origin","existing_owner":"exact_supplied_members_or_refused",
                            "unsupported_members":"retained_and_reported_unconverted","complete_source_conversion":false}
                    });
                    if !parent {
                        let authority = ecs
                            .field_provenance(&target, inputs)?
                            .filter(|authority| authority["type"] == kind)
                            .ok_or_else(|| invalid("Cloud native text field authority missing"))?;
                        context["ecs_reference"] = authority;
                    }
                    result.rows.push(json!({"id":first_id+result.rows.len(),"origin":"native_nickel","legacy_pin_status":"not_applicable_native","group":group,
                        "source":source_path,"canonical":resolved["canonical"],"source_resolution":resolved,
                        "target":target,"target_type":kind,"nickel_definitions":[module],"target_context":context,
                        "provenance":{"declaration":path,"identity":plan.identity,"qualification":"compiled_cloud_origin_projection"},
                        "in_scope":true,"path_verified":true,"diagnostics":[],"semantic_equivalence":"not_certified"}));
                }
            }
            result.groups.push(
                json!({"id":group,"path":path,"identity":&plan.identity,"declaration":declaration}),
            );
        }
    }
    // Native ECS references and derived extension placements are different authorities.
    // Load the metadata once even for a declaration containing only ordinary rules.
    if record_authorities.is_none()
        && result.rows.iter().any(|row| {
            row["target"]
                .as_str()
                .is_some_and(|path| path.contains(".ecspect."))
        })
    {
        record_authorities = Some(record_field_authorities(catalogue)?);
    }
    if let Some(authorities) = &record_authorities {
        attach_reuse_provenance(&mut result.rows, authorities, &ecs, inputs)?;
    }
    Ok(result)
}

fn anchored_branches(group: &AnchoredRecordGroup) -> Vec<RecordProjectionBranch> {
    let mut branches = Vec::new();
    for (field, singleton, reference) in std::iter::once((
        group.source_collection.as_str(),
        false,
        group.collection_reference.as_ref(),
    ))
    .chain(
        group
            .source_singleton
            .iter()
            .map(|s| (s.field.as_str(), true, Some(&s.reference))),
    ) {
        let source = format!("{}.{}", group.source_path, field);
        let target = group.target_path();
        branches.push(RecordProjectionBranch {
            field: source.clone(),
            target: target.clone(),
            role: "record_collection",
            predicate: if singleton {
                json!({"source_encoding":"object", "empty_collection":null})
            } else {
                json!({})
            },
        });
        if let Some(reference) = reference {
            branches.push(RecordProjectionBranch {
                field: source.clone(), target: format!("{}.{}", group.target_owner(), reference.field),
                role: "record_origin_reference",
                predicate: json!({"reference_binding":reference.binding,
                    "source_encoding":if singleton {"object"} else {"object_array"},
                    "target_encoding":if singleton {"canonical_pointer"} else {"ordered_canonical_pointers"},
                    "transformation":"reference_to_source_owned_occurrences",
                    "points_to":target,"empty_collection":if singleton {Value::Null} else {json!("preserved")}}),
            });
        }
        for member in &group.fields {
            branches.push(RecordProjectionBranch {
                field: format!("{source}.{}", member.source),
                target: format!("{target}.{}", member.target),
                role: "record_member",
                predicate: if matches!(member.source_encoding, crate::conversion::ObjectTextSourceEncoding::TextArray) {
                    json!({"source_encoding":"ordered_text_array", "target_encoding":"ordered_text_array",
                        "empty_collection":"preserved", "physical_order":"source_array_order", "equal_items":"preserved", "max_items":4096})
                } else { json!({}) },
            });
        }
        branches.extend(anchored_integer_branches(
            &group.integers,
            &source,
            &target,
            false,
        ));
        for rule in &group.enumerations {
            let id = format!("{source}.{}", rule.source_field);
            let label = format!("{source}.{}", rule.source_label_field);
            branches.extend([
                RecordProjectionBranch { field: id.clone(), target: rule.target_path.clone(), role: "record_enum_known",
                    predicate: json!({"source_encoding":"exact_unsigned_integer","target_encoding":"scalar_text",
                        "transformation":"pinned_finite_mapping","in":rule.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>(),
                        "known_values":rule.known_values,"paired_label":label,"meaning":rule.meaning,
                        "caption_validation":"pinned_source_enum"}) },
                RecordProjectionBranch { field: id.clone(), target: rule.target_unmapped_path.clone(), role: "record_enum_unmapped",
                    predicate: json!({"source_encoding":"exact_unsigned_integer","target_encoding":"exact_reported_number",
                        "transformation":"retain_unmapped_code","in":rule.unmapped_codes().collect::<Vec<_>>(),
                        "paired_label":label,"meaning":rule.meaning,"require_other_label":rule.require_other_label,
                        "caption_validation":"pinned_source_enum_or_source_specific_other"}) },
                RecordProjectionBranch { field: label, target: rule.target_label_path.clone(), role: "record_enum_label",
                    predicate: json!({"source_encoding":"scalar_text","target_encoding":"scalar_text",
                        "transformation":"no_text_rewriting","paired_id":id,"meaning":rule.meaning,
                        "caption_validation":"pinned_source_enum_or_source_specific_other",
                        "id_absent":"preserve_label_without_inference_subject_to_target_constraints"}) },
            ]);
        }
        for rule in &group.urls {
            let field = format!("{source}.{}", rule.source);
            branches.extend([
                RecordProjectionBranch {
                    field: field.clone(), target: "url.original".into(), role: "record_url_value",
                    predicate: json!({"lexical_validation":"none"}),
                },
                RecordProjectionBranch {
                    field, target: format!("{target}.{}", rule.reference), role: "record_url_reference",
                    predicate: json!({"lexical_validation":"none", "target_encoding":"canonical_pointer",
                        "transformation":"reference_to_literal_url_value", "reference_binding":rule.binding,
                        "points_to":"url.original"}),
                },
            ]);
        }
        anchored_linked_export::branches(
            &group.linked_records,
            (&group.source_record, &source),
            &target,
            &[],
            &mut branches,
        );
        anchored_child_export::branches(
            &group.children,
            &source,
            &target,
            &[],
            false,
            &mut branches,
        );
    }
    // Append linked rows after the existing anchored projections for this group.
    branches.sort_by_key(|branch| branch.role.starts_with("record_linked_"));
    branches
}

fn anchored_integer_branches(
    rules: &[crate::conversion::AnchoredRecordInteger],
    source: &str,
    target: &str,
    child: bool,
) -> Vec<RecordProjectionBranch> {
    let mut branches = Vec::new();
    for rule in rules {
        let field = format!("{source}.{}", rule.source);
        let numeric = format!("{target}.{}", rule.target);
        let mut base = json!({"source_encoding":"exact_signed_integer","fraction":"refused","unit_conversion":"none",
                "source_domain":if rule.has_integer_t_source(){"unbounded_integer"}else{"signed_64_bit"}});
        if let Some(decimal) = &rule.decimal {
            base["representations"] = json!("exclusive_numeric_or_decimal");
            base["max_decimal_bytes"] = json!(decimal.max_bytes);
        } else {
            base["out_of_range"] = json!("refused");
        }
        if rule.port_t {
            base["source_domain"] = json!("pinned_port_t");
            base["source_minimum"] = json!(0);
            base["source_maximum"] = json!(65535);
        }
        if rule.nonnegative {
            base["source_minimum"] = json!(0);
        }
        if !rule.enum_codes.is_empty() {
            base["source_domain"] = json!("pinned_enumeration_codes");
            base["allowed_codes"] = json!(rule.enum_codes);
            base["unknown_source_value"] = json!("atomic_refusal");
        }
        let mut number = base.clone();
        number["target_encoding"] = json!("exact_reported_number");
        number["transformation"] = json!("identity");
        number["when"] = if rule.enum_codes.is_empty() {
            json!("fits_signed_64_bit")
        } else {
            json!("is_pinned_enumeration_code")
        };
        number["minimum"] = json!(if rule.port_t || rule.nonnegative {
            0
        } else {
            i64::MIN
        });
        number["maximum"] = json!(if rule.port_t {
            i64::from(u16::MAX)
        } else {
            i64::MAX
        });
        if let Some(decimal) = &rule.decimal {
            number["alternative_must_be_absent"] = json!(format!("{target}.{}", decimal.target));
        }
        branches.push(RecordProjectionBranch {
            field: field.clone(),
            target: numeric.clone(),
            role: if child {
                "record_child_integer_numeric"
            } else {
                "record_integer_numeric"
            },
            predicate: number,
        });
        if let Some(decimal) = &rule.decimal {
            base["target_encoding"] = json!("canonical_decimal_text");
            base["transformation"] = json!("exact_integer_to_decimal_text");
            base["when"] = json!("outside_signed_64_bit");
            base["alternative_must_be_absent"] = json!(numeric);
            branches.push(RecordProjectionBranch {
                field,
                target: format!("{target}.{}", decimal.target),
                role: if child {
                    "record_child_integer_decimal"
                } else {
                    "record_integer_decimal"
                },
                predicate: base,
            });
        }
    }
    branches
}

fn anchored_metadata(
    group: &AnchoredRecordGroup,
    branch: &RecordProjectionBranch,
    attribute: &Value,
    source: &Value,
) -> Result<Value, Error> {
    let collection = anchored_child_export::is_collection(branch.role);
    let parent = &source["objects"][&group.source_object];
    let record = &source["objects"][&group.source_record];
    let attributes = record["attributes"]
        .as_object()
        .ok_or_else(|| invalid("anchored source record attributes missing"))?;
    let required: Vec<_> = attributes
        .iter()
        .filter(|(_, a)| a["requirement"] == "required")
        .map(|(name, _)| name)
        .collect();
    let mut predicate = json!({
        "field":branch.field,
        "role":branch.role,
        "declared_source_type":attribute["type"],"source_array":attribute["is_array"]==true,
        "required_when_parent_present":attribute["requirement"]=="required",
        "missing":"absent_unless_required","null":"refused",
        "source_encoding":if collection {"object_array"} else {"scalar_text"},
        "target_encoding":if collection {"object_array"} else {"scalar_text"},
        "empty_collection":if collection {json!("preserved")} else {Value::Null},
        "transformation":"no_text_rewriting"
    });
    let mut metadata = json!({
        "operation":"anchored_records","meaning":group.meaning,"group_id":group.id,
        "source_parent":group.source_path,"source_object":group.source_object,
        "source_collection":group.source_collection,"source_record":group.source_record,
        "anchor":group.anchor,"source_identity":group.source_identity,"identity_link":group.identity_link,
        "identity":"equal_nonblank_text_in_original_context_when_source_present",
        "target_collection":group.target_path(),"members":group.fields,
        "physical_order":"source_array_order","equal_records":"preserved",
        "other_owners":"unchanged","existing_target":"exact_array_or_refused","missing_target":"insert",
        "source_absent_existing_target":"refused_on_binding_eligible_owners",
        "source_absent":"skipped_without_identity_claim_when_managed_target_absent",
        "binding_applicability":"source_and_target_in_original_context",
        "source_parent_constraints":parent.get("constraints"),"source_record_constraints":record.get("constraints"),
        "required_record_members":required,
        "source_validation":"selected_parent_presence_and_record_text_members",
        "max_records":4096,"variable_data_budget_bytes":1048576,"atomic_refusal":true,
        "complete_source_conversion":false,"other_source_members":"retained_and_reported_unconverted",
        "target_validation":"complete_selected_native_plan_before_publication",
        "target_authority":if collection {"compiled_object_collection_and_member_metadata"} else {"current_member_metadata_and_compiled_plan"},

    });
    if let Some(context) = &group.original_context {
        metadata["original_context"] = json!(context);
        metadata["source_absent_existing_target"] = json!("refused_on_original_context_owner");
    }
    if group.collection_on_anchor {
        metadata["collection_on_anchor"] = json!(true);
        metadata["source_absent_existing_target"] = json!("refused_on_original_anchor");
    }
    if let Some(field) = &group.identity_owner_field {
        metadata["identity_owner_field"] = json!(field);
    }
    if let Some(extras) = branch.predicate.as_object() {
        for (key, value) in extras {
            if !matches!(
                key.as_str(),
                "child_ancestry" | "linked_ancestry" | "linked_identity"
            ) {
                predicate[key] = value.clone();
            }
        }
    }
    if group.source_singleton.is_some()
        || group.collection_reference.is_some()
        || !group.enumerations.is_empty()
    {
        metadata["source_singleton"] = serde_json::to_value(&group.source_singleton)?;
        metadata["collection_reference"] = serde_json::to_value(&group.collection_reference)?;
        metadata["record_enumerations"] = serde_json::to_value(&group.enumerations)?;
        metadata["record_limit_scope"] = json!("combined_singleton_and_list");
        metadata["source_validation"] =
            json!("selected_parent_presence_record_numeric_domains_and_mapped_members");
        metadata["existing_target"] = json!("exact_collection_and_origin_references_or_refused");
        metadata["origin_references"] = json!(
            "source_form_present_creates_exact_reference_absent_form_refuses_existing_reference"
        );
        let single = group.source_singleton.as_ref().filter(|single| {
            let prefix = format!("{}.{}", group.source_path, single.field);
            branch.field == prefix || branch.field.starts_with(&(prefix + "."))
        });
        metadata["source_form"] = json!(if single.is_some() {
            "singleton"
        } else {
            "list"
        });
        let field = single.map_or(group.source_collection.as_str(), |single| {
            single.field.as_str()
        });
        metadata["source_form_deprecated"] = parent["attributes"][field]
            .get("@deprecated")
            .cloned()
            .unwrap_or(Value::Null);
        if group.source_singleton.is_some() {
            metadata["physical_order"] = json!("singleton_then_source_array_order");
        }
        if branch.role.starts_with("record_enum_") {
            let id = branch.predicate["paired_id"]
                .as_str()
                .unwrap_or(&branch.field);
            let field = id
                .rsplit('.')
                .next()
                .ok_or_else(|| invalid("anchored enum source path missing"))?;
            metadata["source_enum"] = attributes
                .get(field)
                .and_then(|v| v.get("enum"))
                .ok_or_else(|| invalid("anchored enum source vocabulary missing"))?
                .clone();
        }
    }
    if !group.integers.is_empty() {
        metadata["record_integers"] = serde_json::to_value(&group.integers)?;
    }
    if branch.role == "record_member" {
        let member = group
            .fields
            .iter()
            .find(|f| format!("{}.{}", group.target_path(), f.target) == branch.target)
            .ok_or_else(|| invalid("anchored member declaration missing"))?;
        let parent_path = branch
            .field
            .strip_suffix(&format!(".{}", member.source))
            .ok_or_else(|| invalid("anchored member source path differs"))?;
        let source_owners = anchored_child_export::scalar_owners(
            source,
            &group.source_record,
            parent_path,
            &member.source,
        )?;
        if !source_owners.is_empty() {
            metadata["member_source_owners"] = json!(source_owners);
        }
    }
    if !group.urls.is_empty() {
        metadata["record_urls"] = serde_json::to_value(&group.urls)?;
        metadata["url_pool"] = json!({
            "path":"url", "field":"url.original", "missing":"create_array",
            "existing_array":"preserve_prefix_values_numeric_tokens_and_positions",
            "existing_scalar":"reuse_equal_or_refuse_relocation",
            "reuse":"first_equal_original_text_in_untagged_or_observed_original_url",
            "other_roles":"preserved_not_reused", "duplicates":"existing_preserved_new_values_reused",
            "new_role":{"field":"url.ecspect.context.role", "value":"observed_original_url", "origin":"conversion_constant"},
            "binding_applicability":"completed_candidate", "max_items":4096
        });
    }
    anchored_child_export::metadata(group, branch, source, &mut metadata)?;
    anchored_linked_export::metadata(branch, source, &mut metadata)?;
    metadata["source_predicate"] = predicate;
    Ok(metadata)
}

struct ValueGroupBranch<'a> {
    field: String,
    target: String,
    role: &'static str,
    member: &'a ReferenceValueMember,
}
fn value_group_branches(group: &ReferenceValueGroup) -> Vec<ValueGroupBranch<'_>> {
    group
        .members
        .iter()
        .flat_map(|member| {
            let source = format!("{}.{}", group.source_path, member.source);
            [
                ValueGroupBranch {
                    field: source.clone(),
                    target: format!(
                        "{}.{}",
                        group
                            .shared_pool
                            .as_ref()
                            .map_or(&group.identity_link.owner, |pool| &pool.owner),
                        member.target_field
                    ),
                    role: "value_carrier",
                    member,
                },
                ValueGroupBranch {
                    field: source,
                    target: format!("{}.{}", group.anchor, member.reference),
                    role: "role_reference",
                    member,
                },
            ]
        })
        .collect()
}
fn value_group_metadata(
    group: &ReferenceValueGroup,
    member: &ReferenceValueMember,
    attribute: &Value,
    role: &str,
) -> Value {
    let mut metadata = json!({
        "operation":"coordinated_reference_values","meaning":group.meaning,
        "group_id":group.id,"source_object":group.source_object,
        "anchor":group.anchor,"source_identity":group.source_identity,"identity_link":group.identity_link,
        "identity":"equal_nonblank_text_in_original_context","member":member,
        "joint_projection":"carrier_and_role_reference_required_for_reconstruction",
        "member_order":group.members.iter().map(|m|m.source.as_str()).collect::<Vec<_>>(),
        "memberships":group.memberships,
        "carrier_order":"declared_role_then_source_value","carrier_duplicates":"exact_text_deduplicated_within_one_owner_and_field",
        "role_order_and_duplicates":"preserved_by_references","other_owners":"unchanged",
        "existing_target":"exact_canonical_value_or_refused","missing_target":"insert",
        "source_absent_existing_target":"refused","source_validation":"selected_owner_presence_and_member_shapes",
        "binding_applicability":"source_and_target_in_original_context",
        "variable_data_budget_bytes":1048576,"complete_source_conversion":false,
        "other_source_members":"retained_and_reported_unconverted",
        "target_validation":"complete_selected_native_plan_before_publication",
        "source_predicate":{
            "field":format!("{}.{}",group.source_path,member.source),"role":role,
            "declared_source_type":attribute["type"],"source_array":attribute["is_array"]==true,
            "source_encoding":member.source_encoding,"carrier_encoding":member.target_encoding,
            "reference_encoding":member.source_encoding,
            "required_when_parent_present":attribute["requirement"]=="required",
            "missing":"absent_unless_required","null":"refused","empty_collection":"preserved",
            "transformation":"no_text_rewriting_or_mailbox_parsing"
        }
    });
    if let Some(pool) = &group.shared_pool {
        metadata["shared_pool"] = json!(pool);
        metadata["identity"] = json!("equal_nonblank_text_in_original_context_when_source_present");
        metadata["carrier_order"] = json!("existing_prefix_then_new_source_values");
        metadata["carrier_duplicates"] =
            json!("existing_positions_preserved_new_exact_text_reused");
        metadata["existing_target"] =
            json!("pool_prefix_preserved_role_references_exact_or_refused");
        metadata["source_absent_existing_target"] = json!("pool_preserved_role_reference_refused");
        metadata["source_predicate"]["transformation"] = json!("no_ip_text_rewriting");
        metadata["shared_owner_selection"] =
            json!("exactly_one_binding_admitted_original_occurrence");
        metadata["all_members_absent"] = json!("skipped_without_identity_or_pool_owner_claim");
    }
    metadata
}

#[cfg(test)]
mod reference_value_tests {
    use super::*;
    #[test]
    fn eleven_roles_export_joint_carriers_and_references_without_identity_credit()
    -> Result<(), Error> {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-addresses/declaration.json"
        ))?;
        let group: ReferenceValueGroup =
            serde_json::from_value(fixture["reference_value_groups"][0].clone())?;
        let expected = [
            ("from", "from.address", "from_ref"),
            ("from_list", "from.address", "from_list_refs"),
            ("to", "to.address", "to_refs"),
            ("cc", "cc.address", "cc_refs"),
            ("bcc", "bcc.address", "bcc_refs"),
            ("reply_to", "reply_to.address", "reply_to_ref"),
            ("reply_to_list", "reply_to.address", "reply_to_list_refs"),
            ("sender", "sender.address", "sender_ref"),
            ("delivered_to", "to.address", "delivered_to_ref"),
            ("delivered_to_list", "to.address", "delivered_to_list_refs"),
            ("smtp_to", "to.address", "smtp_to_refs"),
        ];
        let branches = value_group_branches(&group);
        assert_eq!(branches.len(), 22);
        for (pair, (source, carrier, reference)) in branches.as_chunks::<2>().0.iter().zip(expected)
        {
            assert_eq!(pair[0].field, format!("email.{source}"));
            assert_eq!(pair[1].field, pair[0].field);
            assert_eq!(pair[0].target, format!("email.{carrier}"));
            assert_eq!(
                pair[1].target,
                format!("ecspect.target.email_source.{reference}")
            );
            assert_eq!(pair[0].role, "value_carrier");
            assert_eq!(pair[1].role, "role_reference");
        }
        let metadata = value_group_metadata(
            &group,
            &group.members[0],
            &json!({"type":"email_t","requirement":"optional"}),
            "role_reference",
        );
        assert_eq!(metadata["complete_source_conversion"], false);
        assert_eq!(metadata["member"]["binding"], "email_source_from");
        assert_eq!(metadata["source_predicate"]["source_array"], false);
        assert_eq!(metadata["source_predicate"]["carrier_encoding"], "array");
        assert_eq!(metadata["source_predicate"]["reference_encoding"], "scalar");
        let mut reordered: ReferenceValueGroup =
            serde_json::from_value(fixture["reference_value_groups"][0].clone())?;
        reordered.members.swap(0, 1);
        assert_ne!(
            metadata["member_order"],
            value_group_metadata(
                &reordered,
                &reordered.members[0],
                &json!({}),
                "role_reference"
            )["member_order"]
        );
        Ok(())
    }
    #[test]
    fn shared_pool_csv_uses_carrier_owner_and_describes_preservation() -> Result<(), Error> {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-originating-ip/declaration.json"
        ))?;
        let group: ReferenceValueGroup =
            serde_json::from_value(fixture["reference_value_groups"][0].clone())?;
        let rows = value_group_branches(&group);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].target, "related.ip");
        assert_eq!(rows[0].field, "email.x_originating_ip");
        assert_eq!(rows[0].role, "value_carrier");
        assert_eq!(
            rows[1].target,
            "ecspect.target.email_source.x_originating_ip_refs"
        );
        let metadata = value_group_metadata(
            &group,
            rows[0].member,
            &json!({"type":"ip_t","is_array":true,"requirement":"optional"}),
            rows[0].role,
        );
        assert_eq!(
            metadata["shared_pool"],
            json!({"owner":"related","kind":"native_ip"})
        );
        assert_eq!(
            metadata["carrier_duplicates"],
            "existing_positions_preserved_new_exact_text_reused"
        );
        assert_eq!(
            metadata["existing_target"],
            "pool_prefix_preserved_role_references_exact_or_refused"
        );
        Ok(())
    }
}

struct RecordProjectionBranch {
    field: String,
    target: String,
    role: &'static str,
    predicate: Value,
}
fn singleton_branches(
    child: &crate::conversion::RecordSingleton,
    parent: &crate::conversion::RecordParent,
    source_parent: &str,
) -> Vec<RecordProjectionBranch> {
    let source = format!("{source_parent}.{}", child.source_field);
    let mut branches = vec![
        RecordProjectionBranch {
            field: source.clone(),
            target: child.target_owner.clone(),
            role: "singleton_occurrence",
            predicate: json!({"target_cardinality":"array_occurrence"}),
        },
        RecordProjectionBranch {
            field: source.clone(),
            target: format!("{}.{}", parent.target_owner, child.reference),
            role: "generated_singleton_reference",
            predicate: json!({"target_cardinality":"scalar",
                "generation":"canonical_pointer_to_new_occurrence","points_to":"source_owned_singleton"}),
        },
    ];
    for field in &child.fields {
        branches.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{}.{}", child.target_owner, field.target),
            role: "singleton_field_projection",
            predicate: json!({"source_encoding":field.source_encoding,
                "target_encoding":"scalar_text"}),
        });
    }
    for rule in &child.enumerations {
        let id_path = format!("{source}.{}", rule.source_field);
        let label_path = format!("{source}.{}", rule.source_label_field);
        branches.extend([
            RecordProjectionBranch { field: id_path.clone(), target: rule.target_path.clone(),
                role: "singleton_enum_known", predicate: json!({
                    "in":rule.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>(),
                    "known_values":rule.known_values,"paired_label":label_path,
                    "caption_validation":"pinned_source_enum","meaning":rule.meaning}) },
            RecordProjectionBranch { field: id_path.clone(), target: rule.target_unmapped_path.clone(),
                role: "singleton_enum_unmapped", predicate: json!({
                    "in":rule.unmapped_codes().collect::<Vec<_>>(),"encoding":"exact_reported_number",
                    "paired_label":label_path,"require_other_label":rule.require_other_label,"meaning":rule.meaning}) },
            RecordProjectionBranch { field: label_path, target: rule.target_label_path.clone(),
                role: "singleton_enum_label", predicate: json!({"present":true,"transformation":"none",
                    "paired_id":id_path,"caption_validation":"pinned_source_enum_or_source_specific_other",
                    "meaning":rule.meaning}) },
        ]);
    }
    branches
}

struct RecordFieldAuthority {
    kind: String,
    ecs_reuse: Option<String>,
    definitions: BTreeSet<String>,
}
// Load current object metadata once only when a source-owned binding needs it.
// Field authority is explicit; never derive a definition ID from a lexical path.
fn record_field_authorities(
    catalogue: &Catalogue,
) -> Result<std::collections::BTreeMap<String, RecordFieldAuthority>, Error> {
    let mut result = std::collections::BTreeMap::<String, RecordFieldAuthority>::new();
    let guard = crate::compatibility::Compatibility::load()?;
    for entry in catalogue.entries().filter(|entry| {
        matches!(
            entry.kind,
            crate::catalogue::Kind::NativeObject | crate::catalogue::Kind::ExtensionObject
        )
    }) {
        let object = match catalogue.typed_definition(&entry.id)? {
            crate::model::Definition::NativeObject(object)
            | crate::model::Definition::ExtensionObject(object) => object,
            _ => {
                return Err(invalid(
                    "source-owned authority requires an object definition",
                ));
            }
        };
        let module = entry
            .module
            .to_str()
            .ok_or_else(|| invalid("non-UTF8 source-owned authority module"))?;
        insert_record_field_authorities(&mut result, &object, module, &guard)?;
    }
    Ok(result)
}
fn insert_record_field_authorities(
    result: &mut std::collections::BTreeMap<String, RecordFieldAuthority>,
    object: &crate::model::definitions::ObjectDef,
    module: &str,
    guard: &crate::compatibility::Compatibility,
) -> Result<(), Error> {
    for field in &object.fields {
        guard.explicit_reuse(object, field).map_err(invalid)?;
        if field.deprecated {
            continue;
        }
        let authority = result
            .entry(field.path.clone())
            .or_insert_with(|| RecordFieldAuthority {
                kind: field.kind.clone(),
                ecs_reuse: field.ecs_reuse.clone(),
                definitions: BTreeSet::new(),
            });
        if authority.kind != field.kind || authority.ecs_reuse != field.ecs_reuse {
            return Err(invalid(
                "conflicting field types or ECS origins in source-owned authority",
            ));
        }
        authority.definitions.insert(module.to_owned());
    }
    Ok(())
}

fn attach_reuse_provenance(
    rows: &mut [Value],
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(), Error> {
    for row in rows {
        let target = row["target"]
            .as_str()
            .ok_or_else(|| invalid("missing exported target path"))?;
        let authority = authorities.get(target);
        let source = authority.and_then(|a| a.ecs_reuse.as_deref());
        let Some(source) = source else {
            if row.pointer("/target_context/ecs_reuse").is_some() {
                return Err(invalid("unsubstantiated ECS reuse export provenance"));
            }
            continue;
        };
        if authority.is_none_or(|a| row["target_type"].as_str() != Some(a.kind.as_str())) {
            return Err(invalid(
                "exported ECS-derived type differs from its admitted authority",
            ));
        }
        let source = ecs
            .field_provenance(source, inputs)?
            .ok_or_else(|| invalid("missing native ECS reuse source"))?;
        let expected = json!({"placement":"ecspect_extension","target":target,"source":source});
        let context = row
            .get_mut("target_context")
            .and_then(Value::as_object_mut)
            .ok_or_else(|| invalid("missing ECS-derived target context"))?;
        if context.contains_key("ecs_reference")
            || context
                .get("ecs_reuse")
                .is_some_and(|value| value != &expected)
        {
            return Err(invalid(
                "conflicting native or derived ECS export provenance",
            ));
        }
        context.insert("ecs_reuse".into(), expected);
    }
    Ok(())
}

fn observation_endpoint_authority(
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
) -> Result<(String, Vec<String>), Error> {
    let target = crate::conversion::PeerRecordGroup::OBSERVATION_TARGET;
    let definitions = &authorities
        .get(&format!("{target}.ip"))
        .ok_or_else(|| invalid("third-party endpoint IP authority missing"))?
        .definitions;
    for (leaf, kind) in [("ip", "ip"), ("hostname", "keyword"), ("port", "long")] {
        let authority = authorities
            .get(&format!("{target}.{leaf}"))
            .ok_or_else(|| invalid("third-party endpoint member authority missing"))?;
        if authority.kind != kind || &authority.definitions != definitions {
            return Err(invalid(
                "third-party endpoint members lack a common typed owner",
            ));
        }
    }
    Ok(("object".into(), definitions.iter().cloned().collect()))
}

fn record_field_authority(
    path: &str,
    authorities: &std::collections::BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(String, Vec<String>), Error> {
    if let Some(authority) = authorities.get(path) {
        return Ok((
            authority.kind.clone(),
            authority.definitions.iter().cloned().collect(),
        ));
    }
    if ecs.field_provenance(path, inputs)?.is_some() {
        let kind = ecs
            .field_type(path)
            .ok_or_else(|| invalid("missing ECS field type"))?;
        return Ok((kind.to_owned(), Vec::new()));
    }
    Err(invalid(format!(
        "source-owned target {path} has no current metadata authority"
    )))
}
fn resolved_attribute<'a>(source: &'a Value, resolved: &Value) -> Result<&'a Value, Error> {
    let canonical = resolved["canonical"]
        .as_str()
        .ok_or_else(|| invalid("source canonical missing"))?;
    let (namespace, tail) = canonical
        .split_once('.')
        .ok_or_else(|| invalid("source namespace missing"))?;
    let (owner, field) = tail
        .split_once(".attributes.")
        .ok_or_else(|| invalid("source member missing"))?;
    source[namespace][owner]["attributes"]
        .get(field)
        .ok_or_else(|| invalid("source-owned attribute missing"))
}

fn field_authority(
    rule: &Rule,
    target: &str,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<Option<Value>, Error> {
    Ok(
        if matches!(rule, Rule::PairedEnumeration(r) if r.target_path == target)
            || matches!(rule, Rule::DnsResponseCode(r) if r.target_path == target)
            || matches!(rule, Rule::RawDataFingerprint(r) if r.target_path == target)
            || matches!(rule, Rule::ObjectPairedEnumeration(r) if r.target_path == target)
            || matches!(rule, Rule::SingletonUidPair(r) if r.raw_carrier().is_some() && r.target_path == target)
            || matches!(
                rule,
                Rule::PairedTimestampMillis(_)
                    | Rule::PairedIntegerEnumeration(_)
                    | Rule::DurationMillisToNanos(_)
                    | Rule::TimezoneOffsetMinutes(_)
                    | Rule::ObjectText(_)
                    | Rule::ObjectPairedTimestampMillis(_)
                    | Rule::ObjectPreservedTimestampPair(_)
                    | Rule::ObjectGeographic(_)
                    | Rule::SingletonGeographic(_)
                    | Rule::IdentityString(_)
                    | Rule::LowercaseString(_)
                    | Rule::GuardedSignedInteger(_)
            )
        {
            ecs.field_provenance(target, inputs)?
        } else {
            None
        },
    )
}

type EnumBranch<'a> = (&'a str, &'a str, &'static str, Option<Value>);
fn scalar_text_branches(
    r: &crate::conversion::StringRule,
    required: bool,
    lowercase: bool,
) -> Vec<EnumBranch<'_>> {
    let mut predicate = json!({"field":r.source_field,"type":"string","missing":"absent_unless_required",
        "required":required,"null":"refused","empty":"preserved","transformation":"none","target_equivalence":"exact_text"});
    if r.source_array {
        predicate["type"] = json!("string_array");
        predicate["source_encoding"] = json!("ordered_text_array");
        predicate["target_encoding"] = json!("ordered_text_array");
        predicate["target_equivalence"] = json!("ordered_exact_text");
    }
    if lowercase {
        predicate["transformation"] = json!("unicode_default_lowercase");
        predicate["target_equivalence"] = json!("exact_lowercase_result");
        predicate["trim"] = json!(false);
        predicate["case_folding"] = json!(false);
        predicate["reversible"] = json!(false);
        predicate["expansion"] = json!("bounded_before_allocation");
        predicate["unicode_tables"] = json!("pinned_rust_toolchain");
    }
    vec![(
        r.source_field.as_str(),
        r.target_path.as_str(),
        r.target_kind.as_str(),
        Some(predicate),
    )]
}

fn object_enum_branches<'a>(
    r: &'a crate::conversion::ObjectEnumerationRule,
    pair_paths: &'a [String; 2],
    attrs: &Value,
) -> Vec<EnumBranch<'a>> {
    vec![
        (
            pair_paths[0].as_str(),
            r.target_path.as_str(),
            "keyword",
            Some(
                json!({"field":pair_paths[0],"in":r.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>(),"known_values":r.known_values}),
            ),
        ),
        (
            pair_paths[0].as_str(),
            r.target_unmapped_path.as_str(),
            "long",
            Some(
                json!({"field":pair_paths[0],"in":r.scalar_spec().unmapped_codes().collect::<Vec<_>>(),"encoding":"exact_reported_number"}),
            ),
        ),
        (
            pair_paths[1].as_str(),
            r.target_label_path.as_str(),
            "keyword",
            Some(
                json!({"field":pair_paths[1],"present":true,"required_when_parent_present":attrs[&r.source_label_field]["requirement"]=="required","transformation":"none"}),
            ),
        ),
    ]
}

fn scalar_enum_branches(
    r: &crate::conversion::EnumerationRule,
    required_source_id: bool,
) -> Vec<EnumBranch<'_>> {
    let mut primary_predicate = json!({"field":r.source_field,"in":r.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>()});
    if r.native_detail.is_some() {
        primary_predicate["otherwise"] = json!("preserve_context");
    }
    let mut branches = vec![
        (
            r.source_field.as_str(),
            r.target_path.as_str(),
            "keyword",
            Some(primary_predicate),
        ),
        (
            r.source_field.as_str(),
            r.target_unmapped_path.as_str(),
            "long",
            Some(json!({"field":r.source_field,"in":r.unmapped_codes().collect::<Vec<_>>()})),
        ),
        (
            r.source_label_field.as_str(),
            r.target_label_path.as_str(),
            r.label_kind(),
            Some(
                json!({"field":r.source_label_field,"present":true,"paired_id":r.source_field,"missing_id":if required_source_id {"refused"} else {"label_only"}}),
            ),
        ),
    ];
    if let Some(detail) = &r.native_detail {
        branches.push((r.source_field.as_str(), detail.target_path.as_str(), "keyword",
                            Some(json!({"field":r.source_field,"in":detail.known_values.iter().map(|v|v.source_id).collect::<Vec<_>>()}))));
    }
    branches
}

#[cfg(test)]
#[path = "native_text_authority_tests.rs"]
mod text_authority_tests;

#[cfg(test)]
#[path = "native_scalar_text_authority_tests.rs"]
mod scalar_text_authority_tests;

fn read_declaration(
    root: &Path,
    inputs: &crate::snapshot::Snapshot,
    path: &str,
) -> Result<Value, Error> {
    let captured = crate::packages::files::read(&root.join(path), 256 * 1024)?;
    crate::packages::registry_sources::decode(root, inputs, path, &captured)
}

#[cfg(test)]
#[path = "native_declaration_tests.rs"]
mod declaration_tests;

#[cfg(test)]
#[path = "native_enum_predicate_tests.rs"]
mod enum_predicate_tests;

fn object_text_projection(
    r: &crate::conversion::ObjectTextRule,
    attr: &Value,
    occurrence_path: &str,
) -> (&'static str, Value) {
    let mut condition = json!({
        "field":occurrence_path,"source_object":r.source_object,"type":"string",
        "declared_source_type":attr["type"],
        "required_when_parent_present":attr["requirement"] == "required",
        "missing":"absent_unless_required","null":"refused","empty":"preserved",
        "transformation":r.target_encoding,"target_equivalence":"exact_encoded_text",
        "association_id":r.association_id,"witnesses":r.witnesses,
        "target_wrapper_per_source":r.target_wrapper_per_source,
        "parent_conversion":"partial","association":"explicit_exhaustive_bijection",
        "source_validation":"selected_path_presence_and_text_shape_only"
    });
    match r.source_encoding {
        crate::conversion::ObjectTextSourceEncoding::Text => {}
        crate::conversion::ObjectTextSourceEncoding::TextArray => {
            condition["type"] = json!("string_array");
            condition["element_type"] = json!("string");
            condition["source_encoding"] = json!(r.source_encoding);
            condition["target_equivalence"] = json!("exact_ordered_text_array");
            condition["order"] = json!("preserved");
            condition["duplicates"] = json!("preserved");
            condition["empty_collection"] = json!("preserved");
            condition["source_validation"] =
                json!("selected_path_presence_and_text_array_shape_only");
        }
        crate::conversion::ObjectTextSourceEncoding::IntegerDecimal { .. } => {
            condition["type"] = json!("integer");
            condition["source_encoding"] = json!(r.source_encoding);
            condition["empty"] = json!("not_applicable");
            condition["target_equivalence"] = json!("canonical_signed_decimal_text");
            condition["source_validation"] = json!("selected_path_presence_and_integer_shape_only");
        }
        crate::conversion::ObjectTextSourceEncoding::JsonValue { object_only, .. } => {
            condition["type"] = json!(if object_only {
                "json_object"
            } else {
                "json_value"
            });
            condition["source_encoding"] = json!(r.source_encoding);
            condition["null"] = json!(if object_only {
                "refused"
            } else {
                "preserved_as_json_null"
            });
            condition["encoding"] = json!("compact_json_with_exact_numbers");
            condition["target_equivalence"] = json!(if object_only {
                "exact_json_object"
            } else {
                "exact_json_value"
            });
            condition["object_keys"] = json!("opaque");
            condition["duplicate_keys"] = json!("refused");
            condition["output_limit"] = json!("refused_without_truncation");
            condition["source_validation"] = json!(if object_only {
                "selected_path_presence_and_json_object_shape_only"
            } else {
                "selected_path_presence_and_json_value_shape_only"
            });
        }
    }
    if matches!(
        r.source_encoding,
        crate::conversion::ObjectTextSourceEncoding::TextArray
    ) && r.reference_route.is_none()
    {
        condition["source_validation"] = json!(
            "selected_owner_presence_and_text_array_shape_with_nonblank_independent_witnesses"
        );
        condition["source_selection"] = json!({"when_field_present":r.source_value_field,"absent_owners":"excluded_and_reported","null":"present_then_refused"});
        condition["empty"] = json!("subject_to_native_target_constraints");
        condition["lexical_value_validation"] = json!("selected_native_target");
    }
    if let Some(member) = &r.source_array_member {
        condition["source_array_member"] = json!({"field":member,"supplied_shape":"scalar_text","when_both_present":"exact_decoded_text_membership","array_absent":"companion_shape_still_checked","missing_companion":"source_requirement_applies"});
    }
    if let Some(scope) = &r.target_scope {
        condition["target_scope"] = json!(scope);
        condition["association"] = json!("explicit_exhaustive_bijection_within_target_scope");
    }
    if let Some(parent) = &r.target_parent_reference {
        condition["target_parent_reference"] = json!(parent);
        condition["parent_reference_order"] = json!("source_record_order_under_explicit_pairs");
        condition["association"] = json!("explicit_exhaustive_bijection_with_parent_reference");
    }

    if let Some(route) = &r.reference_route {
        condition["reference_route"] = json!(route);
        condition["association"] = json!("explicit_source_anchor_with_native_references");
        if let Some(reference) = &route.anchor_reference {
            condition["anchor_reference"] = json!(reference);
            condition["anchor_selection"] =
                json!("same_canonical_owner_as_original_context_reference");
        }
        if route.links.is_empty() {
            condition["source_validation"] =
                json!("selected_owner_presence_and_leaf_shape_with_all_identity_alternatives");
            condition["identity_presence"] = json!("all_declared_source_presence_alternatives");
            if !route.forbidden_source_fields.is_empty() {
                condition["source_validation"] =
                    json!("selected_owner_presence_leaf_shape_and_explicit_identity_refusals");
                condition["identity_presence"] = json!("all_admitted_source_presence_alternatives");
                condition["forbidden_source_fields"] = json!({
                    "fields": route.forbidden_source_fields,
                    "scope": "same_selected_source_occurrence",
                    "present_including_null": "refused", "absent": "allowed"
                });
            }
            if route.source_identity
                == crate::conversion::ReferenceSourceIdentity::SelectedObjectWithPresence
            {
                condition["source_validation"] = json!(if matches!(
                    r.source_encoding,
                    crate::conversion::ObjectTextSourceEncoding::TextArray
                ) {
                    "selected_owner_presence_and_text_array_shape_with_independent_witnesses"
                } else {
                    "selected_owner_presence_and_text_shape_with_independent_witnesses"
                });
                condition["identity_presence"] = json!("at_least_one_nonblank_declared_witness");
                condition["presence_is_identity"] = json!(false);
                condition["source_presence_scope"] =
                    json!("required_and_presence_constraint_members_only");
                condition["source_text_alias_validation"] = json!("shape_only_not_lexical");
            }
            condition["projection_owner"] = json!("supplied_singleton_anchor");
        } else if matches!(
            route.source_identity,
            crate::conversion::ReferenceSourceIdentity::SelectedObject
                | crate::conversion::ReferenceSourceIdentity::SelectedChildObject
        ) {
            condition["source_validation"] = json!(if matches!(
                r.source_encoding,
                crate::conversion::ObjectTextSourceEncoding::JsonValue { .. }
            ) {
                "selected_object_json_value_shape_and_explicit_independent_witnesses_only"
            } else {
                "selected_object_text_shape_and_explicit_independent_witnesses_only"
            });
            condition["identity_presence"] = json!("at_least_one_nonblank_declared_witness");
        } else {
            condition["source_validation"] = json!(if matches!(
                r.source_encoding,
                crate::conversion::ObjectTextSourceEncoding::JsonValue { .. }
            ) {
                "selected_parent_presence_and_json_value_shape_with_all_supplied_identity_alternatives"
            } else {
                "selected_parent_presence_and_text_shape_with_all_supplied_identity_alternatives"
            });
            condition["identity_presence"] = json!("at_least_one_declared_alternative");
        }
        let child = route.source_identity
            == crate::conversion::ReferenceSourceIdentity::SelectedChildObject;
        if child {
            condition["identity_source_scope"] = json!("same_selected_child_object");
        }
        if !route.source_text_agreements.is_empty() {
            condition["source_text_agreements"] = json!({
                "pairs":route.source_text_agreements,
                "comparison":"exact_decoded_text_when_both_present",
                "scope":if child {"source_parent_of_selected_child"} else {"same_selected_source_occurrence"},
                "missing":"allowed", "null_or_wrong_shape":"refused"
            });
            condition["source_validation"] = json!(
                "selected_source_shape_and_independent_identity_with_declared_text_agreements"
            );
        }
        condition["identity_match"] = json!("all_supplied_source_alternatives");
        condition["reference_resolution"] = json!("canonical_declared_native_owners_and_roles");
        condition["unrelated_target_occurrences"] = json!("preserved");
        condition["shared_target"] = json!(if matches!(
            r.source_encoding,
            crate::conversion::ObjectTextSourceEncoding::JsonValue { .. }
        ) {
            "same_json_value_or_refused"
        } else if matches!(
            r.source_encoding,
            crate::conversion::ObjectTextSourceEncoding::TextArray
        ) {
            "same_ordered_text_array_or_refused"
        } else {
            "same_text_or_refused"
        });
    }
    (r.target_kind.as_str(), condition)
}

#[cfg(test)]
#[path = "sso_export_predicate_tests.rs"]
mod sso_export_predicate_tests;

#[cfg(test)]
#[path = "guarded_integer_authority_tests.rs"]
mod guarded_integer_authority_tests;

fn geographic_branches<'a>(
    r: &'a crate::conversion::ObjectGeographicRule,
    paths: &'a [String; 3],
    attrs: &Value,
) -> Vec<EnumBranch<'a>> {
    geographic_branches_for(
        &r.source_object,
        [
            &r.target_path,
            &r.target_latitude_path,
            &r.target_longitude_path,
        ],
        paths,
        attrs,
        json!({"association_id":r.association_id,"association":"explicit_occurrences_and_independent_owner_witnesses","witnesses":r.witnesses}),
    )
}
fn geographic_branches_for<'a>(
    object: &str,
    targets: [&'a str; 3],
    paths: &'a [String; 3],
    attrs: &Value,
    association: Value,
) -> Vec<EnumBranch<'a>> {
    [
        (0, targets[0], "geo_point", "reported_legacy_pair"),
        (1, targets[0], "geo_point", "complete_pair_latitude"),
        (2, targets[0], "geo_point", "complete_pair_longitude"),
        (1, targets[1], "keyword", "isolated_latitude"),
        (2, targets[2], "keyword", "isolated_longitude"),
    ].into_iter().map(|(index, target, kind, branch)| {
        let member = ["coordinates", "lat", "long"][index];
        let mut condition = json!({
            "field":paths[index], "source_object":object,
            "declared_source_type":attrs[member]["type"], "deprecated":attrs[member].get("@deprecated"),
            "type":"geographic_coordinates", "branch":branch,
            "coordinates_source":paths[0], "latitude_source":paths[1], "longitude_source":paths[2],
            "source_validation":"selected_coordinate_facts_not_complete_OCSF_conformance",
            "source_pair_order":["longitude","latitude"], "source_pair_length":2,
            "latitude_bounds":[-90,90], "longitude_bounds":[-180,180],
            "numeric_comparison":"exact_decimal_without_binary_float",
            "complete_point":"legacy_pair_or_both_modern_axes",
            "incomplete_point":"only_the_reported_axis_as_original_number_token_text",
            "partial_text_max_bytes":32766, "redundant_source_disagreement":"refused",
            "null":"refused", "missing":"absent", "target_alternatives":"exclusive_point_or_partial_axes",
            "target_point_equivalence":"exact_two_axis_array_lat_lon_or_GeoJSON_Point",
            "geohash_and_three_axis_equivalence":"not_inferred",
            "atomic":true, "parent_conversion":"partial",
            "final_native_target_validation":"required"
        });
        if let (Some(out), Some(metadata)) = (condition.as_object_mut(), association.as_object()) {
            out.extend(metadata.iter().map(|(key, value)| (key.clone(), value.clone())));
        }
        (paths[index].as_str(), target, kind, Some(condition))
    }).collect()
}

#[cfg(test)]
#[path = "query_export_predicate_tests.rs"]
mod query_export_predicate_tests;

#[cfg(test)]
#[path = "scalar_text_export_tests.rs"]
mod scalar_text_export_tests;

#[cfg(test)]
#[path = "record_time_export_tests.rs"]
mod record_time_export_tests;

#[cfg(test)]
#[path = "anchored_record_export_tests.rs"]
mod anchored_record_export_tests;

#[cfg(test)]
#[path = "ticket_export_tests.rs"]
mod ticket_export_tests;

#[cfg(test)]
#[path = "packet_csv_tests.rs"]
mod packet_csv_tests;
