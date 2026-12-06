#![forbid(unsafe_code)]
use crate::{catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use std::{error::Error, path::PathBuf};

const SOURCE_REF: &str = "/ecspect/target/endpoint_observation/0";
const DESTINATION_REF: &str = "/ecspect/target/endpoint_observation/1";

#[test]
fn registered_dns_peer_routes_preserve_source_context_and_occurrences() -> Result<(), Box<dyn Error>>
{
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.dns_activity.peer_endpoints")?;
    assert_eq!(plan.source_descriptions().len(), 8);
    assert!(
        plan.source_descriptions()
            .values()
            .all(|description| !description.is_empty())
    );
    for (activity_id, activity) in [
        (0, None),
        (1, Some("query")),
        (2, Some("response")),
        (6, Some("traffic")),
        (99, None),
    ] {
        let mut context = json!({
            "@timestamp":"2026-11-20T12:00:00Z",
            "event":{"kind":"event","dataset":"qualification.dns","action":"provider_dns_action",
                "sequence":9007199254740993u64},
            "source":{"ip":"2001:db8::7"}
        });
        if let Some(activity) = activity {
            context["ecspect"] = json!({"class":"dns","activity":activity});
            context["event"]["category"] = json!(["network"]);
            context["network"] = json!({"protocol":"dns"});
        } else {
            context["ecspect"] = json!({"normalization":{"unmapped":[{"source_field":"activity_id",
                "reason":if activity_id == 0 {"unknown_value"} else {"unsupported"}}]}});
            context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                json!("dns_activity");
        }
        let raw = json!({"class_uid":4003,"activity_id":activity_id,
            "src_endpoint":{"ip":"2001:0db8:0:0::7","port":50053,"interface_name":"eth0"},
            "dst_endpoint":{"ip":"2001:db8::7","hostname":"ns.example","port":53}});
        let source = serde_json::to_vec(&raw)?;
        let original = serde_json::to_vec(&context)?;
        let result = plan.project(&source, &original)?;
        assert_eq!(result.original, source);
        assert_eq!(result.context, original);
        let candidate = result
            .candidate
            .as_deref()
            .ok_or_else(|| format!("activity {activity_id}: {:?}", result.report.refusal))?;
        let mut expected = context.clone();
        expected["source"]["port"] = json!(50053);
        expected["destination"] = json!({"ip":"2001:db8::7","domain":"ns.example","port":53});
        expected["ecspect"]["target"] = json!({
            "event":{"src_endpoint_ref":SOURCE_REF,"dst_endpoint_ref":DESTINATION_REF},
            "endpoint_observation":[
                {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source",
                    "ip_ref":"/source/ip","port_ref":"/source/port"},
                {"source_kind":"network_endpoint","native_scope":"destination","native_ref":"/destination",
                    "ip_ref":"/destination/ip","hostname_ref":"/destination/domain","port_ref":"/destination/port"}
            ]
        });
        assert_eq!(serde_json::from_str::<Value>(candidate)?, expected);
        assert!(
            result
                .report
                .target_validation
                .as_ref()
                .is_some_and(|r| r.structure_valid())
        );
        assert_eq!(
            plan.project(&source, candidate.as_bytes())?
                .candidate
                .as_deref(),
            Some(candidate)
        );

        for role in ["src_endpoint", "dst_endpoint"] {
            let without = raw
                .as_object()
                .ok_or("expected source object")?
                .iter()
                .filter(|(name, _)| *name != role)
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect::<serde_json::Map<_, _>>();
            let without = serde_json::to_vec(&without)?;
            let present = plan.project(&without, &original)?;
            let independent: Value =
                serde_json::from_str(present.candidate.as_deref().ok_or_else(|| {
                    format!("independent context refused: {:?}", present.report.refusal)
                })?)?;
            assert!(
                independent["ecspect"]["target"]["event"]
                    .get(format!("{role}_ref"))
                    .is_none()
            );
            assert_eq!(independent["source"]["ip"], "2001:db8::7");
            let stale = plan.project(&without, candidate.as_bytes())?;
            assert!(stale.candidate.is_none());
            assert_eq!(
                serde_json::to_value(stale.report.refusal)?,
                "target_without_source"
            );
            assert_eq!(stale.original, without);
            assert_eq!(stale.context, candidate.as_bytes());
        }

        let mut swapped = expected.clone();
        swapped["ecspect"]["target"]["event"]["src_endpoint_ref"] = json!(DESTINATION_REF);
        let mut wrong_address = context.clone();
        wrong_address["source"]["ip"] = json!("2001:db8::9");
        let mut bad_port = raw.clone();
        bad_port["dst_endpoint"]["port"] = json!(65536);
        let mut bad_context = expected;
        bad_context["ecspect"]["target"]["endpoint_observation"][0]["ip_ref"] =
            json!("/destination/ip");
        for (raw, context) in [
            (&raw, &swapped),
            (&raw, &wrong_address),
            (&bad_port, &context),
            (&raw, &bad_context),
        ] {
            let raw = serde_json::to_vec(raw)?;
            let context = serde_json::to_vec(context)?;
            let result = plan.project(&raw, &context)?;
            assert!(result.candidate.is_none(), "activity {activity_id}");
            assert_eq!(result.original, raw);
            assert_eq!(result.context, context);
        }
    }
    Ok(())
}

#[test]
fn peer_declaration_refuses_overlapping_writers() -> Result<(), Box<dyn Error>> {
    use crate::conversion::contract::Spec;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let declaration = crate::evaluate(
        &root.join("correspondences/native/dns_activity_peer_endpoints.ncl"),
        None,
    )?;
    serde_json::from_value::<Spec>(declaration.clone())?.check()?;
    for (source, target, reason) in [
        ("src_endpoint", "message", "peer source overlaps"),
        ("message", "source.ip", "target overlaps"),
        (
            "message",
            "ecspect.target.event.dst_endpoint_ref",
            "target overlaps",
        ),
        (
            "message",
            "ecspect.target.endpoint_observation.native_ref",
            "target overlaps",
        ),
    ] {
        let mut changed = declaration.clone();
        changed["rules"] = json!([{
            "operation":"identity_string", "source_field":source,
            "target_path":target,"meaning":"Exercise overlap admission."
        }]);
        let error = serde_json::from_value::<Spec>(changed)?
            .check()
            .err()
            .ok_or("overlap accepted")?;
        assert!(error.to_string().contains(reason), "{error:?}");
    }
    Ok(())
}
