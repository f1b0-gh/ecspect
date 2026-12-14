//! Metadata for constructed child collections, keeping each source owner and alias.
use super::*;
use crate::conversion::AnchoredChildCollection;
use std::collections::BTreeMap;

pub(super) fn is_collection(role: &str) -> bool {
    matches!(role, "record_collection" | "record_child_collection")
}
pub(super) fn branches(
    groups: &[AnchoredChildCollection],
    source_parent: &str,
    target_parent: &str,
    ancestry: &[Value],
    embedded: bool,
    output: &mut Vec<RecordProjectionBranch>,
) {
    for g in groups {
        for (field, single, reference) in std::iter::once((
            g.source_collection.as_str(),
            g.scalar,
            g.collection_reference.as_ref(),
        ))
        .chain(
            g.source_singleton
                .iter()
                .map(|s| (s.field.as_str(), true, Some(&s.reference))),
        ) {
            let source = format!("{source_parent}.{field}");
            let target = format!("{target_parent}.{}", g.target_collection);
            let mut chain = ancestry.to_vec();
            let mut child = json!({"source_parent":source_parent,"source_collection":g.source_collection,
                "source_record":g.source_record,"target_parent":target_parent,"target_collection":target,
                "source_form":if single{"singleton"}else{"list"},"members":g.fields,"integers":g.integers,
                "source_singleton":g.source_singleton,"collection_reference":g.collection_reference,
                "physical_order":if g.source_singleton.is_some(){"singleton_then_source_array_order"}else{"source_array_order"},
                "binding_applicability":"generated_owner_in_completed_candidate"});
            if g.scalar {
                child["target_scalar"] = json!(true);
                child["physical_order"] = json!("single_source_object");
            }
            chain.push(child);
            let mut own = vec![RecordProjectionBranch {
                field: source.clone(),
                target: target.clone(),
                role: "record_child_collection",
                predicate: json!({"source_encoding":if single{"object"}else{"object_array"},"target_encoding":if g.scalar{"object"}else{"object_array"},
                    "transformation":"construct_typed_child_records","empty_collection":if single{Value::Null}else{json!("preserved")}}),
            }];
            if let Some(r) = reference {
                own.push(RecordProjectionBranch{field:source.clone(),target:format!("{target_parent}.{}",r.field),role:"record_child_origin_reference",
                    predicate:json!({"reference_binding":r.binding,"source_encoding":if single{"object"}else{"object_array"},
                        "target_encoding":if single{"canonical_pointer"}else{"ordered_canonical_pointers"},
                        "transformation":"reference_to_source_owned_occurrences","points_to":target,
                        "empty_collection":if single{Value::Null}else{json!("preserved")}})});
            }
            for f in &g.fields {
                use crate::conversion::ObjectTextSourceEncoding::{JsonValue, TextArray};
                let predicate = match f.source_encoding {
                    TextArray => {
                        json!({"source_encoding":"ordered_text_array","target_encoding":"ordered_text_array","empty_collection":"preserved","physical_order":"source_array_order","equal_items":"preserved","max_items":4096})
                    }
                    JsonValue { max_bytes, .. } => json!({
                        "source_encoding":"json_value","target_encoding":"opaque_json_text",
                        "transformation":"encode_opaque_exact_json_text","max_bytes":max_bytes,
                        "null":"encoded_as_json_text","number_tokens":"preserved","literal_keys":"preserved",
                        "payload_normalization":"not_certified","comparison":"exact_encoded_text"
                    }),
                    _ => json!({}),
                };
                own.push(RecordProjectionBranch {
                    field: format!("{source}.{}", f.source),
                    target: format!("{target}.{}", f.target),
                    role: "record_child_member",
                    predicate,
                });
            }
            for flag in &g.booleans {
                own.push(RecordProjectionBranch {
                    field: format!("{source}.{}", flag.source),
                    target: format!("{target}.{}", flag.target),
                    role: "record_child_boolean",
                    predicate: json!({"source_encoding":"boolean","target_encoding":"boolean","transformation":"copy_boolean"}),
                });
            }
            for pair in &g.timestamps {
                for (index, (leaf, destination)) in
                    pair.sources().into_iter().zip(pair.targets()).enumerate()
                {
                    own.push(RecordProjectionBranch {
                        field: format!("{source}.{leaf}"),
                        target: format!("{target}.{destination}"),
                        role: "record_child_timestamp",
                        predicate: owned_projection_metadata(
                            OwnedProjection::Timestamp(pair, index),
                            &source,
                        ),
                    });
                }
            }
            if embedded {
                let objects =
                    anchored_linked_export::scalar_object_branches(&own, &source, &target);
                own.extend(objects.into_iter().map(|mut branch| {
                    branch.predicate["scalar_object_owner_path"] = json!(source);
                    branch.predicate["target_encoding"] =
                        json!("flattened_members_of_constructed_child");
                    branch
                }));
            }
            own.extend(anchored_integer_branches(
                &g.integers,
                &source,
                &target,
                true,
            ));
            anchored_linked_export::enumeration_branches(
                &g.enumerations,
                &source,
                &target,
                &mut own,
            );
            anchored_linked_export::url_branches(&g.urls, &source, &target, &mut own);
            if g.source_record == "auth_factor"
                && g.source_collection == "idp.auth_factors"
                && g.fields
                    .iter()
                    .any(|field| field.source == "device.uid" && field.target == "device.uid")
            {
                let owner = format!("{source}.device");
                own.push(RecordProjectionBranch {
                    field: owner.clone(),
                    target: format!("{target}.device"),
                    role: "record_child_reported_device",
                    predicate: json!({"source_encoding":"singleton_object","target_encoding":"singleton_object",
                        "scalar_object_owner_path":owner,"transformation":"project_typed_device_members",
                        "partial_object":true,"unconverted_members":"reported_by_occurrence_path",
                        "required_members":["type_id"],
                        "required_witnesses":["ip","uid","name","hostname","instance_uid","interface_uid","interface_name"]}),
                });
            }
            if g.source_record == "auth_factor" && g.source_collection == "idp.auth_factors" {
                append_factor_device_objects(&mut own, &source, &target, &g.empty_objects);
            }
            if g.source_record == "policy"
                && source == "actor.idp.auth_factors.device.agent_list.policies"
                && ["name", "uid"].into_iter().all(|member| {
                    own.iter().any(|row| {
                        row.field == format!("{source}.group.{member}")
                            && row.target == format!("{target}.group.{member}")
                    })
                })
            {
                let field = format!("{source}.group");
                own.push(RecordProjectionBranch {
                    field: field.clone(),
                    target: format!("{target}.group"),
                    role: "record_child_policy_group",
                    predicate: json!({"source_encoding":"singleton_object","target_encoding":"singleton_object",
                        "scalar_object_owner_path":field,"transformation":"project_typed_policy_group_members",
                        "required_witnesses":["name","uid"],"unconverted_members":"reported_by_occurrence_path"}),
                });
            }
            for mut branch in own {
                branch.predicate["child_ancestry"] = json!(chain);
                output.push(branch);
            }
            anchored_linked_export::branches(
                &g.linked_records,
                (&g.source_record, &source),
                &target,
                &chain,
                output,
            );
            branches(&g.children, &source, &target, &chain, embedded, output);
        }
    }
}
fn append_factor_device_objects(
    rows: &mut Vec<RecordProjectionBranch>,
    source: &str,
    target: &str,
    empty_objects: &BTreeMap<String, String>,
) {
    for (role, required, witnesses, partial) in [
        ("container", &[][..], &["uid", "name"][..], true),
        (
            "container.hash",
            &["algorithm_id", "value"][..],
            &[][..],
            false,
        ),
        ("container.image", &["uid"][..], &[][..], true),
        ("image", &["uid"][..], &[][..], true),
        ("org", &[][..], &["name", "uid"][..], false),
        ("os", &["name", "type_id"][..], &[][..], false),
        ("pool", &[][..], &["name", "uid"][..], false),
        ("hw_info", &[][..], &[][..], false),
        ("hw_info.desktop_display", &[][..], &[][..], false),
        ("hw_info.keyboard_info", &[][..], &[][..], false),
        ("owner.account", &[][..], &["name", "uid"][..], true),
        ("owner.org", &[][..], &["name", "uid"][..], false),
        ("owner", &[][..], &["account", "name", "uid"][..], true),
    ] {
        let field = format!("{source}.device.{role}");
        let destination = format!("{target}.device.{role}");
        if !rows.iter().any(|row| {
            row.field
                .strip_prefix(&field)
                .is_some_and(|suffix| suffix.starts_with('.'))
                && row
                    .target
                    .strip_prefix(&destination)
                    .is_some_and(|suffix| suffix.starts_with('.'))
        }) || !required.iter().chain(witnesses).all(|leaf| {
            rows.iter().any(|row| {
                row.field == format!("{field}.{leaf}")
                    && row.target == format!("{destination}.{leaf}")
            })
        }) {
            continue;
        }
        rows.push(RecordProjectionBranch {
            field: field.clone(),
            target: destination,
            role: "record_child_reported_device_object",
            predicate: json!({"source_encoding":"singleton_object","target_encoding":"singleton_object",
                "scalar_object_owner_path":field,"transformation":"project_typed_device_members",
                "partial_object":partial,"unconverted_members":"reported_by_occurrence_path",
                "required_members":required,"required_witnesses":witnesses,
                "empty_object": if empty_objects.contains_key(&format!("device.{role}")) { "preserved" } else { "refused" }}),
        });
    }
}
pub(super) fn metadata(
    group: &AnchoredRecordGroup,
    branch: &RecordProjectionBranch,
    source: &Value,
    metadata: &mut Value,
) -> Result<(), Error> {
    if group.children.is_empty() {
        return Ok(());
    }
    metadata["children"] = json!(group.children);
    metadata["max_child_depth"] = json!(4);
    metadata["max_child_declarations"] = json!(16);
    metadata["record_limit_scope"] = json!("entire_constructed_record_tree");
    metadata_from_parent(
        &group.source_record,
        "child_ancestry",
        branch,
        source,
        metadata,
    )
}

pub(super) fn metadata_from_parent(
    parent: &str,
    ancestry: &str,
    branch: &RecordProjectionBranch,
    source: &Value,
    metadata: &mut Value,
) -> Result<(), Error> {
    let Some(chain) = branch.predicate.get(ancestry) else {
        return Ok(());
    };
    let mut chain = chain
        .as_array()
        .ok_or_else(|| invalid("child source ancestry missing"))?
        .clone();
    let mut parent = parent.to_owned();
    for step in &mut chain {
        let owner = step["source_record"]
            .as_str()
            .ok_or_else(|| invalid("child source owner missing"))?
            .to_owned();
        let field = if step["source_form"] == "singleton" && step["target_scalar"] != true {
            &step["source_singleton"]["field"]
        } else {
            &step["source_collection"]
        };
        let field = field
            .as_str()
            .ok_or_else(|| invalid("child source collection missing"))?;
        let source_parent = step["source_parent"]
            .as_str()
            .ok_or_else(|| invalid("child source parent path missing"))?;
        let owners = scalar_owners(source, &parent, source_parent, field)?;
        let scope = owners
            .last()
            .and_then(|owner| owner["object"].as_str())
            .unwrap_or(&parent);
        let name = field
            .rsplit('.')
            .next()
            .ok_or_else(|| invalid("child source path empty"))?;
        let attribute = &source["objects"][scope]["attributes"][name];
        if !owners.is_empty() {
            step["source_containers"] = json!(owners);
        }
        let record = &source["objects"][&owner];
        let attrs = record["attributes"]
            .as_object()
            .ok_or_else(|| invalid("child source attributes missing"))?;
        let required: Vec<_> = attrs
            .iter()
            .filter(|(_, a)| a["requirement"] == "required")
            .map(|(name, _)| name)
            .collect();
        step["source_form_deprecated"] =
            attribute.get("@deprecated").cloned().unwrap_or(Value::Null);
        step["source_record_constraints"] =
            record.get("constraints").cloned().unwrap_or(Value::Null);
        step["required_record_members"] = json!(required);
        parent = owner;
    }
    if branch.role == "record_child_member" {
        let last = chain
            .last()
            .ok_or_else(|| invalid("child member owner missing"))?;
        let target = last["target_collection"]
            .as_str()
            .ok_or_else(|| invalid("child target collection missing"))?;
        let member = last["members"]
            .as_array()
            .and_then(|members| {
                members.iter().find(|m| {
                    m["target"]
                        .as_str()
                        .is_some_and(|field| format!("{target}.{field}") == branch.target)
                })
            })
            .and_then(|m| m["source"].as_str())
            .ok_or_else(|| invalid("child member declaration missing"))?;
        let owner = last["source_record"]
            .as_str()
            .ok_or_else(|| invalid("child record missing"))?;
        let prefix = branch
            .field
            .strip_suffix(&format!(".{member}"))
            .ok_or_else(|| invalid("child member path differs"))?;
        let owners = scalar_owners(source, owner, prefix, member)?;
        if !owners.is_empty() {
            metadata["member_source_owners"] = json!(owners);
        }
    }
    metadata[ancestry] = json!(chain);
    Ok(())
}
pub(super) fn scalar_owners<'a>(
    source: &'a Value,
    mut owner: &'a str,
    prefix: &str,
    member: &str,
) -> Result<Vec<Value>, Error> {
    let mut parent = prefix.to_owned();
    let mut result = Vec::new();
    let parts: Vec<_> = member.split('.').collect();
    let (_, parents) = parts
        .split_last()
        .ok_or_else(|| invalid("member path empty"))?;
    for name in parents {
        let attr = &source["objects"][owner]["attributes"][*name];
        owner = attr["object_type"]
            .as_str()
            .ok_or_else(|| invalid("member source owner missing"))?;
        parent.push('.');
        parent.push_str(name);
        let child = &source["objects"][owner];
        let attrs = child["attributes"]
            .as_object()
            .ok_or_else(|| invalid("member attributes missing"))?;
        let required: Vec<_> = attrs
            .iter()
            .filter(|(_, a)| a["requirement"] == "required")
            .map(|(name, _)| name)
            .collect();
        result.push(json!({"path":parent,"object":owner,"required_when_parent_present":attr["requirement"]=="required","required_members":required,"constraints":child.get("constraints")}));
    }
    Ok(result)
}
