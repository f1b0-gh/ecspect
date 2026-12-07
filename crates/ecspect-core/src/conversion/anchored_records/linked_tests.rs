use super::*;
use serde_json::json;

fn declaration() -> Result<Value, Error> {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/conversion/email-classification/declaration.json"
    ))?;
    let mut group = fixture["anchored_record_groups"][0].clone();
    group["linked_records"] = json!([{
        "source":"policy", "source_record":"policy", "target_collection":"entity.target",
        "scope":["ecspect.context.role","classification_policy"],
        "binding":"ecspect.target.email_classification_policy_link",
        "owner_endpoint":"classification_ref", "target_endpoint":"policy_ref",
        "fields":[{"source":"name","target":"name"}],
        "identity":{"kind":"separate","target":"id","numeric_target":"raw.uid_numeric"},
        "linked_records":[{
            "source":"group", "source_record":"group", "target_collection":"group",
            "scope":["ecspect.context.role","policy_group"],
            "binding":"ecspect.target.classification_policy_group_link",
            "owner_endpoint":"policy_ref", "target_endpoint":"group_ref",
            "fields":[{"source":"name","target":"name"}]
        }]
    }]);
    Ok(group)
}

#[test]
fn linked_declarations_own_pools_and_bindings_across_depths() -> Result<(), Error> {
    let value = declaration()?;
    let group: AnchoredRecordGroup = serde_json::from_value(value.clone())?;
    group.check()?;
    for target in [
        "entity.target",
        "group",
        "ecspect.target.email_classification_policy_link",
        "ecspect.target.classification_policy_group_link",
    ] {
        assert!(group.owned_paths().iter().any(|path| path == target));
    }
    let mut overlap = value;
    overlap["linked_records"][0]["linked_records"][0]["target_collection"] = json!("entity.target");
    let group: AnchoredRecordGroup = serde_json::from_value(overlap)?;
    assert!(group.check().is_err());
    Ok(())
}

#[test]
fn linked_declarations_refuse_overlapping_member_ancestry() -> Result<(), Error> {
    let valid = declaration()?;
    let group: AnchoredRecordGroup = serde_json::from_value(valid.clone())?;
    group.check()?;
    for field in [
        json!({"source":"uid", "target":"unclaimed"}),
        json!({"source":"desc", "target":"raw"}),
        json!({"source":"desc", "target":"ecspect.context"}),
        json!({"source":"group", "target":"unclaimed"}),
    ] {
        let mut bad = valid.clone();
        bad["linked_records"][0]["fields"]
            .as_array_mut()
            .ok_or_else(|| invalid("test declaration fields are missing"))?
            .push(field);
        let group: AnchoredRecordGroup = serde_json::from_value(bad)?;
        assert!(group.check().is_err());
    }
    Ok(())
}

fn dotted_source() -> Result<(AnchoredRecordGroup, Value), Error> {
    let mut value = declaration()?;
    let policy = &mut value["linked_records"][0];
    policy["fields"] = json!([
        {"source":"group.name","target":"name"},
        {"source":"group.uid","target":"id"}
    ]);
    policy["identity"] = Value::Null;
    policy["linked_records"] = json!([]);
    let mut reference: Value = serde_json::from_str(include_str!(
        "../../../../../fixtures/conversion/email-classification/source-presence.json"
    ))?;
    reference["classes"] = json!({
        "email_activity":{"uid":4009,"attributes":{
            "email":{"type":"object_t","object_type":"email","requirement":"required"}
        }}
    });
    reference["objects"]["policy"] = json!({
        "attributes":{"group":{
            "type":"object_t","object_type":"group","requirement":"optional","description":"Policy group"
        }}
    });
    reference["objects"]["group"] = json!({
        "constraints":{"at_least_one":["name","uid"]},
        "attributes":{
            "name":{"type":"string_t","requirement":"recommended","description":"Group name"},
            "uid":{"type":"string_t","requirement":"recommended","description":"Group UID"}
        }
    });
    Ok((serde_json::from_value(value)?, reference))
}

#[test]
fn linked_fields_project_dotted_scalar_members_with_nested_reports() -> Result<(), Error> {
    let (group, reference) = dotted_source()?;
    group.check()?;
    let linked = &group.linked_records[0];
    let record_path = group.source_path();
    linked::Prepared::compile(
        linked,
        (&group.source_record, &record_path),
        &group.target_path(),
        &reference,
        "email_activity",
        &[],
    )?;
    let source_path = format!("{record_path}.policy");
    let members = ["group.name", "group.uid"];
    let prepared = fields::Prepared::compile_members(
        &linked.fields,
        &linked.source_record,
        &source_path,
        &members,
        &reference,
        "email_activity",
    )?;
    let source = RawDocument::parse(
        br#"{"group":{"name":"listed","extra":"reported"},"group.name":"literal"}"#,
    )?;
    let mut values = Map::new();
    let mut pairs = Vec::new();
    let mut budget = BUDGET;
    prepared
        .build_fields(
            &linked.fields,
            source.root(),
            ("/source/policy", "/entity/target/0"),
            (&mut values, &mut pairs),
            &mut budget,
        )
        .map_err(|_| invalid("dotted projection refused"))?;
    assert_eq!(values, Map::from_iter([("name".into(), json!("listed"))]));
    let [pair] = pairs.as_slice() else {
        return Err(invalid("expected one projected source path"));
    };
    assert_eq!(pair.source, "/source/policy/group/name");
    assert_eq!(pair.target, "/entity/target/0/name");

    let mut unconverted = Vec::new();
    fields::unconverted_members(
        &members,
        source.root(),
        "",
        "/source/policy",
        &mut unconverted,
        &mut budget,
    )
    .map_err(|_| invalid("dotted unconverted reporting refused"))?;
    assert_eq!(
        unconverted,
        ["/source/policy/group/extra", "/source/policy/group.name"]
    );

    let mut descriptions = BTreeMap::new();
    linked::descriptions(
        &group.linked_records,
        &group.source_record,
        &record_path,
        &reference,
        &mut descriptions,
    )?;
    assert_eq!(
        descriptions
            .get("email.data_classifications.policy.group.name")
            .map(String::as_str),
        Some("Group name")
    );
    Ok(())
}

#[test]
fn linked_fields_refuse_invalid_scalar_ancestry_or_an_overlapping_link() -> Result<(), Error> {
    let (mut group, reference) = dotted_source()?;
    group.check()?;
    for (attribute, value) in [("is_array", json!(true)), ("type", json!("string_t"))] {
        let mut changed = reference.clone();
        changed["objects"]["policy"]["attributes"]["group"][attribute] = value;
        let linked = &group.linked_records[0];
        assert!(
            linked::Prepared::compile(
                linked,
                (&group.source_record, &group.source_path()),
                &group.target_path(),
                &changed,
                "email_activity",
                &[],
            )
            .is_err(),
            "{attribute}",
        );
    }
    let existing = declaration()?;
    group.linked_records[0].linked_records =
        serde_json::from_value(existing["linked_records"][0]["linked_records"].clone())?;
    assert!(group.check().is_err());
    Ok(())
}

#[test]
fn linked_presence_constants_refuse_a_dotted_trigger() -> Result<(), Error> {
    let (mut group, _) = dotted_source()?;
    group.check()?;
    group.linked_records[0]
        .presence_constants
        .push(AnchoredLinkedConstant {
            source: "group.name".into(),
            target: "ecspect.policy.version".into(),
            value: "reported".into(),
        });
    assert!(group.check().is_err());
    Ok(())
}
