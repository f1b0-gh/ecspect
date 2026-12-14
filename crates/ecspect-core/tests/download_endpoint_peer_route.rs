#![forbid(unsafe_code)]

use ecspect_core::{
    Error,
    catalogue::Catalogue,
    conversion::{AssociationDeclaration, ConversionPlan, OccurrencePair, Refusal},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, path::PathBuf};

const ASSOCIATION: &str = "file_download_source_endpoint";

fn proof(source: &[u8], native: &[u8], file: &str) -> BTreeMap<String, AssociationDeclaration> {
    let hash = |data: &[u8]| {
        Sha256::digest(data)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    BTreeMap::from([(
        ASSOCIATION.into(),
        AssociationDeclaration {
            source_sha256: hash(source),
            context_sha256: hash(native),
            pairs: vec![OccurrencePair {
                source: file.into(),
                target: "/file".into(),
            }],
        },
    )])
}

#[test]
fn reported_download_endpoint_uses_the_file_and_preserves_existing_peers() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(&catalogue, "ocsf.file_activity.download_source_endpoint")?;
    let cases: Vec<Value> = serde_json::from_slice(include_bytes!(
        "fixtures/download-file-activity-contexts.json"
    ))?;
    let mut seen = std::collections::BTreeSet::new();
    for case in cases {
        let activity = case["activity"]
            .as_u64()
            .ok_or_else(|| Error::Invalid("missing File Activity fixture ID".into()))?;
        assert!(seen.insert(activity));
        let source = serde_json::to_vec(&json!({"class_uid":1001,"activity_id":activity,
            "file":{"path":"/var/cache/download.zip","uid":"filesystem-file-id",
                    "download_info":{"src_endpoint":{"ip":"192.0.2.18","port":443}}},
            "file_result":{"path":"/var/cache/download.zip","uid":"another-file-id",
                    "download_info":{"src_endpoint":{"ip":"192.0.2.18","port":8443}}}
        }))?;
        let mut context = case["context"].clone();
        context["file"] = json!({"name":"download.zip","path":"/var/cache/download.zip","uid":"independent-owner-id"});
        context["event"]["sequence"] = json!(9007199254740993_u64);
        context["source"] = json!([{"ip":"192.0.2.18","port":8443}]);
        context["ecspect"]["target"]["endpoint_observation"] = json!([
            {"source_kind":"network_endpoint","native_scope":"source","native_ref":"/source/0",
             "ip_ref":"/source/0/ip","port_ref":"/source/0/port"}
        ]);
        let context = serde_json::to_vec(&context)?;
        let source = source.as_slice();
        let native = context.as_slice();
        let missing = plan.project(source, native)?;
        assert!(matches!(missing.report.refusal, Some(Refusal::Association)));
        assert!(missing.candidate.is_none());
        let wrong =
            plan.project_with_associations(source, native, &proof(source, native, "/file_result"))?;
        assert!(matches!(wrong.report.refusal, Some(Refusal::Association)));
        assert!(wrong.candidate.is_none());
        let tagged;
        let native = if matches!(activity, 0 | 99) {
            let untagged =
                plan.project_with_associations(source, native, &proof(source, native, "/file"))?;
            assert!(matches!(
                untagged.report.refusal,
                Some(Refusal::TargetInvalid)
            ));
            assert!(untagged.candidate.is_none());
            let mut context: Value = serde_json::from_slice(native)?;
            context["file"]["ecspect"]["context"]["role"] = json!("related_file");
            let unknown_kind = serde_json::to_vec(&context)?;
            let refused = plan.project_with_associations(
                source,
                &unknown_kind,
                &proof(source, &unknown_kind, "/file"),
            )?;
            assert!(matches!(
                refused.report.refusal,
                Some(Refusal::TargetInvalid)
            ));
            assert!(refused.candidate.is_none());

            context["file"]["type"] = json!("file");
            tagged = serde_json::to_vec(&context)?;
            tagged.as_slice()
        } else {
            native
        };
        let result =
            plan.project_with_associations(source, native, &proof(source, native, "/file"))?;
        let candidate = result.candidate.as_deref().ok_or_else(|| {
            Error::Invalid(format!(
                "File Activity {activity} download endpoint refused: {:?}",
                result.report
            ))
        })?;
        let event: Value = serde_json::from_str(candidate)?;
        assert_eq!(
            event["file"]["ecspect"]["download"],
            json!({"reported":true,"source_endpoint_ref":"/ecspect/target/endpoint_observation/1"})
        );
        assert_eq!(event["file"]["uid"], "independent-owner-id");
        assert_eq!(
            event["source"],
            json!([{"ip":"192.0.2.18","port":8443},{"ip":"192.0.2.18","port":443}])
        );
        assert_eq!(event["event"]["sequence"], 9007199254740993_u64);
        assert_eq!(result.original, source);
        assert_eq!(result.context, native);
        let report = result
            .report
            .peer_records
            .ok_or_else(|| Error::Invalid("peer report missing".into()))?;
        assert!(
            report
                .pairs
                .iter()
                .any(|(from, to)| from == "/file/download_info/src_endpoint"
                    && to == "/ecspect/target/endpoint_observation/1")
        );
        let next = candidate.as_bytes();
        let retried =
            plan.project_with_associations(source, next, &proof(source, next, "/file"))?;
        assert_eq!(retried.candidate.as_deref(), Some(candidate));

        let mut absent: Value = serde_json::from_slice(source)?;
        let owner = absent["file"]
            .as_object_mut()
            .ok_or_else(|| Error::Invalid("expected File owner fixture".into()))?;
        owner.remove("download_info");
        owner.remove("path");
        let absent = serde_json::to_vec(&absent)?;
        let refused = plan.project(&absent, next)?;
        assert!(matches!(refused.report.refusal, Some(Refusal::Association)));
        assert!(refused.candidate.is_none());

        if activity == 1 {
            let mut aliased = event;
            aliased["ecspect"]["target"]["event"]["src_endpoint_ref"] =
                json!("/ecspect/target/endpoint_observation/1");
            let aliased = serde_json::to_vec(&aliased)?;
            let refused = plan.project_with_associations(
                source,
                &aliased,
                &proof(source, &aliased, "/file"),
            )?;
            assert!(matches!(
                refused.report.refusal,
                Some(Refusal::TargetConflict)
            ));
            assert!(refused.candidate.is_none());
        }
    }
    assert_eq!(seen, (0..15).chain([99]).collect());
    eprintln!("File Activity: sixteen routes passed");
    Ok(())
}
