//! Real catalogue contracts: identity alternatives and role/occurrence boundaries.
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    validation::{Selection, ValidationPlan},
};
use serde_json::{Value, json};
use std::{fs, path::PathBuf};

fn remove(value: &mut Value, parent: &str, key: &str) -> Result<(), Error> {
    value
        .pointer_mut(parent)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| Error::Invalid(format!("fixture parent {parent}")))?
        .remove(key);
    Ok(())
}

fn check(plan: &ValidationPlan, input: &Value, accepted: bool, label: &str) -> Result<(), Error> {
    let report = plan.validate_raw(&serde_json::to_vec(input)?)?;
    assert_eq!(
        report.structure_valid(),
        accepted,
        "{label}: {}",
        serde_json::to_string(&report)?
    );
    Ok(())
}

#[test]
#[ignore = "outside delivery scope: aviation and Unmanned Systems; retained historical source only"]
fn aerial_subjects_keep_identity_alternatives_and_occurrence_ownership() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let mut selections: Vec<_> = ["airborne_broadcast", "drone_flight"]
        .into_iter()
        .map(|class| Selection::Event {
            definition: format!("events/aviation/{class}"),
            activity: "capture".into(),
            profiles: vec![],
        })
        .collect();
    selections.push(Selection::Record {
        definition: "records/unclassified".into(),
    });
    let plans = ValidationPlan::compile_many(&catalogue, &selections)?;
    let independent: Value = serde_json::from_slice(&fs::read(
        root.join("fixtures/original-size-special/aircraft-context.json"),
    )?)?;
    for (class, plan) in ["airborne_broadcast", "drone_flight"]
        .into_iter()
        .zip(&plans)
    {
        let mut input = independent.clone();
        input["ecspect"]["class"] = json!(class);
        input["ecspect"]["activity"] = json!("capture");
        check(
            plan,
            &input,
            true,
            "named aircraft, named operator, endpoint by domain",
        )?;
        let mut empty_name = input.clone();
        empty_name["entity"]["name"] = json!("");
        check(
            plan,
            &empty_name,
            false,
            "empty aircraft name is not an identity",
        )?;
        for (field, pointer, payload) in [
            (
                "serial_number_ref",
                "/device/serial_number",
                json!({"device":{"serial_number":"test-serial"}}),
            ),
            (
                "uid_ref",
                "/entity/raw/uid",
                json!({"entity":{"raw":{"uid":"test-session-id"}}}),
            ),
            (
                "alternate_uid_ref",
                "/entity/raw/uid_alt",
                json!({"entity":{"raw":{"uid_alt":"test-alternate-id"}}}),
            ),
        ] {
            let mut alternate = input.clone();
            remove(&mut alternate, "", "entity")?;
            alternate["event"]["ecspect"]["aviation"]["aircraft"] = json!({field:pointer});
            for (key, value) in payload
                .as_object()
                .ok_or_else(|| Error::Invalid("fixture object".into()))?
            {
                alternate[key] = value.clone();
            }
            check(plan, &alternate, true, field)?;
            let mut empty = alternate.clone();
            *empty
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid(format!("missing identity fixture {pointer}")))? =
                json!("");
            check(
                plan,
                &empty,
                false,
                &format!("empty aircraft identity {field}"),
            )?;
            alternate["event"]["ecspect"]["aviation"]["aircraft"][field] = json!("/user/name");
            check(
                plan,
                &alternate,
                false,
                "identity reference must target the right field",
            )?;
        }
        let mut uid = input.clone();
        uid["user"] = json!({"id":"operator-id"});
        uid["event"]["ecspect"]["user_source_observation"][0]["user"] =
            json!({"binding":"native_user","user_ref":"/user","uid_ref":"/user/id"});
        check(plan, &uid, true, "operator identified without name")?;
        let mut cloud_account = input.clone();
        remove(&mut cloud_account, "", "user")?;
        cloud_account["cloud"] = json!({"account":{"id":["operator-account"]},"ecspect":{"account":{"identity_layout":"uid"}}});
        cloud_account["event"]["ecspect"]["user_source_observation"][0]["user"] = json!({"binding":"observed_identifiers","account":{"identity_layout":"associated_cloud_account","cloud_account_ref":"/cloud"}});
        check(
            plan,
            &cloud_account,
            true,
            "operator through an independently qualified cloud account",
        )?;
        remove(&mut cloud_account, "/cloud/account", "id")?;
        check(
            plan,
            &cloud_account,
            false,
            "account association without identity",
        )?;
        let mut by_ip = input.clone();
        by_ip["destination"] = json!({"ip":"192.0.2.17"});
        by_ip["ecspect"]["target"]["endpoint_observation"][0] = json!({
            "source_kind":"network_endpoint", "native_scope":"destination", "native_ref":"/destination", "ip_ref":"/destination/ip"
        });
        check(plan, &by_ip, true, "destination identified by IP")?;
        for (parent, key) in [
            ("/event/ecspect/aviation", "aircraft"),
            ("/event/ecspect/aviation/aircraft", "name_ref"),
            ("/event/ecspect/aviation", "operator_ref"),
            ("/event/ecspect/user_source_observation/0/user", "name_ref"),
            ("/user", "name"),
            ("/entity", "name"),
        ] {
            let mut invalid = input.clone();
            remove(&mut invalid, parent, key)?;
            check(plan, &invalid, false, &format!("missing {parent}/{key}"))?;
        }
        for (pointer, value) in [
            (
                "/event/ecspect/user_source_observation/0/context",
                json!("device_owner"),
            ),
            (
                "/event/ecspect/user_source_observation/0/parent_ref",
                json!("/entity"),
            ),
            (
                "/event/ecspect/aviation/operator_ref",
                json!("/event/ecspect/user_source_observation/1"),
            ),
            (
                "/event/ecspect/aviation/destination_endpoint_ref",
                json!("/destination"),
            ),
            (
                "/ecspect/target/endpoint_observation/0/native_scope",
                json!("source"),
            ),
            ("/event/kind", json!("asset")),
        ] {
            let mut invalid = input.clone();
            *invalid
                .pointer_mut(pointer)
                .ok_or_else(|| Error::Invalid(format!("fixture pointer {pointer}")))? = value;
            check(plan, &invalid, false, pointer)?;
        }
        let mut orphan = input.clone();
        let observation = orphan["event"]["ecspect"]["user_source_observation"][0].clone();
        orphan["event"]["ecspect"]["user_source_observation"]
            .as_array_mut()
            .ok_or_else(|| Error::Invalid("fixture array".into()))?
            .push(observation);
        check(plan, &orphan, false, "unreferenced operator occurrence")?;
        let mut no_destination = input.clone();
        remove(
            &mut no_destination,
            "/event/ecspect/aviation",
            "destination_endpoint_ref",
        )?;
        remove(&mut no_destination, "", "destination")?;
        remove(&mut no_destination, "/ecspect", "target")?;
        check(
            plan,
            &no_destination,
            class == "airborne_broadcast",
            "destination requirement belongs to source class",
        )?;
    }
    let old_plan = plans
        .last()
        .ok_or_else(|| Error::Invalid("unclassified plan missing".into()))?;
    let unclassified = json!({"@timestamp":"2026-11-20T12:00:00Z", "event":{"dataset":"qualification.original_size.special"},
        "ecspect":{"normalization":{"unmapped":[{"source_field":"activity_id","reason":"unknown_value"}]}}});
    check(
        old_plan,
        &unclassified,
        true,
        "ordinary unclassified context remains admitted",
    )?;
    let mut wrongly_reused = independent;
    wrongly_reused["ecspect"]["normalization"] = unclassified["ecspect"]["normalization"].clone();
    check(
        old_plan,
        &wrongly_reused,
        false,
        "new operator role is not implicitly admitted by old selections",
    )?;
    Ok(())
}
