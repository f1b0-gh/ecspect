//! Additional admission boundaries: ambiguous paths and composed declarations.
use super::*;

#[test]
fn distinct_variants_with_the_same_path_are_not_an_explicit_branch() -> Result<(), Error> {
    let (f, _) = alternative_fixture()?;
    let path = f.0.join("catalogue/auth.ncl");
    let mut document = ecspect_core::evaluate(&path, None)?;
    document["schema"]["fields"]["service"]["variant"] = json!({
        "field":"id", "required":true, "cases":{"alpha":{}, "beta":{}}
    });
    document["schema"]["record_references"]["actor_name"]["target"] = json!({
        "root":"service", "variant":"alpha", "descend":[{"field":"name"}], "value_type":"string",
        "alternatives":[{"root":"service", "variant":"beta", "descend":[{"field":"name"}], "value_type":"string"}]
    });
    fs::write(path, nickel(&document)?)?;
    let Err(error) = native_plan(&f) else {
        return Err(Error::Invalid(
            "same-path alternatives were admitted by the native schema".into(),
        ));
    };
    assert!(
        error
            .to_string()
            .contains("inline alternatives must be disjoint"),
        "{error}"
    );
    Ok(())
}

#[test]
fn every_declaring_component_must_admit_the_selected_branch() -> Result<(), Error> {
    let (f, _) = alternative_fixture()?;
    let source = ecspect_core::evaluate(&f.0.join("catalogue/auth.ncl"), None)?;
    let path = f.0.join("catalogue/flags.ncl");
    let mut profile = ecspect_core::evaluate(&path, None)?;
    profile["schema"] = source["schema"].clone();
    profile["schema"]["fields"]["group"] =
        json!({"cardinality":"scalar", "fields":{"name":{"cardinality":"scalar"}}});
    for (first, accepted) in [("service", true), ("user", false)] {
        profile["schema"]["record_references"] = json!({"actor_name":{
            "source":{"root":"event.ecspect.actor_observation", "descend":[{"field":"app_name_ref"}]},
            "target":{"root":first,"descend":[{"field":"name"}],"value_type":"string",
                "alternatives":[{"root":"group","descend":[{"field":"name"}],"value_type":"string"}]}
        }});
        fs::write(&path, nickel(&profile)?)?;
        let plan = native_plan(&f)?;
        assert_eq!(
            NativeReferenceChain::compile(
                &plan,
                "event.ecspect.actor_observation",
                &[name_link("service", true)?]
            )
            .is_ok(),
            accepted
        );
    }
    Ok(())
}

#[test]
fn explicit_branch_requires_a_boolean_and_exact_source_binding() -> Result<(), Error> {
    for value in [json!("true"), json!(1), Value::Null] {
        let mut encoded = serde_json::to_value(name_link("service", false)?)?;
        encoded["select_alternative"] = value;
        assert!(serde_json::from_value::<NativeReferenceLink>(encoded).is_err());
    }
    let (f, _) = alternative_fixture()?;
    let plan = native_plan(&f)?;
    for (binding, reference) in [("absent", "app_name_ref"), ("actor_name", "app_uid_ref")] {
        let mut link = name_link("service", true)?;
        link.binding = binding.into();
        link.reference = reference.into();
        assert!(
            NativeReferenceChain::compile(&plan, "event.ecspect.actor_observation", &[link])
                .is_err()
        );
    }
    Ok(())
}
