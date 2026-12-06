//! Detailed branches of prepared linked singleton and array construction.
use super::*;
use crate::conversion::{
    AnchoredLinkedIdentity, AnchoredLinkedRecord, AnchoredRecordUrl, IdentityRepresentation,
    ObjectTextSourceEncoding,
};
use std::collections::BTreeMap;

pub(super) fn branches(
    records: &[AnchoredLinkedRecord],
    source_parent: (&str, &str),
    target_owner: &str,
    child_ancestry: &[Value],
    output: &mut Vec<RecordProjectionBranch>,
) {
    for record in records {
        record_branches(
            record,
            source_parent,
            target_owner,
            child_ancestry,
            &[],
            output,
        );
    }
}

fn record_branches(
    record: &AnchoredLinkedRecord,
    (source_owner, parent): (&str, &str),
    target_owner: &str,
    child_ancestry: &[Value],
    linked_ancestry: &[Value],
    output: &mut Vec<RecordProjectionBranch>,
) {
    let (source, source_owner) = if record.shared_source {
        // The secondary native occurrence consumes members of the same source
        // object. Its declaration label is not another OCSF attribute.
        let container = linked_ancestry
            .last()
            .and_then(|step| step["source_parent_object"].as_str())
            .unwrap_or(source_owner);
        (parent.to_owned(), container)
    } else {
        (format!("{parent}.{}", record.source), source_owner)
    };
    let target = &record.target_collection;
    let mut chain = linked_ancestry.to_vec();
    let mut binding = if let Some(reference) = &record.inline_reference {
        let mut binding = json!({"kind":"inline_reference","name":record.binding,"source":reference.source,
            "owner":target_owner,"target":target,"select_alternative":reference.select_alternative});
        if let Some(backlink) = &reference.target_backlink {
            binding["target_backlink"] = json!({"field":backlink,"points_to":"owner_occurrence"});
        }
        if reference.replay_original_list {
            binding["replay_original_list"] = json!(true);
        }
        if reference.replay_original_scalar {
            binding["replay_original_scalar"] = json!(true);
        }
        binding
    } else {
        json!({"table":record.binding,"owner_endpoint":{"field":record.owner_endpoint,"pool":target_owner},
            "target_endpoint":{"field":record.target_endpoint,"pool":target}})
    };
    if record.grouped_target_refs {
        binding["target_endpoint"]["cardinality"] = json!("array");
    }
    chain.push(json!({
        "source_path":source,"source_parent":parent,"source_parent_object":source_owner,
        "source_record":record.source_record,"source_form":if record.source_array {"array"} else {"singleton"},
        "target_collection":target,"target_owner":target_owner,
        "scope":{"field":format!("{target}.{}",record.scope.0),"value":record.scope.1,
            "origin":if record.scope.1.is_some() {"conversion_constant"} else {"native_untagged_branch"}},
        "binding":binding
    }));
    if record.shared_source
        && let Some(step) = chain.last_mut()
    {
        step["shared_source"] = json!(true);
        step["any_source_members"] = json!(record.value_sources().collect::<BTreeSet<_>>());
    }
    let mut own = vec![
        RecordProjectionBranch {
            field: source.clone(),
            target: target.clone(),
            role: "record_linked_object",
            predicate: json!({"source_encoding":if record.source_array {"ordered_object_array"} else {"object"},"target_encoding":"native_object",
                "transformation":if record.source_array {"construct_linked_array_records"} else {"construct_linked_singleton_record"},
                "target_occurrence":if record.source_array {"append_or_reuse_via_explicit_original_row_association"} else {"append_or_reuse_via_original_link"}}),
        },
        RecordProjectionBranch {
            field: source.clone(),
            target: record.binding.clone(),
            role: "record_linked_association",
            predicate: json!({"source_encoding":if record.source_array {"ordered_object_array"} else {"object"},"target_encoding":"canonical_pointer_pair_row",
                "transformation":"associate_source_owned_record",
                "target_occurrence":if record.source_array {"append_or_replay_explicit_original_row_association"} else {"append_or_replay_original_link"}}),
        },
    ];
    if record.grouped_target_refs {
        own[0].predicate["target_occurrence"] = json!("append_for_fresh_owner_only");
        own[1].predicate["target_encoding"] =
            json!("owner_pointer_and_ordered_target_pointer_array");
        own[1].predicate["transformation"] = json!("associate_ordered_targets_with_fresh_owner");
        own[1].predicate["target_occurrence"] = json!("one_row_per_present_source_list");
    }
    if let Some(reference) = &record.inline_reference {
        own[0].predicate["transformation"] = json!(if record.source_array {
            "construct_fresh_records_with_ordered_inline_references"
        } else {
            "construct_fresh_singleton_with_inline_reference"
        });
        own[0].predicate["target_occurrence"] = json!(if reference.replay_original_scalar {
            "fresh_or_exact_original_reference"
        } else {
            "append_for_fresh_owner_only"
        });
        own[1] = RecordProjectionBranch {
            field: source.clone(),
            target: reference.source.clone(),
            role: "record_linked_inline_reference",
            predicate: json!({
                "source_encoding":if record.source_array {"ordered_object_array"} else {"object"},
                "target_encoding":if record.source_array {"ordered_object_pointer_array"} else {"canonical_object_pointer"},
                "transformation":"attach_fresh_source_owned_record_by_inline_reference",
                "target_occurrence":if reference.replay_original_list {"fresh_leaf_or_exact_original_reference_list"}
                else if reference.replay_original_scalar {"fresh_leaf_or_exact_original_reference"}
                else {"new_leaf_on_pending_fresh_pool_owner_only"}}),
        };
    }
    for field in &record.fields {
        let predicate = match field.source_encoding {
            ObjectTextSourceEncoding::Text => json!({}),
            ObjectTextSourceEncoding::TextArray => json!({
                "source_encoding":"ordered_text_array","target_encoding":"ordered_text_array",
                "transformation":"copy_ordered_text_array","empty_collection":"preserved",
                "physical_order":"source_array_order","equal_items":"preserved","max_items":4096
            }),
            ObjectTextSourceEncoding::JsonValue {
                max_bytes,
                object_only,
            } => json!({
                "source_encoding":if object_only {"json_object"} else {"json_value"},"target_encoding":"opaque_json_text",
                "transformation":"encode_opaque_exact_json_text","max_bytes":max_bytes,
                "null":if object_only {"refused"} else {"encoded_as_json_text"},"number_tokens":"preserved","literal_keys":"preserved",
                "payload_normalization":"not_certified","comparison":"exact_encoded_text"
            }),
            // Linked declaration preparation rejects this codec.
            ObjectTextSourceEncoding::IntegerDecimal { .. } => continue,
        };
        own.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{target}.{}", field.target),
            role: "record_linked_member",
            predicate,
        });
    }
    for field in &record.booleans {
        own.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{target}.{}", field.target),
            role: "record_linked_member",
            predicate: json!({"source_encoding":"boolean","target_encoding":"boolean",
                "transformation":"copy_boolean","values":[false,true]}),
        });
    }
    for field in &record.integers {
        let mut predicate = json!({"source_encoding":"exact_integer","target_encoding":"signed_i64",
            "transformation":"exact_integer_to_signed_decimal",
            "minimum":i64::MIN,"maximum":i64::MAX,
            "overflow":if field.decimal.is_some() {"separate_decimal_branch"} else {"refused"},
            "fraction":"refused","null":"refused","missing":"absent",
            "source_numeric_spelling":"retained_in_original_input"});
        if let Some(branch) = &field.selection {
            let discriminator = format!("{target}.{}", branch.discriminator);
            let mut other = predicate.clone();
            other["target_selection"] = json!({
                "discriminator": discriminator, "not_equal_or_absent": branch.equals
            });
            own.push(RecordProjectionBranch {
                field: format!("{source}.{}", field.source),
                target: format!("{target}.{}", branch.otherwise),
                role: "record_linked_integer",
                predicate: other,
            });
            predicate["target_selection"] = json!({
                "discriminator": discriminator, "equals": branch.equals
            });
        }
        own.push(RecordProjectionBranch {
            field: format!("{source}.{}", field.source),
            target: format!("{target}.{}", field.target),
            role: "record_linked_integer",
            predicate,
        });
        if let Some(decimal) = &field.decimal {
            own.push(RecordProjectionBranch {
                field: format!("{source}.{}", field.source),
                target: format!("{target}.{}", decimal.target),
                role: "record_linked_integer_decimal",
                predicate: json!({"source_encoding":"exact_integer","target_encoding":"decimal_text",
                    "transformation":"encode_out_of_range_integer_as_decimal",
                    "when":"outside_signed_i64","max_bytes":decimal.max_bytes,"fraction":"refused",
                    "null":"refused","missing":"absent"}),
            });
        }
    }
    url_branches(&record.urls, &source, target, &mut own);
    if let Some(path) = &record.installation_path {
        for (destination, role, transformation) in [
            (
                "file.path".to_owned(),
                "record_linked_installation_path_value",
                "retain_reported_path",
            ),
            (
                format!("{target}.{}", path.installation_reference),
                "record_linked_installation_ref",
                "reference_exact_file_occurrence",
            ),
            (
                format!("{target}.{}", path.path_reference),
                "record_linked_installation_path_ref",
                "reference_exact_file_path",
            ),
        ] {
            own.push(RecordProjectionBranch {
                field: format!("{source}.{}", path.source),
                target: destination,
                role,
                predicate: json!({
                    "source_encoding":"scalar_path","transformation":transformation,
                    "file_role":"observable_file","file_reference_binding":path.installation_binding,
                    "path_reference_binding":path.path_binding,"normalization":"none",
                }),
            });
        }
    }
    for geographic in &record.geographics {
        let sources = geographic
            .sources()
            .map(|field| format!("{source}.{field}"));
        let targets = geographic.targets();
        for (index, target, partial) in [
            (0, targets[0], false),
            (1, targets[0], false),
            (2, targets[0], false),
            (1, targets[1], true),
            (2, targets[2], true),
        ] {
            own.push(RecordProjectionBranch {
                field: sources[index].clone(), target: format!("{target_collection}.{target}", target_collection=record.target_collection),
                role: "record_linked_geographic",
                predicate: json!({
                    "source_encoding":if index==0 {"two_exact_numbers"} else {"exact_number"},
                    "target_encoding":if partial {"exact_number_text"} else {"geo_point"},
                    "transformation":if partial {"preserve_original_number_token_as_text"} else {"construct_exact_longitude_latitude_pair"},
                    "when":if partial {"only_this_axis_without_legacy_coordinates"} else if index==0 {"legacy_coordinates_present"} else {"this_axis_present_and_complete_pair_available"},
                    "coordinate_sources":sources,"coordinate_order":["longitude","latitude"],
                    "complete_pair":"legacy_pair_or_both_modern_axes",
                    "redundant_coordinates":"must_agree_exactly","missing_axis":"never_synthesized",
                    "latitude_bounds":[-90,90],"longitude_bounds":[-180,180],
                    "numeric_comparison":"exact_decimal_without_binary_float",
                    "partial_text_max_bytes":32766,"null":"refused","out_of_range":"refused",
                    "missing":"absent","target_alternatives":"exclusive_point_or_partial_axis",
                    "geohash_or_third_axis_equivalence":"not_inferred",
                    "target_point_equivalence":"exact_two_axis_array_lat_lon_or_GeoJSON_Point",
                    "target_partial_equivalence":"exact_json_number_text",
                    "equivalent_existing_encoding":"preserved"
                }),
            });
        }
    }
    for pair in &record.timestamps {
        for (index, (field, leaf)) in pair.sources().into_iter().zip(pair.targets()).enumerate() {
            own.push(RecordProjectionBranch {
                field: format!("{source}.{field}"),
                target: format!("{target}.{leaf}"),
                role: "record_linked_timestamp",
                predicate: owned_projection_metadata(
                    OwnedProjection::Timestamp(pair, index),
                    &source,
                ),
            });
        }
    }
    date_pair_branches(
        &record.date_pairs,
        &source,
        target,
        "record_linked_native_date_pair",
        &mut own,
    );
    for constant in &record.presence_constants {
        let field = format!("{source}.{}", constant.source);
        let trigger_accepts_null = record.fields.iter().any(|mapped| {
            mapped.source == constant.source
                && matches!(
                    mapped.source_encoding,
                    ObjectTextSourceEncoding::JsonValue { .. }
                )
        });
        own.push(RecordProjectionBranch {
            field: field.clone(),
            target: format!("{target}.{}", constant.target),
            role: "record_linked_presence_constant",
            predicate: json!({"source_encoding":"field_presence","target_encoding":if constant.value.is_boolean() {"boolean"} else {"scalar_text"},
                "transformation":"emit_constant_when_source_present","constant":constant.value,
                "when_present":field,"missing":"absent",
                "null":if trigger_accepts_null {"triggers_constant"} else {"refused"}}),
        });
    }
    enumeration_branches(&record.enumerations, &source, target, &mut own);
    if let Some(identity) = &record.identity {
        own.extend(identity_branches(identity, &source, target));
    }
    own.extend(scalar_object_branches(&own, &source, target));
    for mut branch in own {
        if !child_ancestry.is_empty() {
            branch.predicate["child_ancestry"] = json!(child_ancestry);
        }
        branch.predicate["linked_ancestry"] = json!(chain);
        output.push(branch);
    }
    if !record.children.is_empty() {
        let mut embedded = Vec::new();
        anchored_child_export::branches(
            &record.children,
            &source,
            target,
            &[],
            true,
            &mut embedded,
        );
        for mut branch in embedded {
            let Some(predicate) = branch.predicate.as_object_mut() else {
                continue;
            };
            if let Some(ancestry) = predicate.remove("child_ancestry") {
                predicate.insert("embedded_ancestry".into(), ancestry);
                predicate.insert("embedded_parent".into(), json!(record.source_record));
            }
            let mut linked = chain.clone();
            if let Some(Value::Array(ancestors)) = predicate.get("linked_ancestry") {
                linked.extend(ancestors.iter().cloned());
            } else {
                predicate.insert("embedded_leaf".into(), json!(true));
            }
            predicate.insert("linked_ancestry".into(), json!(linked));
            if !child_ancestry.is_empty() {
                predicate.insert("child_ancestry".into(), json!(child_ancestry));
            }
            output.push(branch);
        }
    }
    for child in &record.linked_records {
        record_branches(
            child,
            (&record.source_record, &source),
            target,
            child_ancestry,
            &chain,
            output,
        );
    }
}

// Preparation already admits every traversed source ancestor as a scalar object.
// Group authored descendant projections without inventing object equivalence.
pub(super) fn scalar_object_branches(
    members: &[RecordProjectionBranch],
    source: &str,
    target: &str,
) -> Vec<RecordProjectionBranch> {
    let prefix = format!("{source}.");
    let mut parents = BTreeSet::new();
    for member in members {
        let Some(mut relative) = member.field.strip_prefix(&prefix) else {
            continue;
        };
        while let Some((parent, _)) = relative.rsplit_once('.') {
            parents.insert(format!("{prefix}{parent}"));
            relative = parent;
        }
    }
    parents.into_iter().map(|parent| {
        let prefix = format!("{parent}.");
        let projections: Vec<_> = members.iter()
            .filter(|m| m.field.starts_with(&prefix))
            .map(|m| json!({"source":m.field,"target":m.target,"role":m.role,"predicate":m.predicate}))
            .collect();
        RecordProjectionBranch {
            field:parent,target:target.into(),role:"record_linked_scalar_object",
            predicate:json!({"source_encoding":"scalar_object","target_encoding":"members_of_existing_linked_record",
                "transformation":"project_declared_descendants_into_owner_record",
                "when":"source_object_present_and_descendant_predicates_satisfied",
                "whole_object_equivalence":"not_established","additional_record_allocation":false,
                "member_projections":projections}),
        }
    }).collect()
}

pub(super) fn identity_branches(
    identity: &AnchoredLinkedIdentity,
    source: &str,
    target: &str,
) -> Vec<RecordProjectionBranch> {
    let uid = format!("{source}.uid");
    let numeric = format!("{source}.uid_numeric");
    match identity {
        AnchoredLinkedIdentity::Separate {
            target: text_field,
            numeric_target,
            modeled_numeric,
        } => vec![
            RecordProjectionBranch {
                field: uid.clone(),
                target: format!("{target}.{text_field}"),
                role: "record_linked_identity",
                predicate: if text_field == "raw.uid" {
                    json!({"source_encoding":"scalar_text","target_encoding":"raw_keyword"})
                } else {
                    json!({})
                },
            },
            RecordProjectionBranch {
                field: numeric,
                target: format!("{target}.{numeric_target}"),
                role: "record_linked_identity",
                predicate: json!({"source_encoding":"signed64_exact_integer","target_encoding":if *modeled_numeric { "modeled_long" } else { "raw_long" },
                    "transformation":"copy_exact_signed64_token","requires_source":uid,
                    "minimum":i64::MIN,"maximum":i64::MAX}),
            },
        ],
        AnchoredLinkedIdentity::Tuple {
            target: field,
            layout,
            alternate,
            alternate_uuid,
            tags,
        } => {
            let alternate = alternate.as_ref().map(|field| format!("{source}.{field}"));
            tuple_branches(
                [Some(&uid), alternate.as_deref(), Some(&numeric)],
                (format!("{target}.{field}"), format!("{target}.{layout}")),
                tags,
                *alternate_uuid,
            )
        }
    }
}

fn tuple_branches(
    sources: [Option<&str>; 3],
    (target, layout): (String, String),
    tags: &BTreeMap<IdentityRepresentation, String>,
    alternate_uuid: bool,
) -> Vec<RecordProjectionBranch> {
    use IdentityRepresentation::*;
    let mut cases = [Vec::new(), Vec::new(), Vec::new()];
    let mut representations = Vec::new();
    let scalar = sources[1].is_none().then_some((None, [true, false, false]));
    let tuple_cases = tags.iter().map(|(kind, tag)| {
        let present = match kind {
            Producer => [true, false, false],
            Alternate => [false, true, false],
            ProducerAlternate => [true, true, false],
            ProducerNumeric => [true, false, true],
            ProducerAlternateNumeric => [true, true, true],
        };
        (Some(tag.as_str()), present)
    });
    for (tag, present) in scalar.into_iter().chain(tuple_cases) {
        let required: Vec<_> = sources
            .into_iter()
            .zip(present)
            .filter_map(|(source, has)| source.filter(|_| has))
            .collect();
        let absent: Vec<_> = sources
            .into_iter()
            .zip(present)
            .filter_map(|(source, has)| source.filter(|_| !has))
            .collect();
        let encoding = if tag.is_some() {
            "keyword_tuple"
        } else {
            "scalar_text"
        };
        let mut positions = Vec::new();
        for (index, (source, has)) in sources.into_iter().zip(present).enumerate() {
            let Some(source) = source.filter(|_| has) else {
                continue;
            };
            let position = tag.map(|_| positions.len());
            let slot = match index {
                1 if alternate_uuid => "uuid_text",
                2 => "signed_decimal_text",
                _ => "scalar_text",
            };
            positions.push(json!({"source":source,"position":position,"slot_encoding":slot}));
            cases[index].push(json!({
                "tag":tag,"position":position,"slot_encoding":slot,"target_encoding":encoding,
                "required_sources":required,"absent_sources":absent
            }));
        }
        representations.push(json!({
            "tag":tag,"required_sources":required,"absent_sources":absent,
            "target_encoding":encoding,"positions":positions
        }));
    }
    let identity = json!({
        "target_field":target,"layout_field":layout,"representations":representations,
        "missing":"omit_identity_and_layout"
    });
    sources
        .into_iter()
        .zip(cases)
        .enumerate()
        .filter_map(|(index, (source, cases))| {
            let mut predicate = json!({
                "source_encoding":match index {
                    1 if alternate_uuid => "uuid_text",
                    2 => "signed64_exact_integer",
                    _ => "scalar_text",
                },
                "target_encoding":if index == 0 && sources[1].is_none() {"scalar_text_or_keyword_tuple"} else {"keyword_tuple"},
                "transformation":"project_identity_tuple","identity_cases":cases,
                "linked_identity":identity
            });
            if index == 2 {
                predicate["requires_source"] = json!(sources[0]);
                predicate["minimum"] = json!(i64::MIN);
                predicate["maximum"] = json!(i64::MAX);
            }
            Some(RecordProjectionBranch {
                field: source?.into(),
                target: target.clone(),
                role: "record_linked_identity",
                predicate,
            })
        })
        .collect()
}

pub(super) fn metadata(
    branch: &RecordProjectionBranch,
    source: &Value,
    metadata: &mut Value,
) -> Result<(), Error> {
    let Some(chain) = branch.predicate.get("linked_ancestry") else {
        return Ok(());
    };
    let mut chain = chain
        .as_array()
        .ok_or_else(|| invalid("linked source ancestry missing"))?
        .clone();
    for step in &mut chain {
        let parent = step["source_parent_object"]
            .as_str()
            .ok_or_else(|| invalid("linked source parent missing"))?;
        let owner = step["source_record"]
            .as_str()
            .ok_or_else(|| invalid("linked source owner missing"))?;
        let field = step["source_path"]
            .as_str()
            .and_then(|path| path.rsplit_once('.'))
            .map(|(_, field)| field)
            .ok_or_else(|| invalid("linked source path missing"))?;
        let meaning = source["objects"][parent]["attributes"][field]["description"]
            .as_str()
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| invalid("linked source meaning missing"))?;
        let record = &source["objects"][owner];
        let required: Vec<_> = record["attributes"]
            .as_object()
            .ok_or_else(|| invalid("linked source attributes missing"))?
            .iter()
            .filter(|(_, attr)| attr["requirement"] == "required")
            .map(|(name, _)| name)
            .collect();
        step["source_description"] = json!(meaning);
        step["source_record_constraints"] = json!(record.get("constraints"));
        step["required_record_members"] = json!(required);
    }
    let occurrence = chain
        .last()
        .ok_or_else(|| invalid("linked source owner missing"))?;
    let prefix = occurrence["source_path"]
        .as_str()
        .ok_or_else(|| invalid("linked source path missing"))?;
    let embedded_leaf = branch.predicate["embedded_leaf"] == true;
    if let Some(parent) = branch.predicate["embedded_parent"].as_str() {
        anchored_child_export::metadata_from_parent(
            parent,
            "embedded_ancestry",
            branch,
            source,
            metadata,
        )?;
    }
    let scalar_object_owner = branch.predicate["scalar_object_owner_path"].as_str();
    let prefix = scalar_object_owner.unwrap_or(prefix);
    if (!embedded_leaf || scalar_object_owner.is_some()) && branch.field != prefix {
        let member_path = if branch.role == "record_linked_scalar_object" {
            branch.predicate["member_projections"][0]["source"]
                .as_str()
                .ok_or_else(|| invalid("scalar object descendant missing"))?
        } else {
            &branch.field
        };
        let member = member_path
            .strip_prefix(prefix)
            .and_then(|tail| tail.strip_prefix('.'))
            .ok_or_else(|| invalid("linked member source path differs"))?;
        let owner = if scalar_object_owner.is_some() {
            metadata["embedded_ancestry"]
                .as_array()
                .and_then(|steps| steps.last())
                .and_then(|step| step["source_record"].as_str())
        } else {
            occurrence["source_record"].as_str()
        }
        .ok_or_else(|| invalid("linked member owner missing"))?;
        let owners = anchored_child_export::scalar_owners(source, owner, prefix, member)?;
        if branch.role == "record_linked_scalar_object" {
            let mut object = owners
                .iter()
                .find(|o| o["path"] == branch.field)
                .cloned()
                .ok_or_else(|| invalid("scalar object source owner missing"))?;
            let name = object["object"]
                .as_str()
                .ok_or_else(|| invalid("scalar object identity missing"))?;
            let attributes = source["objects"][name]["attributes"]
                .as_object()
                .ok_or_else(|| invalid("scalar object attributes missing"))?;
            let prefix = format!("{}.", branch.field);
            let mapped: BTreeSet<_> = branch.predicate["member_projections"]
                .as_array()
                .ok_or_else(|| invalid("scalar object projections missing"))?
                .iter()
                .filter_map(|m| {
                    m["source"]
                        .as_str()?
                        .strip_prefix(&prefix)?
                        .split('.')
                        .next()
                })
                .collect();
            object["mapped_direct_members"] = json!(mapped);
            object["unconverted_direct_members"] = json!(
                attributes
                    .keys()
                    .filter(|k| !mapped.contains(k.as_str()))
                    .collect::<Vec<_>>()
            );
            object["coverage"] = json!("mapped_members_only");
            metadata["scalar_object"] = object;
        }
        if !owners.is_empty() {
            metadata["member_source_owners"] = json!(owners);
        }
    }
    let array = occurrence["source_form"] == "array";
    let inline = occurrence["binding"]["kind"] == "inline_reference";
    let fresh_inline_ancestor = chain.iter().any(|step| {
        step["binding"]["kind"] == "inline_reference"
            && step["binding"]["replay_original_list"] != true
    });
    if branch.role.starts_with("record_linked_enum_") {
        let id = branch.predicate["paired_id"]
            .as_str()
            .unwrap_or(&branch.field);
        let field = id
            .rsplit('.')
            .next()
            .ok_or_else(|| invalid("linked enum ID path missing"))?;
        let owner = occurrence["source_record"]
            .as_str()
            .ok_or_else(|| invalid("linked enum owner missing"))?;
        let owner = if embedded_leaf {
            metadata["embedded_ancestry"]
                .as_array()
                .and_then(|steps| steps.last())
                .and_then(|step| step["source_record"].as_str())
                .ok_or_else(|| invalid("embedded enum source owner missing"))?
        } else {
            metadata["member_source_owners"]
                .as_array()
                .and_then(|owners| owners.last())
                .and_then(|owner| owner["object"].as_str())
                .unwrap_or(owner)
        };
        metadata["source_enum"] = source["objects"][owner]["attributes"][field]
            .get("enum")
            .filter(|v| v.is_object())
            .ok_or_else(|| invalid("linked source enumeration missing"))?
            .clone();
    }
    metadata["linked_ancestry"] = json!(chain);
    if let Some(identity) = branch.predicate.get("linked_identity") {
        metadata["linked_identity"] = identity.clone();
    }
    if metadata.get("source_form").is_none() {
        metadata["source_form"] = json!("list");
    }
    metadata["record_limit_scope"] = json!("entire_constructed_record_tree");
    metadata["source_validation"] = json!("linked_owner_presence_and_mapped_member_domains");
    metadata["binding_applicability"] = json!("linked_record_endpoints_in_completed_candidate");
    metadata["existing_target"] = json!(if array {
        "explicit_original_row_association_or_append_with_all_original_rows_accounted_for"
    } else {
        "original_link_replay_or_append_on_new_occurrence"
    });
    metadata["missing_target"] =
        json!("append_native_record_and_link_or_add_missing_managed_members");
    metadata["source_absent_existing_target"] =
        json!(if branch.role == "record_linked_scalar_object" {
            "managed_descendant_presence_checked_independently"
        } else {
            "refused_for_managed_original_link"
        });
    metadata["source_absent"] = json!(if branch.role == "record_linked_scalar_object" {
        "no_descendant_projection_owner_record_may_still_exist"
    } else {
        "no_linked_record_or_binding"
    });
    metadata["target_authority"] = json!("linked_projection_admitted_by_all_selected_native_plans");
    metadata["linked_record"] = json!({
        "occurrence":if array {"one_record_per_array_occurrence"} else {"one_singleton_per_source_owner"},
        "replay":if array {"explicit_original_row_association_bound_to_source_and_context"} else {"valid_original_link_only"},
        "shared_original_target":if array {"refused"} else {"allowed_when_managed_presence_and_values_agree"},
        "equal_unlinked_occurrences":"separate_native_records",
        "repeated_owner_without_original_link":"refused_as_ambiguous",
        "missing_role":"add_if_absent",
        "conflicting_role":"refused",
        "missing_managed_source":"refused_when_target_is_present",
        "invalid_link":"refused",
        "existing_native_order_and_positions":"preserved",
        "appended_order":"source_occurrence_order",
        "existing_scalar_pool":"reuse_original_link_only",
        "binding_applicability":"completed_candidate",
        "max_linked_depth":4,"max_linked_declarations":16,"max_pool_items":4096
    });
    if fresh_inline_ancestor {
        metadata["existing_target"] = json!("preserved_without_matching_or_reuse");
        metadata["linked_record"]["replay"] =
            json!("no_original_occurrence_reuse_under_fresh_inline_owner");
        metadata["linked_record"]["shared_original_target"] =
            json!("not_applicable_under_fresh_inline_owner");
        metadata["linked_record"]["existing_scalar_pool"] = json!("refused_when_append_required");
        metadata["source_absent_existing_target"] =
            json!("not_applicable_no_original_occurrence_reuse");
    }
    if inline {
        metadata["binding_applicability"] =
            json!("inline_reference_exact_target_in_completed_candidate");
        metadata["missing_target"] = json!("append_new_record_and_inline_reference");
        metadata["linked_record"]["reference_storage"] = json!("inline_on_fresh_owner");
        metadata["linked_record"]["existing_owner"] =
            json!("refused_inline_requires_pending_fresh_pool_owner");
        if occurrence["binding"]["replay_original_list"] == true {
            metadata["existing_target"] = json!("exact_original_ordered_references_and_facts");
            metadata["linked_record"]["reference_storage"] = json!("ordered_inline_reference_list");
            metadata["linked_record"]["existing_owner"] =
                json!("require_exact_original_ordered_list");
            metadata["linked_record"]["replay"] =
                json!("existing_targets_must_match_projected_facts");
            metadata["missing_target"] = json!("append_for_fresh_owner_refuse_for_existing_owner");
        }
    }
    Ok(())
}

pub(super) fn target_authority(
    branch: &RecordProjectionBranch,
    branches: &[RecordProjectionBranch],
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
    context: &mut Value,
) -> Result<(String, Vec<String>), Error> {
    let describe_field = |path: &str| -> Result<Value, Error> {
        let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
        Ok(
            json!({"path":path,"type":kind,"nickel_definitions":definitions,
            "ecs_reference":ecs.field_provenance(path, inputs)?}),
        )
    };
    let occurrence = context["linked_ancestry"]
        .as_array()
        .and_then(|chain| chain.last())
        .ok_or_else(|| invalid("linked target occurrence missing"))?;
    let binding = occurrence["binding"].clone();
    let role = occurrence["scope"]["field"]
        .as_str()
        .ok_or_else(|| invalid("linked native role path missing"))?;
    let role_authority = describe_field(role)?;
    context["scope_authority"] = role_authority.clone();
    if let Some(layout) = context["linked_identity"]["layout_field"].as_str() {
        context["linked_identity"]["layout_authority"] = describe_field(layout)?;
    }
    match branch.role {
        "record_linked_inline_reference" => {
            let from = describe_field(&branch.target)?;
            context["binding_authorities"] = json!({"source_reference":from,"binding":binding});
            record_field_authority(&branch.target, authorities, ecs, inputs)
        }
        "record_linked_association" => {
            let describe_endpoint = |key: &str| {
                let field = binding[key]["field"]
                    .as_str()
                    .ok_or_else(|| invalid("linked native endpoint field missing"))?;
                describe_field(&format!("{}.{}", branch.target, field))
            };
            let from = describe_endpoint("owner_endpoint")?;
            let to = describe_endpoint("target_endpoint")?;
            let definitions = [&from, &to]
                .into_iter()
                .flat_map(|endpoint| definitions(&endpoint["nickel_definitions"]))
                .collect::<BTreeSet<_>>();
            context["binding_authorities"] = json!({"owner_endpoint":from,"target_endpoint":to});
            container_authority(&branch.target, definitions, authorities, ecs, inputs)
        }
        "record_linked_object" | "record_linked_scalar_object" => {
            let mut definitions =
                definitions(&role_authority["nickel_definitions"]).collect::<BTreeSet<_>>();
            let prefix = format!("{}.", branch.target);
            let source_prefix = format!("{}.", branch.field);
            for member in branches.iter().filter(|member| {
                member.target.starts_with(&prefix) && member.field.starts_with(&source_prefix)
            }) {
                definitions.extend(member_authority(member, authorities, ecs, inputs)?.1);
                if let Some(layout) = member.predicate["linked_identity"]["layout_field"].as_str() {
                    definitions.extend(record_field_authority(layout, authorities, ecs, inputs)?.1);
                }
            }
            container_authority(&branch.target, definitions, authorities, ecs, inputs)
        }
        _ => {
            let (kind, definitions, raw_authority) =
                member_authority(branch, authorities, ecs, inputs)?;
            attach_raw_member_authority(context, raw_authority);
            Ok((kind, definitions))
        }
    }
}

fn definitions(value: &Value) -> impl Iterator<Item = String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_owned)
}

fn container_authority(
    path: &str,
    mut definitions: BTreeSet<String>,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(String, Vec<String>), Error> {
    let direct = authorities.contains_key(path) || ecs.field_provenance(path, inputs)?.is_some();
    let kind = if direct {
        let (kind, modules) = record_field_authority(path, authorities, ecs, inputs)?;
        definitions.extend(modules);
        kind
    } else {
        // The verified preparation receipt establishes the collection itself.
        // Its role/member or endpoint authorities supply the definition provenance.
        "object".into()
    };
    if !matches!(kind.as_str(), "object" | "nested") {
        return Err(invalid("linked collection authority is not an object"));
    }
    Ok((kind, definitions.into_iter().collect()))
}

pub(super) fn attach_raw_member_authority(context: &mut Value, authority: Option<Value>) {
    if let Some(authority) = authority {
        let key = if authority["kind"] == "compiled_native_raw_keyword" {
            "raw_keyword_authority"
        } else {
            "raw_long_authority"
        };
        context[key] = authority;
    }
}

pub(super) fn member_authority(
    branch: &RecordProjectionBranch,
    authorities: &BTreeMap<String, RecordFieldAuthority>,
    ecs: &crate::ecs::EcsReference,
    inputs: &crate::snapshot::Snapshot,
) -> Result<(String, Vec<String>, Option<Value>), Error> {
    let path = &branch.target;
    if matches!(
        branch.role,
        "record_child_collection" | "record_process_ancestry_root"
    ) || branch.predicate.get("scalar_object_owner_path").is_some()
    {
        let prefix = format!("{path}.");
        let definitions: BTreeSet<_> = authorities
            .range(prefix.clone()..)
            .take_while(|(member, _)| member.starts_with(&prefix))
            .flat_map(|(_, authority)| authority.definitions.iter().cloned())
            .collect();
        if definitions.is_empty()
            && !authorities.contains_key(path)
            && ecs.field_provenance(path, inputs)?.is_none()
        {
            return Err(invalid(format!(
                "child collection {path} has no current metadata authority"
            )));
        }
        let (kind, modules) = container_authority(path, definitions, authorities, ecs, inputs)?;
        return Ok((kind, modules, None));
    }
    let text_member = branch.role == "record_fresh_member"
        && branch.predicate["source_encoding"]["kind"] == "text"
        && branch.predicate["target_encoding"] == "scalar_text";
    let raw_uid_carrier = match path.as_str() {
        "entity.target.raw.uid"
            if branch.role == "record_fresh_identity"
                && branch.predicate["source_encoding"] == "scalar_text"
                && branch.predicate["target_encoding"] == "raw_keyword" =>
        {
            Some("entity.target.raw")
        }
        "entity.raw.uid_alt" if text_member => Some("entity.raw"),
        "entity.target.raw.uid_alt"
            if text_member
                || (branch.role == "record_linked_member"
                    && branch.predicate.get("source_encoding").is_none()) =>
        {
            Some("entity.target.raw")
        }
        _ => None,
    };
    if let Some(carrier) = raw_uid_carrier
        && !authorities.contains_key(path)
        && ecs.field_provenance(path, inputs)?.is_none()
    {
        // The worker has checked the explicitly typed keyword leaf in every
        // selected owner. The carrier contributes independent ECS authority.
        let carrier = ecs
            .field_provenance(carrier, inputs)?
            .filter(|carrier| matches!(carrier["type"].as_str(), Some("object" | "flattened")))
            .ok_or_else(|| invalid("raw UID requires the ECS raw object carrier"))?;
        return Ok((
            "keyword".into(),
            Vec::new(),
            Some(
                json!({"kind":"compiled_native_raw_keyword","leaf":path,"ecs_carrier":carrier,
                "selection_authority":"verified_compiled_preparation_receipt"}),
            ),
        ));
    }
    // Preparation requires the exact explicit raw-long leaf in every scoped
    // native plan. The enclosing carrier's ECS definition is separate evidence.
    if matches!(
        branch.role,
        "record_fresh_identity" | "record_linked_identity" | "record_proactive_scan_raw_uid"
    ) && branch.predicate["target_encoding"] == "raw_long"
        && !authorities.contains_key(path)
        && ecs.field_provenance(path, inputs)?.is_none()
    {
        let mut ancestor = path.as_str();
        while let Some((parent, _)) = ancestor.rsplit_once('.') {
            if let Some(carrier) = ecs.field_provenance(parent, inputs)? {
                if !matches!(carrier["type"].as_str(), Some("object" | "flattened")) {
                    return Err(invalid(
                        "linked raw-long ECS carrier does not admit objects",
                    ));
                }
                return Ok((
                    "long".into(),
                    Vec::new(),
                    Some(json!({
                        "kind":"compiled_native_raw_long","leaf":path,"ecs_carrier":carrier
                    })),
                ));
            }
            ancestor = parent;
        }
        return Err(invalid("linked raw-long ECS carrier authority missing"));
    }
    let (kind, definitions) = record_field_authority(path, authorities, ecs, inputs)?;
    Ok((kind, definitions, None))
}

#[cfg(test)]
#[path = "raw_identity_authority_tests.rs"]
mod raw_identity_authority_tests;

#[cfg(test)]
#[path = "linked_array_export_tests.rs"]
mod linked_array_export_tests;

#[cfg(test)]
#[path = "linked_timestamp_export_tests.rs"]
mod linked_timestamp_export_tests;

#[cfg(test)]
#[path = "linked_integer_export_tests.rs"]
mod linked_integer_export_tests;

#[cfg(test)]
#[path = "linked_geography_export_tests.rs"]
mod linked_geography_export_tests;

#[cfg(test)]
#[path = "linked_preserved_export_tests.rs"]
mod linked_preserved_export_tests;

pub(super) fn enumeration_branches(
    rules: &[crate::conversion::AnchoredLinkedEnumeration],
    source: &str,
    target: &str,
    own: &mut Vec<RecordProjectionBranch>,
) {
    for rule in rules {
        let id = format!("{source}.{}", rule.source);
        let label = format!("{source}.{}", rule.source_label);
        let unmapped: Vec<_> = rule.unmapped_codes().collect();
        let start = own.len();
        for (path, known_values) in rule.known_branches() {
            let mut mappings: Vec<_> = known_values
                .iter()
                .map(|entry| (entry.source_id, entry.target_value.as_str()))
                .collect();
            if path == &rule.target
                && let Some(detail) = &rule.native_detail
                && let Some(value) = detail.primary_value.as_deref()
            {
                mappings.extend(
                    detail
                        .known_values
                        .iter()
                        .map(|entry| (entry.source_id, value)),
                );
                mappings.sort_unstable_by_key(|&(id, _)| id);
            }
            own.push(RecordProjectionBranch { field: id.clone(), target: format!("{target}.{path}"), role: "record_linked_enum_known",
                predicate: json!({"source_encoding":"exact_unsigned_integer","target_encoding":"scalar_text",
                    "transformation":"declared_finite_mapping","in":mappings.iter().map(|&(id, _)| id).collect::<Vec<_>>(),
                    "known_values":mappings.iter().map(|&(source_id, target_value)| {
                        json!({"source_id":source_id,"target_value":target_value})
                    }).collect::<Vec<_>>(),"paired_label":label,"caption_validation":"compiled_source_enum"}) });
            if rule.known_caption_as_enum {
                own.push(RecordProjectionBranch {
                    field: label.clone(),
                    target: format!("{target}.{path}"),
                    role: "record_linked_enum_canonical_label",
                    predicate: json!({"source_encoding":"scalar_text","target_encoding":"scalar_text",
                        "transformation":"verified_caption_to_native_enum","paired_id":id,
                        "in":known_values.iter().map(|value| value.source_id).collect::<Vec<_>>(),
                        "caption_validation":"compiled_source_enum"}),
                });
            }
        }
        let mut label_predicate = json!({"source_encoding":"scalar_text","target_encoding":"scalar_text",
            "transformation":"no_text_rewriting","paired_id":id,"caption_validation":"compiled_source_enum_or_source_specific_other",
            "id_absent":"preserve_label_without_inference_subject_to_source_and_target_constraints"});
        if rule.known_caption_as_enum {
            label_predicate["in"] = json!(unmapped);
        }
        if !unmapped.is_empty() || rule.rejected_codes.is_empty() {
            own.push(RecordProjectionBranch {
                field: id,
                target: format!("{target}.{}", rule.target_unmapped),
                role: "record_linked_enum_unmapped",
                predicate: json!({"source_encoding":"exact_unsigned_integer","target_encoding":"exact_reported_number",
                    "transformation":"retain_unmapped_code","in":unmapped,"paired_label":label,
                    "require_other_label":rule.require_other_label,"caption_validation":"compiled_source_enum_or_source_specific_other"}),
            });
        }
        own.push(RecordProjectionBranch {
            field: label,
            target: format!("{target}.{}", rule.target_label),
            role: "record_linked_enum_label",
            predicate: label_predicate,
        });
        if !rule.rejected_codes.is_empty() {
            for row in &mut own[start..] {
                row.predicate["refused_source_codes"] = json!(rule.rejected_codes);
            }
        }
        if rule.label_policy == crate::conversion::EnumerationLabelPolicy::PreserveReported {
            for row in &mut own[start..] {
                row.predicate["label_policy"] = json!("preserve_reported");
                row.predicate["caption_validation"] = json!(
                    "reported_label_retained_code_authoritative_other_label_required_as_declared"
                );
                row.predicate["caption_discrepancy"] = json!("enum_label_differs_from_caption");
            }
        }
    }
}

#[cfg(test)]
#[path = "linked_label_policy_export_tests.rs"]
mod linked_label_policy_export_tests;

pub(super) fn date_pair_branches(
    pairs: &[crate::conversion::AnchoredLinkedDatePair],
    source: &str,
    target: &str,
    role: &'static str,
    own: &mut Vec<RecordProjectionBranch>,
) {
    for pair in pairs {
        for (index, field) in pair.sources().into_iter().enumerate() {
            own.push(RecordProjectionBranch {
                field: format!("{source}.{field}"),
                target: format!("{target}.{}", pair.target),
                role,
                predicate: json!({
                    "source_encoding": if index == 0 { "epoch_millis" } else { "datetime_text" },
                    "target_encoding": "native_date_scalar_or_pair",
                    "agreement": "same_exact_instant_when_both_present",
                    "date_pair_order": ["epoch_millis", "datetime_text"],
                    "datetime_output": "original_text_with_offset",
                    "missing_partner": "not_synthesized",
                    "output": "copy_only_supplied_representations"
                }),
            });
        }
    }
}

pub(super) fn url_branches(
    rules: &[AnchoredRecordUrl],
    source: &str,
    target: &str,
    output: &mut Vec<RecordProjectionBranch>,
) {
    for url in rules {
        for (destination, role, transformation) in [
            (
                "url.original".to_owned(),
                "record_linked_url_value",
                "retain_reported_url",
            ),
            (
                format!("{target}.{}", url.reference),
                "record_linked_url_reference",
                "reference_exact_url_occurrence",
            ),
        ] {
            output.push(RecordProjectionBranch {
                field: format!("{source}.{}", url.source),
                target: destination,
                role,
                predicate: json!({
                    "source_encoding":"scalar_url","transformation":transformation,
                    "reference_binding":url.binding,"target_value":"url.original",
                    "existing_url_occurrences":"preserved","normalization":"none",
                }),
            });
        }
    }
}
