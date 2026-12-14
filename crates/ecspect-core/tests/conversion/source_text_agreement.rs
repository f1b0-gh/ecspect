//! Source coexistence is authored, exact and occurrence-local, not inferred from deprecation.
use super::*;

fn guarded() -> Result<(Fixture, Value), Error> {
    let (f, mut spec) = fixture()?;
    spec["rules"][0]["reference_route"]["source_text_agreements"] = json!([
        {"left":["app_uid"],"right":["application","uid"]},
        {"left":["app_name"],"right":["application","name"]}
    ]);
    Ok((f, spec))
}

#[test]
fn declared_agreement_preserves_absence_equal_text_and_replay() -> Result<(), Error> {
    let (f, spec) = guarded()?;
    let plan = f.compile(&spec)?;
    for application in [
        None,
        Some(json!({"uid":"client-7","name":"Client Ω"})),
        Some(json!({"uid":"client-7"})),
        Some(json!({"name":"Client Ω"})),
    ] {
        let (mut raw, context) = documents();
        if let Some(application) = application {
            raw["actor"]["application"] = application;
        }
        let mut expected = context.clone();
        expected["service"][1]["name"] = json!("Client Ω");
        assert_eq!(project(&plan, &raw, &context)?, Some(expected.clone()));
        assert_eq!(project(&plan, &raw, &expected)?, Some(expected));
    }
    Ok(())
}

#[test]
fn declared_agreement_refuses_conflict_null_and_invalid_shapes_atomically() -> Result<(), Error> {
    let (f, spec) = guarded()?;
    let plan = f.compile(&spec)?;
    for application in [
        json!({"uid":"foreign","name":"Client Ω"}),
        json!({"uid":"client-7","name":"Different client"}),
        json!({"uid":"client-7","name":"Client Ω "}),
        json!({"uid":null}),
        json!({"name":42}),
        json!({"name":[]}),
        Value::Null,
        json!("not an object"),
        json!([]),
        json!([{"uid":"client-7"}]),
    ] {
        let (mut raw, context) = documents();
        raw["actor"]["application"] = application;
        assert!(project(&plan, &raw, &context)?.is_none());
    }
    // Validation is not skipped merely because this rule has no value to write.
    let (mut raw, mut context) = documents();
    raw["actor"] = json!({"app_uid":"client-7","application":{"uid":"foreign"}});
    context["event"]["ecspect"]["actor_observation"][1] = json!({
        "application_ref":"/service/1","app_uid_ref":"/service/1/id"
    });
    assert!(project(&plan, &raw, &context)?.is_none());
    Ok(())
}

#[test]
fn agreements_require_declared_bounded_distinct_scalar_text_paths() -> Result<(), Error> {
    let (f, original) = guarded()?;
    f.compile(&original)?;
    for agreements in [
        json!([{"left":[],"right":["application","uid"]}]),
        json!([{"left":["app_uid"],"right":["missing"]}]),
        json!([{"left":["app_uid"],"right":["application"]}]),
        json!([{"left":["app_uid"],"right":["app_uid"]}]),
        json!([{"left":["app_uid"],"right":["application","uid"]},
               {"left":["application","uid"],"right":["app_uid"]}]),
        json!([{"left":["app_uid"],"right":["application.uid"]}]),
        json!([{"left":["app_uid"],"right":["a","b","c","d","e","f","g","h","i"]}]),
        json!([{"left":["app_uid"],"right":["application","uid"],"trim":true}]),
    ] {
        let mut spec = original.clone();
        spec["rules"][0]["reference_route"]["source_text_agreements"] = agreements;
        assert!(f.compile(&spec).is_err());
    }
    Ok(())
}
