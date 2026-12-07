use super::support::{Fixture, hash};
use ecspect_core::{
    Error,
    catalogue::Catalogue,
    dataset::DatasetPlan,
    packages::{TransitionPlan, prepare},
};
use serde_json::Value;
use std::fs;

const RAW: &str = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":9007199254740993}}},"opaque":{"literal.key":1e9999}}"#;
const COPIED: &str = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":9007199254740993}}},"opaque":{"literal.key":1e9999},"process":{"pid":9007199254740993}}"#;
const MOVED: &str = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{}}},"opaque":{"literal.key":1e9999},"process":{"pid":9007199254740993}}"#;

#[test]
fn ecs_extra_domains_block_custom_transition_before_any_edit() -> Result<(), Error> {
    let (_fixture, dataset) = plans("{required=true}", r#"{"process.pid"={required=true}}"#)?;
    // Add an unrelated ECS field without parsing/rounding the exact-number witnesses.
    let extra = |raw: &str, bytes: &str| -> Result<String, Error> {
        let prefix = raw
            .strip_suffix('}')
            .ok_or_else(|| Error::Invalid("object fixture required".into()))?;
        Ok(format!(r#"{prefix},"network":{{"bytes":{bytes}}}}}"#))
    };
    for (operation, expected) in [("copy", COPIED), ("move", MOVED)] {
        let spec = specification(&dataset, operation, RAW, expected)?;
        let transition = TransitionPlan::compile(&dataset, &dataset, spec.as_bytes())?;
        let raw = extra(RAW, "9007199254740993")?;
        let good = transition.convert_raw(raw.as_bytes())?;
        let expected = extra(expected, "9007199254740993")?;
        let expected =
            ecspect_core::raw_document::RawDocument::parse(expected.as_bytes())?.write_compact()?;
        assert_eq!(good.candidate(), Some(expected.as_str()));
        assert_eq!(good.original(), raw.as_bytes());
        for value in ["1.5", "null", "\"42\"", "[1,1.5]"] {
            let raw = extra(RAW, value)?;
            let result = transition.convert_raw(raw.as_bytes())?;
            assert!(
                result.candidate().is_none(),
                "invalid extra ECS field produced a custom transition candidate"
            );
            assert_eq!(result.original(), raw.as_bytes());
            let report = serde_json::to_value(result.report())?;
            assert_eq!(report["refusal"], "source_invalid");
            assert_eq!(report["value_preservation"], "not_converted");
            assert_eq!(report["rules"], serde_json::json!([]));
            assert!(report["candidate_sha256"].is_null());
            assert!(report["target_validation"].is_null());
            let findings = report["source_validation"]["diagnostics"]
                .as_array()
                .ok_or_else(|| Error::Invalid("source diagnostics required".into()))?;
            assert!(findings.iter().any(|d| {
                d["diagnostic"]["path"]
                    .as_str()
                    .is_some_and(|p| p.starts_with("/network/bytes"))
                    && d["source"]["embedded_authority"]["package"] == "ecspect-core"
            }));
        }
    }
    Ok(())
}

fn plans(source_rule: &str, target_fields: &str) -> Result<(Fixture, DatasetPlan), Error> {
    plans_with_fields(
        &format!(r#"{{"dns.ecspect.demo.flag"={source_rule}}}"#),
        target_fields,
        "identity",
    )
}

fn plans_with_fields(
    source_fields: &str,
    target_fields: &str,
    migration: &str,
) -> Result<(Fixture, DatasetPlan), Error> {
    plans_configured(source_fields, target_fields, migration, |_| Ok(()))
}
fn plans_configured(
    source_fields: &str,
    target_fields: &str,
    migration: &str,
    configure: impl FnOnce(&Fixture) -> Result<(), Error>,
) -> Result<(Fixture, DatasetPlan), Error> {
    let f = Fixture::new()?;
    f.base_source(
        "records/old",
        "record",
        "old.ncl",
        &format!(r#"{{record="old",schema={{format_version=1,fields={source_fields}}}}}"#),
    )?;
    f.base_source(
        "records/new",
        "record",
        "new.ncl",
        &format!(r#"{{record="new",schema={{format_version=1,fields={target_fields}}}}}"#),
    )?;
    f.base_source("datasets/transition", "dataset_config", "dataset.ncl", r#"{format_version=1,dataset="test.transition",catalogue_version="V20261120.1",ecs_version="9.5.0",roles_populated=["target"],selections=[{kind="record",id="old",name="old"},{kind="record",id="new",name="new"}]}"#)?;
    f.package("demo", "", &format!(r#"{{field="dns.ecspect.demo.flag",replacement="process.pid",since="V20261120.1",reason="synthetic producer process id",migration={{kind="{migration}",detail="intent requires explicit transition witnesses"}}}}"#))?;
    let object =
        fs::read_to_string(f.0.join("acquisition/demo/object.ncl"))?.replace("boolean", "long");
    f.source("demo", "object.ncl", object.as_bytes())?;
    configure(&f)?;
    let manifest = fs::read(f.0.join("acquisition/demo/manifest.ncl"))?;
    let package = ("demo/manifest.ncl".into(), hash(&manifest));
    let candidate = f.0.join("candidate");
    prepare(&f.base(), &f.plan(&[package])?, &candidate)?;
    let plan = DatasetPlan::compile(
        &Catalogue::load(&candidate)?,
        "release",
        "datasets/transition",
    )?;
    Ok((f, plan))
}

fn replacement_catalogue(
    package_owned: bool,
    deprecated: bool,
) -> Result<(Fixture, DatasetPlan), Error> {
    plans_configured(
        r#"{"message"={}}"#,
        r#"{"dns.ecspect.promoted.pid"={required=true}}"#,
        "identity",
        |f| {
            let object = format!(
                r#"{{name="promoted",instantiated_as="promoted",roles=["target"],fields=[{{path="dns.ecspect.promoted.pid",type="long",deprecated={deprecated}}}]}}"#
            );
            if package_owned {
                f.source("demo", "object.ncl", object.as_bytes())?;
                f.manifest("demo", |text| {
                    let prefix = text.split("deprecations=[").next().unwrap_or(&text);
                    format!("{prefix}deprecations=[]}}")
                        .replace(r#"objects=["demo"]"#, r#"objects=["promoted"]"#)
                        .replace("dns.ecspect.demo.flag", "dns.ecspect.promoted.pid")
                })?;
            } else {
                f.base_source(
                    "objects/extensions/promoted",
                    "extension_object",
                    "promoted.ncl",
                    &object,
                )?;
            }
            Ok(())
        },
    )
}

#[test]
fn transition_checks_replacement_ownership_and_deprecation_in_target_catalogue() -> Result<(), Error>
{
    let (_source_fixture, source) = plans_configured(
        r#"{"dns.ecspect.demo.flag"={required=true}}"#,
        r#"{"dns.ecspect.promoted.pid"={required=true}}"#,
        "identity",
        |f| {
            f.base_source("objects/extensions/promoted", "extension_object", "promoted.ncl", r#"{name="promoted",instantiated_as="promoted",roles=["target"],fields=[{path="dns.ecspect.promoted.pid",type="long"}]}"#)?;
            f.manifest("demo", |text| {
                text.replace("process.pid", "dns.ecspect.promoted.pid")
            })?;
            Ok(())
        },
    )?;
    let raw = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}}}"#;
    let expected = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{},"promoted":{"pid":12}}}}"#;
    for (package_owned, deprecated) in [(false, false), (true, false), (false, true)] {
        let (_target_fixture, target) = replacement_catalogue(package_owned, deprecated)?;
        assert!(
            target
                .validate_raw("new", expected.as_bytes())?
                .structure_valid()
        );
        let spec = specification(&source, "move", raw, expected)?.replace(
            &format!(
                r#"target={{dataset_sha256="{}""#,
                source.source_fingerprint()
            ),
            &format!(
                r#"target={{dataset_sha256="{}""#,
                target.source_fingerprint()
            ),
        );
        let result = TransitionPlan::compile(&source, &target, spec.as_bytes());
        if package_owned || deprecated {
            let error = result.err().ok_or_else(|| {
                Error::Invalid(format!(
                    "ineligible target admitted: package={package_owned}, deprecated={deprecated}"
                ))
            })?;
            assert!(
                error.to_string().contains("nondeprecated native base"),
                "{error}"
            );
        } else {
            assert!(result?.convert_raw(raw.as_bytes())?.candidate().is_some());
        }
    }
    Ok(())
}

fn two_rules(overlap: bool) -> Result<(Fixture, DatasetPlan), Error> {
    plans_configured(
        r#"{"dns.ecspect.demo.flag"={required=true},"dns.ecspect.demo.parent"={required=true}}"#,
        r#"{"process.pid"={required=true},"process.parent.pid"={required=true}}"#,
        "identity",
        |f| {
            let path = f.0.join("acquisition/demo/object.ncl");
            let object = fs::read_to_string(path)?.replace(
                "fields=[",
                r#"fields=[{path="dns.ecspect.demo.parent",type="long",deprecated=true},"#,
            );
            f.source("demo", "object.ncl", object.as_bytes())?;
            let target = if overlap {
                "process.pid"
            } else {
                "process.parent.pid"
            };
            f.manifest("demo", |text| text
                .replace(r#"fields=["dns.ecspect.demo.flag"]"#, r#"fields=["dns.ecspect.demo.flag","dns.ecspect.demo.parent"]"#)
                .replace("deprecations=[", &format!(r#"deprecations=[{{field="dns.ecspect.demo.parent",replacement="{target}",since="V20261120.1",reason="synthetic parent id",migration={{kind="identity",detail="requires transition witnesses"}}}},"#)))?;
            Ok(())
        },
    )
}

const TWO_RAW: &str =
    r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12,"parent":7}}}}"#;
const TWO_EXPECTED: &str = r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12,"parent":7}}},"process":{"pid":12,"parent":{"pid":7}}}"#;
fn two_rule_spec(plan: &DatasetPlan) -> Result<String, Error> {
    Ok(specification(plan, "copy", TWO_RAW, TWO_EXPECTED)?.replace(
        "}],examples=[",
        r#"},{package="demo",field="dns.ecspect.demo.parent",operation="copy"}],examples=["#,
    ))
}

#[test]
fn transition_never_returns_an_earlier_successful_edit_after_a_later_conflict() -> Result<(), Error>
{
    let (_f, plan) = two_rules(false)?;
    let transition = TransitionPlan::compile(&plan, &plan, two_rule_spec(&plan)?.as_bytes())?;
    assert!(
        transition
            .convert_raw(TWO_RAW.as_bytes())?
            .candidate()
            .is_some()
    );
    let conflict = br#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12,"parent":7}}},"process":{"parent":{"pid":99}}}"#;
    let outcome = transition.convert_raw(conflict)?;
    assert!(outcome.candidate().is_none());
    assert_eq!(outcome.original(), conflict);
    let report = serde_json::to_value(outcome.report())?;
    assert_eq!(report["refusal"], "rule_refused");
    assert_eq!(report["rules"][0]["effect"], "copy");
    assert_eq!(report["rules"][1]["effect"], "conflict");
    Ok(())
}

#[test]
fn transition_rejects_multiple_sources_for_the_same_native_target() -> Result<(), Error> {
    let (_f, plan) = two_rules(true)?;
    let error = TransitionPlan::compile(&plan, &plan, two_rule_spec(&plan)?.as_bytes())
        .err()
        .ok_or_else(|| Error::Invalid("overlapping transition was admitted".into()))?;
    assert!(error.to_string().contains("overlapping"));
    Ok(())
}

fn specification(
    plan: &DatasetPlan,
    operation: &str,
    raw: &str,
    expected: &str,
) -> Result<String, Error> {
    Ok(format!(
        r#"{{format_version=1,id="process_transition",source={{dataset_sha256="{pin}",selection="old"}},target={{dataset_sha256="{pin}",selection="new"}},decision={{by="fixture_author",reason="synthetic witness: the custom field contains the process id"}},rules=[{{package="demo",field="dns.ecspect.demo.flag",operation="{operation}"}}],examples=[{{id="positive",outcome="converted",raw={raw},expected={expected}}}]}}"#,
        pin = plan.source_fingerprint(),
        raw = serde_json::to_string(raw)?,
        expected = serde_json::to_string(expected)?
    ))
}

#[test]
fn transition_copy_and_move_validate_whole_documents_without_losing_numbers() -> Result<(), Error> {
    let (fixture, plans) = plans("{required=true}", r#"{"process.pid"={required=true}}"#)?;
    // Compiled plans and retained Nickel must suffice after all source trees disappear.
    fs::remove_dir_all(fixture.0.join("candidate"))?;
    fs::remove_dir_all(fixture.base())?;
    fs::remove_dir_all(fixture.0.join("acquisition"))?;
    for (operation, expected) in [("copy", COPIED), ("move", MOVED)] {
        let spec = specification(&plans, operation, RAW, expected)?;
        let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
        assert_eq!(transition.nickel_source(), spec.as_bytes());
        let result = transition.convert_raw(RAW.as_bytes())?;
        assert_eq!(result.original(), RAW.as_bytes());
        let output = result
            .candidate()
            .ok_or_else(|| Error::Invalid("candidate absent".into()))?;
        // Avoid a JSON Value conversion, which would round the numeric witness.
        let compact =
            ecspect_core::raw_document::RawDocument::parse(expected.as_bytes())?.write_compact()?;
        assert_eq!(output, compact);
        assert!(
            plans
                .validate_raw("new", output.as_bytes())?
                .structure_valid()
        );
        let report = serde_json::to_value(result.report())?;
        assert_eq!(report["outcome"], "converted");
        assert_eq!(report["value_preservation"], "identity_values_preserved");
        assert_eq!(
            report["transition"]["examples"].as_array().map(Vec::len),
            Some(1)
        );
        let again = transition.convert_raw(RAW.as_bytes())?;
        assert_eq!(again.candidate(), result.candidate());
        assert_eq!(serde_json::to_value(again.report())?, report);
    }
    Ok(())
}

#[test]
fn transition_requires_matching_pins_selections_and_nonvacuous_examples() -> Result<(), Error> {
    let (_f, plans) = plans("{required=false}", r#"{"process.pid"={}}"#)?;
    let spec = specification(&plans, "copy", RAW, COPIED)?;
    for bad in [
        spec.replacen(plans.source_fingerprint(), &"0".repeat(64), 1),
        spec.replace(
            &format!(
                r#"target={{dataset_sha256="{}""#,
                plans.source_fingerprint()
            ),
            &format!(r#"target={{dataset_sha256="{}""#, "0".repeat(64)),
        ),
        spec.replace("selection=\"new\"", "selection=\"missing\""),
        spec.replace("package=\"demo\"", "package=\"unknown\""),
        spec.replace("operation=\"copy\"", "operation=\"coerce\""),
        spec.replace(
            "rules=[",
            r#"rules=[{package="demo",field="dns.ecspect.demo.flag",operation="copy"},"#,
        ),
        specification(
            &plans,
            "copy",
            r#"{"event":{"dataset":"test.transition"}}"#,
            r#"{"event":{"dataset":"test.transition"}}"#,
        )?,
        specification(&plans, "copy", RAW, RAW)?,
        format!("let unused = import \"unretained.ncl\" in {spec}"),
    ] {
        assert!(TransitionPlan::compile(&plans, &plans, bad.as_bytes()).is_err());
    }
    assert!(TransitionPlan::compile(&plans, &plans, spec.as_bytes()).is_ok());
    Ok(())
}

#[test]
fn transition_refuses_conflicts_shapes_invalid_sources_and_partial_output() -> Result<(), Error> {
    let (_f, plans) = plans("{required=false}", r#"{"process.pid"={}}"#)?;
    let spec = specification(&plans, "move", RAW, MOVED)?;
    let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
    for (raw, refusal) in [
        (r#"{"event":{"dataset":"wrong"}}"#, "source_invalid"),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":"12"}}}}"#,
            "source_invalid",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}},"process":{"pid":13}}"#,
            "rule_refused",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}},"process":{"pid":12.0}}"#,
            "rule_refused",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}},"process":[{"pid":12}]}"#,
            "rule_refused",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}},"process.pid":12}"#,
            "source_invalid",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"dns":{"ecspect":{"demo":{"flag":12}}},"process":null}"#,
            "source_invalid",
        ),
        (
            r#"{"event":{"dataset":"test.transition"},"secret_key":1,"secret_key":2}"#,
            "invalid_input",
        ),
    ] {
        let result = transition.convert_raw(raw.as_bytes())?;
        assert!(result.candidate().is_none());
        assert_eq!(result.original(), raw.as_bytes());
        let report = serde_json::to_value(result.report())?;
        assert_eq!(report["outcome"], "refused", "{raw}");
        assert_eq!(report["refusal"], refusal, "{raw}");
        if refusal == "source_invalid" {
            assert_eq!(report["rules"], serde_json::json!([]));
            assert!(report["target_validation"].is_null());
        }
        assert_eq!(report["candidate_sha256"], Value::Null);
        assert!(!report.to_string().contains("secret_key"));
    }
    Ok(())
}

#[test]
fn transition_requires_native_endpoint_coverage_despite_open_extra_fields() -> Result<(), Error> {
    let (_f, plan) = plans("{required=true}", r#"{"message"={}}"#)?;
    let spec = specification(&plan, "copy", RAW, COPIED)?;
    let error = TransitionPlan::compile(&plan, &plan, spec.as_bytes())
        .err()
        .ok_or_else(|| Error::Invalid("unchecked target was admitted".into()))?;
    assert!(
        error.to_string().contains("native field coverage"),
        "{error}"
    );
    // The native compiler rejects raw_type on a declared ECS field even earlier.
    let error = plans("{required=true}", r#"{"process.pid"={raw_type="long"}}"#)
        .err()
        .ok_or_else(|| Error::Invalid("raw representation replaced a native predicate".into()))?;
    assert!(error.to_string().contains("raw_type"));
    Ok(())
}

#[test]
fn transition_rejects_target_covered_only_by_a_variant() -> Result<(), Error> {
    let (_f, plan) = plans_configured(
        r#"{"dns.ecspect.demo.flag"={required=true}}"#,
        r#"{"message"={}}"#,
        "identity",
        |f| {
            Ok(fs::write(
                f.base().join("catalogue/new.ncl"),
                r#"{
            record="new",schema={format_version=1,
              fields={"event.action"={cardinality="scalar"}},
              variant={field="event.action",required=false,
                cases={process={fields={"process.pid"={required=true}}}},
                untagged={}}
            }}"#,
            )?)
        },
    )?;
    // The untagged branch accepts extras, but does not validate process.pid.
    assert!(
        plan.validate_raw("new", COPIED.as_bytes())?
            .structure_valid()
    );
    let spec = specification(&plan, "copy", RAW, COPIED)?;
    let error = TransitionPlan::compile(&plan, &plan, spec.as_bytes())
        .err()
        .ok_or_else(|| Error::Invalid("conditional-only target was admitted".into()))?;
    assert!(
        error.to_string().contains("native field coverage"),
        "{error}"
    );
    Ok(())
}

#[test]
fn transition_refuses_output_byte_and_node_growth_atomically() -> Result<(), Error> {
    let (_f, plans) = plans("{required=true}", r#"{"process.pid"={required=true}}"#)?;
    let spec = specification(&plans, "copy", RAW, COPIED)?;
    let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
    for (count, number) in [(40_000, "1"), (30_000, "9223372036854775807")] {
        let array = format!("[{}]", vec![number; count].join(","));
        let raw = RAW.replace("9007199254740993", &array);
        assert!(plans.validate_raw("old", raw.as_bytes())?.structure_valid());
        let result = transition.convert_raw(raw.as_bytes())?;
        assert!(result.candidate().is_none());
        assert_eq!(
            serde_json::to_value(result.report())?["refusal"],
            "output_limit"
        );
        assert_eq!(result.original(), raw.as_bytes());
    }
    assert!(
        transition
            .convert_raw(&vec![b' '; 1024 * 1024 + 1])
            .is_err()
    );
    Ok(())
}

#[test]
fn transition_checks_target_constraints_and_explicit_refusal_witnesses() -> Result<(), Error> {
    let (_f, plans) = plans("{required=false}", r#"{"process.pid"={maximum=12}}"#)?;
    let raw = RAW.replace("9007199254740993", "12");
    let copied = COPIED.replace("9007199254740993", "12");
    let invalid = RAW.replace("9007199254740993", "13");
    let spec = specification(&plans, "copy", &raw, &copied)?.replace(
        "examples=[",
        &format!(
            r#"examples=[{{id="narrowing",outcome="refused",raw={},reason="target_invalid"}},"#,
            serde_json::to_string(&invalid)?
        ),
    );
    let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
    let refused = transition.convert_raw(invalid.as_bytes())?;
    assert!(refused.candidate().is_none());
    let report = serde_json::to_value(refused.report())?;
    assert_eq!(report["refusal"], "target_invalid");
    assert!(
        !report["target_validation"]["diagnostics"]
            .as_array()
            .is_some_and(Vec::is_empty)
    );
    assert!(
        TransitionPlan::compile(
            &plans,
            &plans,
            spec.replace("reason=\"target_invalid\"", "reason=\"source_invalid\"")
                .as_bytes()
        )
        .is_err()
    );
    let absent = br#"{"event":{"dataset":"test.transition"}}"#;
    assert!(transition.convert_raw(absent)?.candidate().is_some());
    Ok(())
}

#[test]
fn transition_preserves_leaf_array_order_and_refuses_manual_intent() -> Result<(), Error> {
    let (_f, plans) = plans("{required=true}", r#"{"process.pid"={required=true}}"#)?;
    let raw = RAW.replace("9007199254740993", "[11,12,11]");
    let expected = MOVED.replace("9007199254740993", "[11,12,11]");
    let spec = specification(&plans, "move", &raw, &expected)?;
    let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
    assert!(
        transition
            .convert_raw(raw.as_bytes())?
            .candidate()
            .is_some_and(|v| v.contains("[11,12,11]"))
    );
    let (_f, manual) = plans_with_fields(
        r#"{"dns.ecspect.demo.flag"={required=true}}"#,
        r#"{"process.pid"={required=true}}"#,
        "manual",
    )?;
    let spec = specification(&manual, "copy", RAW, COPIED)?;
    let error = TransitionPlan::compile(&manual, &manual, spec.as_bytes())
        .err()
        .ok_or_else(|| Error::Invalid("manual migration was executed".into()))?;
    assert!(error.to_string().contains("identity"));
    Ok(())
}

#[test]
fn transition_never_pairs_independent_arrays_even_with_valid_schema_elements() -> Result<(), Error>
{
    let (_f, plans) = plans_with_fields(
        r#"{"dns"={cardinality="scalar_or_array",fields={"ecspect.demo.flag"={required=true}}}}"#,
        r#"{"process"={cardinality="scalar_or_array",fields={pid={required=true}}}}"#,
        "identity",
    )?;
    let spec = specification(&plans, "copy", RAW, COPIED)?;
    let transition = TransitionPlan::compile(&plans, &plans, spec.as_bytes())?;
    let raw = br#"{"event":{"dataset":"test.transition"},"dns":[{"ecspect":{"demo":{"flag":12}}},{"ecspect":{"demo":{"flag":13}}}],"process":[{"pid":13},{"pid":12}]}"#;
    assert!(plans.validate_raw("old", raw)?.structure_valid());
    let result = transition.convert_raw(raw)?;
    assert!(result.candidate().is_none());
    let report = serde_json::to_value(result.report())?;
    assert_eq!(report["refusal"], "rule_refused");
    assert_eq!(report["rules"][0]["source"]["pointer"], "/dns");
    assert_eq!(report["rules"][0]["replacement"]["pointer"], "/process");
    Ok(())
}
