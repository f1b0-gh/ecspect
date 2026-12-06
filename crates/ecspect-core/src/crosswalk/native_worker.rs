//! Short-lived native preparation for the audit's trusted evaluator process.
use super::{Error, invalid};
use crate::conversion::OcsfRelease;
use crate::{
    catalogue::Catalogue,
    conversion::{
        AnchoredRecordGroup, CloudOriginGroup, ConnectionRecordGroup, ConversionPlan,
        FreshRecordGroup, PeerRecordGroup, RecordGroup, ReferenceValueGroup, Route, Rule, Source,
        SourceOwnedGroup, registry,
    },
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::Path,
    process::{Command, Stdio},
};

const BATCH_ITEMS: usize = 4;
const RECEIPT_BYTES: usize = 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Prepared {
    pub identity: Value,
    pub routes: Vec<Route>,
    pub rules: Vec<Rule>,
    #[serde(default)]
    pub record_groups: Vec<RecordGroup>,
    #[serde(default)]
    pub reference_value_groups: Vec<ReferenceValueGroup>,
    #[serde(default)]
    pub anchored_record_groups: Vec<AnchoredRecordGroup>,
    #[serde(default)]
    pub source_owned_groups: Vec<SourceOwnedGroup>,
    #[serde(default)]
    pub fresh_records: Option<FreshRecordGroup>,
    #[serde(default)]
    pub connection_records: Option<ConnectionRecordGroup>,
    #[serde(default)]
    pub peer_records: Option<PeerRecordGroup>,
    #[serde(default)]
    pub cloud_origin: Option<CloudOriginGroup>,
    pub source_descriptions: BTreeMap<String, String>,
}

/// Internal CLI protocol: compile all validation routes before reporting metadata.
/// This is a trusted same-binary worker receipt, not a signed attestation.
pub(super) fn compile(root: &Path, id: &str) -> Result<Value, Error> {
    let mut values = compile_many(root, &[id], OcsfRelease::V1_9_0)?;
    values
        .pop()
        .ok_or_else(|| invalid("missing native worker receipt"))
}

pub(super) fn compile_many(
    root: &Path,
    ids: &[&str],
    release: OcsfRelease,
) -> Result<Vec<Value>, Error> {
    batch_limit(ids)?;
    let catalogue = Catalogue::load(root)?;
    registry::load_many_for_release(&catalogue, ids, release)?
        .iter()
        .map(receipt)
        .collect()
}

fn receipt(plan: &ConversionPlan) -> Result<Value, Error> {
    let mut value = json!({"identity":plan.identity(),"routes":plan.routes(),"rules":plan.rules(),"source_descriptions":plan.source_descriptions()});
    if !plan.record_groups().is_empty() {
        value["record_groups"] = serde_json::to_value(plan.record_groups())?;
    }
    if !plan.reference_value_groups().is_empty() {
        value["reference_value_groups"] = serde_json::to_value(plan.reference_value_groups())?;
    }
    if !plan.anchored_record_groups().is_empty() {
        value["anchored_record_groups"] = serde_json::to_value(plan.anchored_record_groups())?;
    }
    if !plan.source_owned_groups().is_empty() {
        value["source_owned_groups"] = serde_json::to_value(plan.source_owned_groups())?;
    }
    if let Some(group) = plan.fresh_records() {
        value["fresh_records"] = serde_json::to_value(group)?;
    }
    if let Some(group) = plan.connection_records() {
        value["connection_records"] = serde_json::to_value(group)?;
    }
    if let Some(group) = plan.peer_records() {
        value["peer_records"] = serde_json::to_value(group)?;
    }
    if let Some(group) = plan.cloud_origin() {
        value["cloud_origin"] = serde_json::to_value(group)?;
    }
    if serde_json::to_vec(&value)?.len() > RECEIPT_BYTES {
        return Err(invalid("native worker receipt exceeds byte limit"));
    }
    Ok(value)
}

fn batch_limit(ids: &[&str]) -> Result<usize, Error> {
    if ids.is_empty()
        || ids.len() > BATCH_ITEMS
        || ids.iter().collect::<BTreeSet<_>>().len() != ids.len()
        || ids
            .iter()
            .any(|id| id.is_empty() || id.len() > 256 || id.chars().any(char::is_control))
    {
        return Err(invalid(
            "between 1 and 4 unique valid native worker IDs required",
        ));
    }
    // Compact JSON: brackets, commas and one final CLI newline.
    Ok(ids.len() * (RECEIPT_BYTES + 1) + 2)
}

fn decode_batch(bytes: &[u8], ids: &[&str]) -> Result<Vec<Value>, Error> {
    if bytes.len() > batch_limit(ids)? {
        return Err(invalid("native worker batch exceeds byte limit"));
    }
    // Bound original receipt spans before Value discards internal whitespace.
    let receipts: Vec<&serde_json::value::RawValue> = serde_json::from_slice(bytes)?;
    if receipts.len() != ids.len() {
        return Err(invalid("native worker receipt count differs"));
    }
    receipts
        .iter()
        .zip(ids)
        .map(|(raw, id)| {
            if raw.get().len() > RECEIPT_BYTES {
                return Err(invalid("native worker receipt exceeds byte limit"));
            }
            let value: Value = serde_json::from_str(raw.get())?;
            if value["identity"]["id"] != *id {
                return Err(invalid("native worker receipt order or identity differs"));
            }
            Ok(value)
        })
        .collect()
}

fn prepare_many(
    root: &Path,
    evaluator: &Path,
    ids: &[&str],
    release: OcsfRelease,
) -> Result<Vec<Value>, Error> {
    let limit = batch_limit(ids)?;
    let mut command = Command::new(evaluator);
    command.arg("crosswalk-native-prepare-batch").arg(root);
    if release != OcsfRelease::V1_9_0 {
        command.arg("--ocsf-version").arg(release.version());
    }
    let bytes = output_limit(command.args(ids), limit)?;
    decode_batch(&bytes, ids)
}

type PreparedBatch<'a> = (&'a [registry::Entry], Result<Vec<Value>, Error>);

pub(super) fn ordered_batches<'a>(
    entries: &'a [registry::Entry],
    root: &'a Path,
    evaluator: &'a Path,
    parallel: bool,
    release: OcsfRelease,
) -> impl Iterator<Item = PreparedBatch<'a>> + 'a {
    let width = if parallel {
        2 * BATCH_ITEMS
    } else {
        BATCH_ITEMS
    };
    entries.chunks(width).flat_map(move |window| {
        let (first, second) = window.split_at(window.len().min(BATCH_ITEMS));
        let prepare = |chunk: &[registry::Entry]| {
            let ids: Vec<_> = chunk.iter().map(|entry| entry.id.as_str()).collect();
            prepare_many(root, evaluator, &ids, release)
        };
        if second.is_empty() {
            return vec![(first, prepare(first))];
        }
        // Keep both results in registry order, including failures. The next
        // window starts only after the caller has consumed this one.
        std::thread::scope(|scope| {
            let follower = std::thread::Builder::new().spawn_scoped(scope, || prepare(second));
            let first_result = prepare(first);
            let second_result = match follower {
                Ok(handle) => handle
                    .join()
                    .map_err(|_| invalid("native worker thread failed"))
                    .and_then(|result| result),
                Err(error) => Err(Error::Io(error)),
            };
            vec![(first, first_result), (second, second_result)]
        })
    })
}

fn check_receipt(
    bytes: &[u8],
    declaration: &Value,
    id: &str,
    catalogue_sha: &str,
    rule_sha: &str,
    descriptions: &Value,
) -> Result<Value, Error> {
    if bytes.len() > RECEIPT_BYTES {
        return Err(invalid("native worker receipt exceeds byte limit"));
    }
    let value: Value = serde_json::from_slice(bytes)?;
    // Explicit false defaults and omitted defaults compile to the same rule.
    // Preserve the exact authored bytes through rule_sha; compare the worker's
    // typed rules to the same canonical representation, never discard policy.
    let authored_rules: Vec<Rule> = serde_json::from_value(declaration["rules"].clone())?;
    let expected_rules = serde_json::to_value(authored_rules)?;
    let authored_routes: Vec<Route> = serde_json::from_value(declaration["routes"].clone())?;
    let expected_routes = serde_json::to_value(authored_routes)?;
    let groups = authored_groups(declaration)?;
    let expected_groups = serde_json::to_value(&groups)?;
    let value_groups = authored_value_groups(declaration)?;
    let expected_value_groups = serde_json::to_value(&value_groups)?;
    let anchored_groups = authored_anchored_groups(declaration)?;
    let expected_anchored_groups = serde_json::to_value(&anchored_groups)?;
    let source_owned_groups = authored_source_owned_groups(declaration)?;
    let expected_source_owned_groups = serde_json::to_value(&source_owned_groups)?;
    let fresh = authored_fresh_records(declaration)?;
    let expected_fresh = serde_json::to_value(&fresh)?;
    let connection = authored_connection_records(declaration)?;
    let expected_connection = serde_json::to_value(&connection)?;
    let peer = authored_peer_records(declaration)?;
    let expected_peer = serde_json::to_value(&peer)?;
    let cloud = authored_cloud_origin(declaration)?;
    let expected_cloud = serde_json::to_value(&cloud)?;
    let identity = &value["identity"];
    if value.as_object().is_none_or(|v| {
        v.len()
            != 4 + usize::from(!groups.is_empty())
                + usize::from(!value_groups.is_empty())
                + usize::from(!anchored_groups.is_empty())
                + usize::from(!source_owned_groups.is_empty())
                + usize::from(fresh.is_some())
                + usize::from(connection.is_some())
                + usize::from(peer.is_some())
                + usize::from(cloud.is_some())
    }) || if groups.is_empty() {
        value.get("record_groups").is_some()
    } else {
        value["record_groups"] != expected_groups
    } || if value_groups.is_empty() {
        value.get("reference_value_groups").is_some()
    } else {
        value["reference_value_groups"] != expected_value_groups
    } || if anchored_groups.is_empty() {
        value.get("anchored_record_groups").is_some()
    } else {
        value["anchored_record_groups"] != expected_anchored_groups
    } || if source_owned_groups.is_empty() {
        value.get("source_owned_groups").is_some()
    } else {
        value["source_owned_groups"] != expected_source_owned_groups
    } || if fresh.is_none() {
        value.get("fresh_records").is_some()
    } else {
        value["fresh_records"] != expected_fresh
    } || if connection.is_none() {
        value.get("connection_records").is_some()
    } else {
        value["connection_records"] != expected_connection
    } || if peer.is_none() {
        value.get("peer_records").is_some()
    } else {
        value["peer_records"] != expected_peer
    } || if cloud.is_none() {
        value.get("cloud_origin").is_some()
    } else {
        value["cloud_origin"] != expected_cloud
    } || identity.as_object().is_none_or(|v| v.len() != 4)
        || identity["id"] != id
        || identity["catalogue_sha256"] != catalogue_sha
        || identity["rule_sha256"] != rule_sha
        || identity["source"] != declaration["source"]
        || value["routes"] != expected_routes
        || value["rules"] != expected_rules
        || value["source_descriptions"] != *descriptions
    {
        return Err(invalid(
            "native worker receipt identity or declaration differs",
        ));
    }
    Ok(value)
}

// Read at most the protocol bound + 1. Inherit diagnostics instead of buffering
// a second pipe; kill and reap on read failure/oversize, and reap all normal exits.
fn output_limit(command: &mut Command, limit: usize) -> Result<Vec<u8>, Error> {
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()?;
    let Some(stdout) = child.stdout.take() else {
        let _ = child.kill();
        child.wait()?;
        return Err(invalid("native worker stdout unavailable"));
    };
    let mut bytes = Vec::new();
    let read = stdout.take(limit as u64 + 1).read_to_end(&mut bytes);
    if read.is_err() || bytes.len() > limit {
        let _ = child.kill();
        child.wait()?;
        read?;
        return Err(invalid("native worker receipt exceeds byte limit"));
    }
    let status = child.wait()?;
    if !status.success() {
        return Err(invalid(format!(
            "native preparation worker failed ({status})"
        )));
    }
    Ok(bytes)
}

fn authored_groups(declaration: &Value) -> Result<Vec<RecordGroup>, Error> {
    match declaration.get("record_groups") {
        Some(value) => Ok(serde_json::from_value(value.clone())?),
        None => Ok(Vec::new()),
    }
}

fn authored_value_groups(declaration: &Value) -> Result<Vec<ReferenceValueGroup>, Error> {
    match declaration.get("reference_value_groups") {
        Some(value) => Ok(serde_json::from_value(value.clone())?),
        None => Ok(Vec::new()),
    }
}

fn authored_anchored_groups(declaration: &Value) -> Result<Vec<AnchoredRecordGroup>, Error> {
    match declaration.get("anchored_record_groups") {
        Some(value) => Ok(serde_json::from_value(value.clone())?),
        None => Ok(Vec::new()),
    }
}

fn authored_source_owned_groups(declaration: &Value) -> Result<Vec<SourceOwnedGroup>, Error> {
    match declaration.get("source_owned_groups") {
        Some(value) => Ok(serde_json::from_value(value.clone())?),
        None => Ok(Vec::new()),
    }
}

fn authored_fresh_records(declaration: &Value) -> Result<Option<FreshRecordGroup>, Error> {
    match declaration.get("fresh_records") {
        Some(Value::Null) => Err(invalid("fresh records cannot be null")),
        Some(v) => Ok(Some(serde_json::from_value(v.clone())?)),
        None => Ok(None),
    }
}

fn authored_connection_records(
    declaration: &Value,
) -> Result<Option<ConnectionRecordGroup>, Error> {
    match declaration.get("connection_records") {
        Some(Value::Null) => Err(invalid("connection records cannot be null")),
        Some(v) => Ok(Some(serde_json::from_value(v.clone())?)),
        None => Ok(None),
    }
}

fn authored_peer_records(declaration: &Value) -> Result<Option<PeerRecordGroup>, Error> {
    declaration
        .get("peer_records")
        .cloned()
        .map(serde_json::from_value::<PeerRecordGroup>)
        .transpose()
        .map_err(Into::into)
}

fn authored_cloud_origin(declaration: &Value) -> Result<Option<CloudOriginGroup>, Error> {
    declaration
        .get("cloud_origin")
        .cloned()
        .map(serde_json::from_value::<CloudOriginGroup>)
        .transpose()
        .map_err(Into::into)
}

pub(super) fn verify(
    value: &Value,
    id: &str,
    catalogue_sha: &str,
    declaration: &Value,
    rule_sha: &str,
    source: &Value,
) -> Result<Prepared, Error> {
    let rules: Vec<Rule> = serde_json::from_value(declaration["rules"].clone())?;
    let origin: Source = serde_json::from_value(declaration["source"].clone())?;
    let groups = authored_groups(declaration)?;
    let mut descriptions =
        crate::conversion::declaration_descriptions(&rules, &groups, source, &origin.class)?;
    descriptions.extend(crate::conversion::reference_value_descriptions(
        &authored_value_groups(declaration)?,
        source,
        &origin.class,
    )?);
    descriptions.extend(crate::conversion::anchored_record_descriptions(
        &authored_anchored_groups(declaration)?,
        source,
    )?);
    descriptions.extend(crate::conversion::source_owned_descriptions(
        &authored_source_owned_groups(declaration)?,
        source,
        &origin.class,
    )?);
    descriptions.extend(crate::conversion::fresh_record_descriptions(
        authored_fresh_records(declaration)?.as_ref(),
        source,
        &origin.class,
    )?);
    descriptions.extend(crate::conversion::connection_record_descriptions(
        authored_connection_records(declaration)?.as_ref(),
        source,
        &origin.class,
    )?);
    descriptions.extend(crate::conversion::peer_record_descriptions(
        authored_peer_records(declaration)?.as_ref(),
        source,
        &origin.class,
    )?);
    descriptions.extend(crate::conversion::cloud_origin::descriptions(
        authored_cloud_origin(declaration)?.as_ref(),
        source,
        &origin.class,
    )?);
    let value = check_receipt(
        &serde_json::to_vec(value)?,
        declaration,
        id,
        catalogue_sha,
        rule_sha,
        &serde_json::to_value(descriptions)?,
    )?;
    Ok(serde_json::from_value(value)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn example() -> (Value, Value, Value) {
        let declaration = json!({"id":"ocsf.example.size","source":{"version":"1.9.0","class":"example","class_uid":1,"nickel_sha256":"source"},"routes":[{"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}}],"rules":[{"operation":"identity_byte_count","source_field":"raw_data_size","target_path":"event.ecspect.original.size","target_object":"objects/size","meaning":"Original bytes"}]});
        let descriptions = json!({"raw_data_size":"Original bytes"});
        let receipt = json!({"identity":{"id":declaration["id"],"catalogue_sha256":"catalogue","rule_sha256":"rule","source":declaration["source"]},"routes":declaration["routes"],"rules":declaration["rules"],"source_descriptions":descriptions});
        (declaration, receipt, descriptions)
    }
    #[test]
    fn cloud_receipt_preserves_identity_meaning_and_presence() -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        let group = json!({"id":"event_origin_cloud","meaning":"Independent event origin"});
        declaration["cloud_origin"] = group.clone();
        receipt["cloud_origin"] = group;
        let check = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        check(&receipt)?;
        receipt["cloud_origin"]["meaning"] = json!("Inventory resource origin");
        assert!(check(&receipt).is_err());
        receipt["cloud_origin"] = Value::Null;
        assert!(check(&receipt).is_err());
        Ok(())
    }

    #[test]
    fn fresh_receipt_binds_root_policy_and_linked_members() -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        let records: Value = serde_json::from_slice(include_bytes!(
            "../../../../fixtures/conversion/whois/fresh-declaration.json"
        ))?;
        declaration["fresh_records"] =
            json!({"id":"fresh_whois","meaning":"separate source roots","records":records});
        receipt["fresh_records"] = declaration["fresh_records"].clone();
        let check = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        check(&receipt)?;
        for (pointer, value) in [
            ("/fresh_records/records/singleton_text_arrays", json!([])),
            (
                "/fresh_records/records/enumerations/0/preserved_codes",
                json!([1]),
            ),
            (
                "/fresh_records/records/linked_records/0/binding",
                json!("wrong"),
            ),
            (
                "/fresh_records/records/target_collection",
                json!("entity.target"),
            ),
            ("/fresh_records/meaning", json!("inferred owners")),
            ("/fresh_records", Value::Null),
        ] {
            let mut wrong = receipt.clone();
            *wrong
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("missing receipt test pointer"))? = value;
            assert!(check(&wrong).is_err(), "accepted changed {pointer}");
        }
        let mut missing = receipt.clone();
        missing
            .as_object_mut()
            .ok_or_else(|| invalid("receipt object missing"))?
            .remove("fresh_records");
        assert!(check(&missing).is_err());
        let (declaration, mut receipt, descriptions) = example();
        receipt["fresh_records"] = json!({});
        assert!(
            check_receipt(
                &serde_json::to_vec(&receipt)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err()
        );
        Ok(())
    }
    #[test]
    fn anchored_receipt_preserves_collection_identity_and_members() -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-http-headers/declaration.json"
        ))?;
        declaration["anchored_record_groups"] = fixture["anchored_record_groups"].clone();
        receipt["anchored_record_groups"] =
            serde_json::to_value(serde_json::from_value::<
                Vec<crate::conversion::AnchoredRecordGroup>,
            >(declaration["anchored_record_groups"].clone())?)?;
        let check = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        check(&receipt)?;
        for (pointer, value) in [
            (
                "/anchored_record_groups/0/source_collection",
                json!("other"),
            ),
            (
                "/anchored_record_groups/0/target_collection",
                json!("ecspect.other"),
            ),
            (
                "/anchored_record_groups/0/identity_link/binding",
                json!("other"),
            ),
            (
                "/anchored_record_groups/0/identity_link/owner",
                json!("process"),
            ),
            ("/anchored_record_groups/0/fields/0/target", json!("value")),
            (
                "/anchored_record_groups/0/meaning",
                json!("Changed meaning"),
            ),
            ("/anchored_record_groups", json!([])),
        ] {
            let mut wrong = receipt.clone();
            *wrong
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("test fixture pointer"))? = value;
            assert!(check(&wrong).is_err(), "accepted changed {pointer}");
        }
        let mut missing = receipt.clone();
        missing
            .as_object_mut()
            .ok_or_else(|| invalid("test receipt"))?
            .remove("anchored_record_groups");
        assert!(check(&missing).is_err());
        Ok(())
    }

    #[test]
    fn undeclared_anchored_receipt_groups_are_rejected() -> Result<(), Error> {
        let (declaration, mut receipt, descriptions) = example();
        for value in [json!([]), json!([{}]), Value::Null] {
            receipt["anchored_record_groups"] = value;
            assert!(
                check_receipt(
                    &serde_json::to_vec(&receipt)?,
                    &declaration,
                    "ocsf.example.size",
                    "catalogue",
                    "rule",
                    &descriptions
                )
                .is_err()
            );
        }
        Ok(())
    }

    #[test]
    fn anchored_receipt_checks_pinned_parent_and_member_meanings() -> Result<(), Error> {
        let declaration: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-http-headers/declaration.json"
        ))?;
        let source = json!({"objects":{
            "email":{"attributes":{"http_headers":{"description":"HTTP request/response headers"}}},
            "http_header":{"attributes":{
                "name":{"description":"Header name"},"value":{"description":"Header value"}
            }}
        }});
        let mut receipt = json!({
            "identity":{"id":declaration["id"],"source":declaration["source"],"catalogue_sha256":"catalogue","rule_sha256":"rule"},
            "routes":serde_json::to_value(serde_json::from_value::<Vec<Route>>(declaration["routes"].clone())?)?,
            "rules":[],
            "anchored_record_groups":serde_json::to_value(authored_anchored_groups(&declaration)?)?,
            "source_descriptions":{
                "email.http_headers":"HTTP request/response headers",
                "email.http_headers.name":"Header name","email.http_headers.value":"Header value"
            }
        });
        let id = "ocsf.email_activity.http_headers";
        let plan = verify(&receipt, id, "catalogue", &declaration, "rule", &source)?;
        assert_eq!(plan.anchored_record_groups.len(), 1);
        receipt["source_descriptions"]["email.http_headers"] = json!("Raw mail headers");
        assert!(verify(&receipt, id, "catalogue", &declaration, "rule", &source).is_err());
        assert!(
            verify(
                &receipt,
                id,
                "catalogue",
                &declaration,
                "rule",
                &json!({"objects":{}})
            )
            .is_err()
        );
        Ok(())
    }

    fn value_group() -> Result<Value, Error> {
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-addresses/declaration.json"
        ))?;
        Ok(fixture["reference_value_groups"][0].clone())
    }
    #[test]
    fn shared_pool_receipt_binds_owner_kind_and_presence() -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        let fixture: Value = serde_json::from_str(include_str!(
            "../../../../fixtures/conversion/email-originating-ip/declaration.json"
        ))?;
        declaration["reference_value_groups"] = fixture["reference_value_groups"].clone();
        receipt["reference_value_groups"] =
            serde_json::to_value(serde_json::from_value::<Vec<ReferenceValueGroup>>(
                declaration["reference_value_groups"].clone(),
            )?)?;
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        for pool in [
            json!({"owner":"email","kind":"native_ip"}),
            json!({"owner":"related","kind":"text"}),
            Value::Null,
        ] {
            let mut wrong = receipt.clone();
            wrong["reference_value_groups"][0]["shared_pool"] = pool;
            assert!(
                check_receipt(
                    &serde_json::to_vec(&wrong)?,
                    &declaration,
                    "ocsf.example.size",
                    "catalogue",
                    "rule",
                    &descriptions
                )
                .is_err()
            );
        }
        Ok(())
    }
    #[test]
    fn omitted_reference_value_group_cannot_certify_its_declaration() -> Result<(), Error> {
        let (mut declaration, receipt, descriptions) = example();
        declaration["reference_value_groups"] = json!([value_group()?]);
        assert!(
            check_receipt(
                &serde_json::to_vec(&receipt)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err(),
            "an omitted coordinated group must not certify its declaration"
        );
        Ok(())
    }
    #[test]
    fn reference_value_receipt_binds_roles_order_membership_identity_and_encoding()
    -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        declaration["reference_value_groups"] = json!([value_group()?]);
        receipt["reference_value_groups"] =
            serde_json::to_value(serde_json::from_value::<Vec<ReferenceValueGroup>>(
                declaration["reference_value_groups"].clone(),
            )?)?;
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        for (path, value) in [
            ("/id", json!("changed")),
            ("/meaning", json!("another meaning")),
            ("/source_path", json!("other")),
            ("/source_object", json!("other")),
            ("/source_identity", json!("other")),
            ("/anchor", json!("other")),
            ("/identity_link/binding", json!("other")),
            ("/identity_link/reference", json!("other")),
            ("/identity_link/owner", json!("other")),
            ("/identity_link/field", json!("other")),
            ("/members/0/source", json!("other")),
            ("/members/0/source_encoding", json!("array")),
            ("/members/0/target_field", json!("to.address")),
            ("/members/0/target_encoding", json!("scalar")),
            ("/members/0/reference", json!("other")),
            ("/members/0/binding", json!("other")),
            ("/memberships/0/member", json!("other")),
            ("/memberships/0/collection", json!("other")),
        ] {
            let mut changed = receipt.clone();
            *changed["reference_value_groups"][0]
                .pointer_mut(path)
                .ok_or_else(|| invalid("missing value group fixture path"))? = value;
            assert!(
                check_receipt(
                    &serde_json::to_vec(&changed)?,
                    &declaration,
                    "ocsf.example.size",
                    "catalogue",
                    "rule",
                    &descriptions
                )
                .is_err(),
                "{path}"
            );
        }
        let mut changed = receipt.clone();
        changed["reference_value_groups"][0]["members"]
            .as_array_mut()
            .ok_or_else(|| invalid("fixture members"))?
            .swap(0, 1);
        assert!(
            check_receipt(
                &serde_json::to_vec(&changed)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err()
        );
        // Explicit empty declarations keep the legacy receipt shape unchanged.
        let (mut declaration, receipt, descriptions) = example();
        declaration["reference_value_groups"] = json!([]);
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        Ok(())
    }
    #[test]
    fn reference_value_meanings_are_verified_against_the_source_owner() -> Result<(), Error> {
        let (mut declaration, mut receipt, _) = example();
        declaration["rules"] = json!([]);
        receipt["rules"] = json!([]);
        let group = value_group()?;
        declaration["reference_value_groups"] = json!([group.clone()]);
        receipt["reference_value_groups"] =
            serde_json::to_value(serde_json::from_value::<Vec<ReferenceValueGroup>>(
                declaration["reference_value_groups"].clone(),
            )?)?;
        let mut source = json!({"classes":{"example":{"uid":1,"attributes":{
            "email":{"type":"object_t","object_type":"email","requirement":"optional"}
        }}},"objects":{"email":{"attributes":{}}}});
        let mut meanings = serde_json::Map::new();
        for member in group["members"]
            .as_array()
            .ok_or_else(|| invalid("fixture members"))?
        {
            let name = member["source"]
                .as_str()
                .ok_or_else(|| invalid("fixture source"))?;
            let description = format!("Pinned meaning for {name}.");
            source["objects"]["email"]["attributes"][name] =
                json!({"type":"email_t","description":description});
            meanings.insert(format!("email.{name}"), json!(description));
        }
        receipt["source_descriptions"] = json!(meanings);
        verify(
            &receipt,
            "ocsf.example.size",
            "catalogue",
            &declaration,
            "rule",
            &source,
        )?;
        for description in [Value::Null, json!(" "), json!("Different native meaning.")] {
            let mut changed = source.clone();
            changed["objects"]["email"]["attributes"]["from"]["description"] = description;
            assert!(
                verify(
                    &receipt,
                    "ocsf.example.size",
                    "catalogue",
                    &declaration,
                    "rule",
                    &changed
                )
                .is_err()
            );
        }
        source["classes"]["example"]["attributes"]["email"]["object_type"] = json!("other");
        assert!(
            verify(
                &receipt,
                "ocsf.example.size",
                "catalogue",
                &declaration,
                "rule",
                &source
            )
            .is_err()
        );
        Ok(())
    }
    fn constructor() -> Value {
        json!({"id":"dns_records","meaning":"Construct source-ordered records and references.",
            "source_object":"dns_resource_record","target_owner":"ecspect.target.dns_supplementary_record","target_discriminator":"section",
            "fields":[{"source":"rdata","target":"data"},{"source":"ttl","target":"ttl_decimal","source_encoding":{"kind":"integer_decimal","max_bytes":32}}],
            "partitions":[{"source_path":"authority","tag":"authority","event_reference":"event.ecspect.dns.authority_refs"}]})
    }
    #[test]
    fn owned_group_source_meanings_are_required_and_resolved_from_the_pinned_owner()
    -> Result<(), Error> {
        let groups: Vec<RecordGroup> = serde_json::from_value(json!([constructor()]))?;
        let mut source = json!({"classes":{"example":{"uid":1,"attributes":{"authority":{"type":"object_t","object_type":"dns_resource_record","is_array":true,"requirement":"optional"}}}},
            "objects":{"dns_resource_record":{"attributes":{
                "rdata":{"type":"string_t","requirement":"required","description":"Reported resource data."},
                "ttl":{"type":"integer_t","requirement":"recommended","description":"Reported time to live."}}}}});
        let actual = crate::conversion::declaration_descriptions(&[], &groups, &source, "example")?;
        assert_eq!(
            json!(actual),
            json!({"authority.rdata":"Reported resource data.","authority.ttl":"Reported time to live."})
        );
        source["objects"]["dns_resource_record"]["attributes"]["rdata"]["description"] =
            Value::Null;
        assert!(
            crate::conversion::declaration_descriptions(&[], &groups, &source, "example").is_err()
        );
        Ok(())
    }
    #[test]
    fn omitted_owned_group_cannot_certify_an_authored_constructor() -> Result<(), Error> {
        let (mut declaration, receipt, descriptions) = example();
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        declaration["record_groups"] = json!([constructor()]);
        assert!(
            check_receipt(
                &serde_json::to_vec(&receipt)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err(),
            "a receipt dropping the constructor must not certify its declaration"
        );
        Ok(())
    }
    #[test]
    fn owned_group_receipt_binds_codec_order_paths_and_meaning() -> Result<(), Error> {
        let (mut declaration, mut receipt, descriptions) = example();
        declaration["record_groups"] = json!([constructor()]);
        receipt["record_groups"] = declaration["record_groups"].clone();
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        for (path, value) in [
            ("/record_groups/0/id", json!("other")),
            ("/record_groups/0/meaning", json!("Different meaning")),
            (
                "/record_groups/0/target_owner",
                json!("ecspect.target.other"),
            ),
            (
                "/record_groups/0/fields/1/source_encoding/max_bytes",
                json!(16),
            ),
            (
                "/record_groups/0/partitions/0/event_reference",
                json!("event.ecspect.other"),
            ),
            (
                "/record_groups/0/partitions/0/tag",
                json!("response_additional"),
            ),
        ] {
            let mut changed = receipt.clone();
            *changed
                .pointer_mut(path)
                .ok_or_else(|| invalid("fixture group path missing"))? = value;
            assert!(
                check_receipt(
                    &serde_json::to_vec(&changed)?,
                    &declaration,
                    "ocsf.example.size",
                    "catalogue",
                    "rule",
                    &descriptions
                )
                .is_err(),
                "{path}"
            );
        }
        let mut explicit_default = declaration.clone();
        explicit_default["record_groups"][0]["fields"][0]["source_encoding"] =
            json!({"kind":"text"});
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &explicit_default,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        Ok(())
    }
    #[test]
    fn fingerprint_receipt_binds_member_meanings_owners_paths_and_tables() -> Result<(), Error> {
        let (mut declaration, mut receipt, _) = example();
        let component = |stem: &str| {
            json!({
                "target_path":format!("ecspect.target.event.hash_{stem}"),
                "target_label_path":format!("event.ecspect.hash_unmapped.{stem}_label"),
                "target_unmapped_path":format!("event.ecspect.hash_unmapped.{stem}_code"),
                "known_values":[{"source_id":1,"target_value":"fixture"}]
            })
        };
        // This exercises receipt fidelity, not admission of a partial vocabulary.
        declaration["rules"] = json!([{
            "operation":"raw_data_fingerprint","source_field":"raw_data_hash","source_object":"fingerprint",
            "target_path":"event.hash","metadata_object":"objects/metadata","unmapped_object":"objects/unmapped",
            "algorithm":component("algorithm"),"encoding":component("encoding"),"serialization":component("serialization"),
            "meaning":"Reported original-event fingerprint"
        }]);
        let descriptions = json!({"raw_data_hash":"Original-event fingerprint","raw_data_hash.value":"Reported value",
            "raw_data_hash.algorithm_id":"Algorithm ID","raw_data_hash.algorithm":"Algorithm caption",
            "raw_data_hash.encoding_id":"Encoding ID","raw_data_hash.encoding":"Encoding caption",
            "raw_data_hash.serialization_id":"Serialization ID","raw_data_hash.serialization":"Serialization caption"});
        receipt["rules"] = declaration["rules"].clone();
        receipt["source_descriptions"] = descriptions.clone();
        let verify = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        verify(&receipt)?;
        for pointer in [
            "/rules/0/metadata_object",
            "/rules/0/unmapped_object",
            "/rules/0/target_path",
            "/rules/0/algorithm/target_path",
            "/rules/0/encoding/target_label_path",
            "/rules/0/serialization/target_unmapped_path",
            "/rules/0/algorithm/known_values/0/target_value",
            "/source_descriptions/raw_data_hash.value",
            "/source_descriptions/raw_data_hash.algorithm",
        ] {
            let mut altered = receipt.clone();
            *altered
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("fixture pointer missing"))? = json!("substituted");
            assert!(verify(&altered).is_err(), "accepted substituted {pointer}");
        }
        Ok(())
    }
    #[test]
    fn receipt_accepts_explicit_optional_label_default_but_not_changed_policy() -> Result<(), Error>
    {
        let (mut declaration, mut receipt, descriptions) = example();
        declaration["rules"] = json!([{
            "operation":"paired_enumeration","source_field":"status_id","source_label_field":"status",
            "target_path":"event.outcome","target_label_path":"event.ecspect.result.status_label",
            "target_unmapped_path":"event.ecspect.result.unmapped_status_code","target_object":"objects/result",
            "known_values":[{"source_id":1,"target_value":"success"},{"source_id":2,"target_value":"failure"}],
            "require_other_label":false,"target_validation":"all_contexts","meaning":"Observed activity outcome"
        }]);
        receipt["rules"] = declaration["rules"].clone();
        receipt["rules"][0]
            .as_object_mut()
            .ok_or_else(|| invalid("fixture rule"))?
            .remove("require_other_label");
        receipt["rules"][0]
            .as_object_mut()
            .ok_or_else(|| invalid("fixture rule"))?
            .remove("target_validation");
        let verify = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        verify(&receipt)?;
        for (field, value) in [
            ("require_other_label", json!(true)),
            ("target_validation", json!("supplied_context")),
            ("meaning", json!("Changed")),
            ("target_path", json!("event.action")),
        ] {
            let mut changed = receipt.clone();
            changed["rules"][0][field] = value;
            assert!(verify(&changed).is_err(), "changed {field}");
        }
        declaration["rules"][0]["target_validation"] = json!("supplied_context");
        assert!(
            check_receipt(
                &serde_json::to_vec(&receipt)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err()
        );
        receipt["rules"][0]["target_validation"] = json!("supplied_context");
        check_receipt(
            &serde_json::to_vec(&receipt)?,
            &declaration,
            "ocsf.example.size",
            "catalogue",
            "rule",
            &descriptions,
        )?;
        Ok(())
    }
    #[test]
    fn receipt_binds_exact_declaration_sources_and_identity() -> Result<(), Error> {
        let (declaration, receipt, descriptions) = example();
        let verify = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        verify(&receipt)?;
        for pointer in [
            "/identity/id",
            "/identity/catalogue_sha256",
            "/identity/rule_sha256",
            "/identity/source/class",
            "/identity/source/nickel_sha256",
            "/routes/0/target/definition",
            "/rules/0/meaning",
            "/source_descriptions/raw_data_size",
        ] {
            let mut bad = receipt.clone();
            *bad.pointer_mut(pointer)
                .ok_or_else(|| invalid("fixture pointer missing"))? = json!("changed");
            assert!(verify(&bad).is_err(), "{pointer}");
        }
        let mut extra = receipt.clone();
        extra["uncompiled"] = json!(true);
        assert!(verify(&extra).is_err());
        let mut missing = receipt.clone();
        missing
            .as_object_mut()
            .ok_or_else(|| invalid("fixture object missing"))?
            .remove("rules");
        assert!(verify(&missing).is_err());
        assert!(
            check_receipt(
                &vec![b' '; RECEIPT_BYTES + 1],
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions
            )
            .is_err()
        );
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn worker_refuses_failure_and_oversize_and_reaps_success() -> Result<(), Error> {
        assert_eq!(
            output_limit(
                Command::new("sh").args(["-c", "printf receipt"]),
                RECEIPT_BYTES
            )?,
            b"receipt"
        );
        assert!(
            output_limit(
                Command::new("sh").args(["-c", "printf partial; exit 7"]),
                RECEIPT_BYTES
            )
            .is_err()
        );
        // More than the protocol bound, including a writer that would otherwise block.
        assert!(
            output_limit(
                Command::new("sh").args(["-c", "exec head -c 2097152 /dev/zero"]),
                RECEIPT_BYTES
            )
            .is_err()
        );
        assert!(
            output_limit(
                &mut Command::new("/nonexistent/ecspect-native-worker"),
                RECEIPT_BYTES
            )
            .is_err()
        );
        Ok(())
    }
    // Removing ordered identity/count checks would accept another binding's result.
    #[test]
    fn batch_receipts_require_exact_order_count_and_individual_bounds() -> Result<(), Error> {
        let (_, first, _) = example();
        let mut second = first.clone();
        second["identity"]["id"] = json!("ocsf.example.second");
        let ids = ["ocsf.example.size", "ocsf.example.second"];
        let bytes = serde_json::to_vec(&json!([first, second]))?;
        let actual = decode_batch(&bytes, &ids)?;
        assert_eq!(actual.len(), 2);
        assert_eq!(actual[0]["identity"]["id"], ids[0]);
        assert_eq!(actual[1]["identity"]["id"], ids[1]);
        for bad in [
            json!([]),
            json!([first]),
            json!([second, first]),
            json!([first, first]),
            json!([first, second, first]),
            json!({"receipts":[first,second]}),
        ] {
            assert!(decode_batch(&serde_json::to_vec(&bad)?, &ids).is_err());
        }
        assert!(decode_batch(&bytes, &[]).is_err());
        assert!(decode_batch(&bytes, &[ids[0]; 5]).is_err());
        assert!(decode_batch(&bytes, &[ids[0]; 2]).is_err());
        assert!(decode_batch(&bytes, &[""]).is_err());
        let mut large = first.clone();
        large["source_descriptions"]["raw_data_size"] = json!("x".repeat(1024 * 1024));
        // This fits the two-receipt envelope but violates one receipt's bound.
        assert!(decode_batch(&serde_json::to_vec(&json!([large, second]))?, &ids).is_err());
        assert!(decode_batch(&vec![b' '; 2 * (1024 * 1024 + 1) + 3], &ids).is_err());
        Ok(())
    }

    // Batch framing must not weaken existing source/rule/route verification.
    #[test]
    fn batch_envelope_does_not_authorize_changed_declaration() -> Result<(), Error> {
        let (declaration, receipt, descriptions) = example();
        let ids = ["ocsf.example.size"];
        for pointer in [
            "/identity/catalogue_sha256",
            "/identity/rule_sha256",
            "/identity/source/class",
            "/routes/0/target/definition",
            "/rules/0/target_path",
            "/source_descriptions/raw_data_size",
        ] {
            let mut altered = receipt.clone();
            *altered
                .pointer_mut(pointer)
                .ok_or_else(|| invalid("test pointer"))? = json!("wrong");
            let values = decode_batch(&serde_json::to_vec(&json!([altered]))?, &ids)?;
            assert!(
                check_receipt(
                    &serde_json::to_vec(&values[0])?,
                    &declaration,
                    ids[0],
                    "catalogue",
                    "rule",
                    &descriptions
                )
                .is_err(),
                "{pointer}"
            );
        }
        Ok(())
    }
    #[test]
    fn final_review_receipt_limit_counts_internal_wire_whitespace() -> Result<(), Error> {
        let (_, first, _) = example();
        let mut second = first.clone();
        second["identity"]["id"] = json!("ocsf.example.second");
        let ids = ["ocsf.example.size", "ocsf.example.second"];
        let first = serde_json::to_string(&first)?;
        let second = serde_json::to_string(&second)?;
        for size in [RECEIPT_BYTES, RECEIPT_BYTES + 1] {
            let padded = format!("{{{}{}", " ".repeat(size - first.len()), &first[1..]);
            assert_eq!(padded.len(), size);
            let bytes = format!("[{padded},{second}]");
            assert!(bytes.len() <= batch_limit(&ids)?);
            assert_eq!(
                decode_batch(bytes.as_bytes(), &ids).is_ok(),
                size == RECEIPT_BYTES
            );
        }
        Ok(())
    }
    #[test]
    fn final_review_receipt_canonicalizes_routes_but_preserves_guards_and_pins() -> Result<(), Error>
    {
        let (mut declaration, receipt, descriptions) = example();
        declaration["routes"][0]["context"] = json!([]);
        declaration["routes"][0]["context_action"] = Value::Null;
        let verify = |value: &Value| {
            check_receipt(
                &serde_json::to_vec(value)?,
                &declaration,
                "ocsf.example.size",
                "catalogue",
                "rule",
                &descriptions,
            )
        };
        verify(&receipt)?;
        for (pointer, value) in [
            (
                "/routes/0/context",
                json!([{"predicate":"nonempty_text","path":"event.action"}]),
            ),
            ("/routes/0/context_action", json!("logon")),
            ("/identity/rule_sha256", json!("changed")),
        ] {
            let mut changed = receipt.clone();
            if pointer.starts_with("/routes") {
                changed["routes"][0][pointer
                    .rsplit('/')
                    .next()
                    .ok_or_else(|| invalid("test pointer"))?] = value;
            } else {
                changed["identity"]["rule_sha256"] = value;
            }
            assert!(verify(&changed).is_err());
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "source_owned_worker_tests.rs"]
mod source_owned_tests;

#[cfg(test)]
#[path = "connection_worker_tests.rs"]
mod connection_tests;
