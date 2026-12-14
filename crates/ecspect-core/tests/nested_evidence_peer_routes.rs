#![forbid(unsafe_code)]

#[path = "support/finding_context.rs"]
mod finding_context;

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

const GROUP: &str = "finding_evidence_endpoints";

fn proof(source: &[u8], context: &[u8], swapped: bool) -> BTreeMap<String, AssociationDeclaration> {
    let digest = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let targets = if swapped { [0, 2] } else { [2, 0] };
    let pairs = targets
        .into_iter()
        .enumerate()
        .map(|(source, target)| OccurrencePair {
            source: format!("/evidences/{source}"),
            target: format!("/ecspect/target/finding_evidence/{target}"),
        })
        .collect();
    BTreeMap::from([(
        GROUP.into(),
        AssociationDeclaration {
            source_sha256: digest(source),
            context_sha256: digest(context),
            pairs,
        },
    )])
}

#[test]
fn compiled_finding_routes_construct_and_replay_distinct_evidence_endpoints() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plans = ConversionPlan::load_many(
        &catalogue,
        &[
            "ocsf.compliance_finding.evidence_endpoints",
            "ocsf.detection_finding.evidence_endpoints",
        ],
    )?;
    assert_eq!(plans.len(), 2);
    for (plan, (class, uid)) in plans
        .iter()
        .zip([("compliance_finding", 2003), ("detection_finding", 2004)])
    {
        assert_eq!(plan.identity().source.class, class);
        for activity in [0, 1, 2, 3, 99] {
            let mut context = finding_context::context(class, activity);
            if matches!(activity, 0 | 99) {
                context["event"]["ecspect"]["source_schema"]["classification"]["schema_class"] =
                    json!(class);
                if class == "compliance_finding" {
                    context["event"]["ecspect"]["compliance"] =
                        json!({"control":"independent-fixture-control"});
                }
                context["ecspect"]["normalization"]["unmapped"][0]["reason"] =
                    json!(if activity == 0 {
                        "unknown_value"
                    } else {
                        "unsupported"
                    });
            }
            context["source"] = json!([{"ip":"192.0.2.18","port":8123}]);
            context["ecspect"]["target"] = json!({
                "finding_evidence":[
                    {"identifier":"second","data_json":"{}"},
                    {"identifier":"unrelated","src_endpoint_ref":"/ecspect/target/endpoint_observation/0"},
                    {"identifier":"first","data_json":"{}"}
                ],
                "endpoint_observation":[
                    {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source/0",
                     "ip_ref":"/source/0/ip","port_ref":"/source/0/port"}
                ]
            });
            let source = serde_json::to_vec(&json!({"class_uid":uid,"activity_id":activity,
                "evidences":[
                    {"uid":"first","src_endpoint":{"ip":"192.0.2.18","hostname":"first.example","port":443,
                                                  "uid_numeric":9007199254740993_u64}},
                    {"uid":"second","src_endpoint":{"ip":"192.0.2.18","hostname":"second.example","port":8443},
                     "dst_endpoint":{"ip":"192.0.2.20","port":53}},
                    {"name":"unrelated source evidence"}
                ]
            }))?;
            let native = serde_json::to_vec(&context)?;
            assert!(matches!(
                plan.project(&source, &native)?.report.refusal,
                Some(Refusal::Association)
            ));
            let wrong =
                plan.project_with_associations(&source, &native, &proof(&source, &native, true))?;
            assert!(matches!(wrong.report.refusal, Some(Refusal::Association)));
            assert!(wrong.candidate.is_none());
            let mut unknown = proof(&source, &native, false);
            let valid = unknown
                .get(GROUP)
                .ok_or_else(|| Error::Invalid("proof fixture missing".into()))?;
            unknown.insert("unrelated_association".into(), valid.clone());
            let refused = plan.project_with_associations(&source, &native, &unknown)?;
            assert!(matches!(refused.report.refusal, Some(Refusal::Association)));
            assert!(refused.candidate.is_none());
            let result =
                plan.project_with_associations(&source, &native, &proof(&source, &native, false))?;
            let candidate = result.candidate.as_deref().ok_or_else(|| {
                Error::Invalid(format!("{class}/{activity} refused: {:?}", result.report))
            })?;
            let actual: Value = serde_json::from_str(candidate)?;
            let evidence = &actual["ecspect"]["target"]["finding_evidence"];
            assert_eq!(
                evidence[2]["src_endpoint_ref"],
                "/ecspect/target/endpoint_observation/1"
            );
            assert_eq!(
                evidence[0]["src_endpoint_ref"],
                "/ecspect/target/endpoint_observation/2"
            );
            assert_eq!(
                evidence[0]["dst_endpoint_ref"],
                "/ecspect/target/endpoint_observation/3"
            );
            assert_eq!(
                evidence[1]["src_endpoint_ref"],
                "/ecspect/target/endpoint_observation/0"
            );
            assert_eq!(actual["source"][0], context["source"][0]);
            assert_eq!(actual["source"][1]["domain"], "first.example");
            assert_eq!(actual["source"][2]["domain"], "second.example");
            assert_eq!(actual["destination"][0]["port"], 53);
            assert_eq!(actual["event"]["sequence"], context["event"]["sequence"]);
            assert_eq!(result.original, source);
            assert_eq!(result.context, native);
            let report = result
                .report
                .peer_records
                .ok_or_else(|| Error::Invalid("peer report missing".into()))?;
            assert_eq!(report.pairs.len(), 11);
            assert_eq!(
                report.unconverted,
                ["/evidences/0/src_endpoint/uid_numeric"]
            );
            let retry = plan.project_with_associations(
                &source,
                candidate.as_bytes(),
                &proof(&source, candidate.as_bytes(), false),
            )?;
            assert_eq!(retry.candidate.as_deref(), Some(candidate));
            let mut changed: Value = serde_json::from_slice(&source)?;
            changed["evidences"][0]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("expected source owner fixture".into()))?
                .remove("src_endpoint");
            let vanished = serde_json::to_vec(&changed)?;
            let mut partial = proof(&vanished, candidate.as_bytes(), false);
            partial
                .get_mut(GROUP)
                .ok_or_else(|| Error::Invalid("proof fixture missing".into()))?
                .pairs
                .remove(0);
            let refused =
                plan.project_with_associations(&vanished, candidate.as_bytes(), &partial)?;
            assert!(matches!(refused.report.refusal, Some(Refusal::Association)));
            assert!(refused.candidate.is_none());

            let last = changed["evidences"][1]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("expected source owner fixture".into()))?;
            last.remove("src_endpoint");
            last.remove("dst_endpoint");
            let vanished = serde_json::to_vec(&changed)?;
            let mut empty = proof(&vanished, candidate.as_bytes(), false);
            empty
                .get_mut(GROUP)
                .ok_or_else(|| Error::Invalid("proof fixture missing".into()))?
                .pairs
                .clear();
            let refused =
                plan.project_with_associations(&vanished, candidate.as_bytes(), &empty)?;
            assert!(matches!(refused.report.refusal, Some(Refusal::Association)));
            assert!(refused.candidate.is_none());
            let mut changed: Value = serde_json::from_slice(&source)?;
            let owner = changed["evidences"][0]["src_endpoint"]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("expected source endpoint fixture".into()))?;
            owner.remove("hostname");
            let missing_member = serde_json::to_vec(&changed)?;
            let refused = plan.project_with_associations(
                &missing_member,
                candidate.as_bytes(),
                &proof(&missing_member, candidate.as_bytes(), false),
            )?;
            assert!(matches!(
                refused.report.refusal,
                Some(Refusal::TargetWithoutSource)
            ));
            assert!(refused.candidate.is_none());
            let mut changed: Value = serde_json::from_slice(&source)?;
            let owner = changed["evidences"][1]
                .as_object_mut()
                .ok_or_else(|| Error::Invalid("expected source evidence fixture".into()))?;
            owner.remove("dst_endpoint");
            let missing_role = serde_json::to_vec(&changed)?;
            let refused = plan.project_with_associations(
                &missing_role,
                candidate.as_bytes(),
                &proof(&missing_role, candidate.as_bytes(), false),
            )?;
            assert!(matches!(
                refused.report.refusal,
                Some(Refusal::TargetWithoutSource)
            ));
            assert!(refused.candidate.is_none());
            let mut changed: Value = serde_json::from_slice(&source)?;
            changed["evidences"][2]["uid"] = json!("second");
            let duplicate = serde_json::to_vec(&changed)?;
            let refused = plan.project_with_associations(
                &duplicate,
                &native,
                &proof(&duplicate, &native, false),
            )?;
            assert!(matches!(refused.report.refusal, Some(Refusal::Association)));
            assert!(refused.candidate.is_none());
        }
        eprintln!("{class}: five activity routes passed");
    }
    Ok(())
}
