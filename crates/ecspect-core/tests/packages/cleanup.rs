use super::support::{Fixture, hash};
use ecspect_core::{
    Error,
    packages::{CleanupArtifact, CleanupPlan, Composition, prepare},
};
use serde_json::Value;
use std::fs;

const KINDS: [&str; 9] = [
    "raw_input",
    "normalized_output",
    "conversion_report",
    "correspondence",
    "descriptor",
    "manifest",
    "snapshot",
    "transition",
    "catalogue_source",
];
fn composition() -> Result<(Fixture, Composition), Error> {
    let f = Fixture::new()?;
    let package = f.package("demo", "", "")?;
    let composition = prepare(&f.base(), &f.plan(&[package])?, &f.0.join("candidate"))?;
    Ok((f, composition))
}
fn resource(id: &str, kind: &str, bytes: &[u8], protected: bool, targets: &[&str]) -> String {
    let retention = if protected {
        r#"{state="protected",reason="historical replay"}"#
    } else {
        r#"{state="ordinary"}"#
    };
    let refs = targets
        .iter()
        .map(|target| {
            format!(r#"{{target="{target}",reason="required to interpret historical artifact"}}"#)
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        r#"{{id="{id}",kind="{kind}",sha256="{}",retention={retention},references=[{refs}]}}"#,
        hash(bytes)
    )
}
fn specification(
    composition: &Composition,
    resources: &[String],
    candidates: &[&str],
) -> Result<String, Error> {
    let coverage=KINDS.iter().map(|kind|format!(r#"{{kind="{kind}",state="declared_complete",detail="fixture scope includes empty kinds"}}"#)).collect::<Vec<_>>().join(",");
    let candidates = candidates
        .iter()
        .map(|id| format!("\"{id}\""))
        .collect::<Vec<_>>()
        .join(",");
    Ok(format!(
        r#"{{format_version=1,id="cleanup_fixture",composition_sha256="{}",source_receipt_sha256="{}",scope={{id="test",generation="generation1",decision={{by="fixture_author",reason="bounded historical fixture inventory"}}}},coverage=[{coverage}],resources=[{}],candidates=[{candidates}]}}"#,
        composition.fingerprint()?,
        composition.source_receipt_fingerprint(),
        resources.join(",")
    ))
}
fn report(plan: &CleanupPlan) -> Result<Value, Error> {
    Ok(serde_json::to_value(plan.report())?)
}

#[test]
fn cleanup_preserves_transitive_evidence_and_only_marks_declared_orphans_eligible()
-> Result<(), Error> {
    let (f, composition) = composition()?;
    let inputs = [
        ("snapshot", b"snapshot".as_slice()),
        ("descriptor", b"descriptor"),
        ("mapping", b"mapping"),
        ("report", b"conversion report"),
        ("raw", b"raw log"),
        ("transition", b"transition"),
        ("catalogue", b"catalogue"),
        ("orphan", &[0xff, 0, 0xc0]),
    ];
    let resources = [
        resource("snapshot", "snapshot", inputs[0].1, true, &["descriptor"]),
        resource("descriptor", "descriptor", inputs[1].1, false, &["mapping"]),
        resource("mapping", "correspondence", inputs[2].1, false, &[]),
        resource(
            "report",
            "conversion_report",
            inputs[3].1,
            false,
            &["raw", "transition", "catalogue"],
        ),
        resource("raw", "raw_input", inputs[4].1, false, &[]),
        resource("transition", "transition", inputs[5].1, false, &[]),
        resource("catalogue", "catalogue_source", inputs[6].1, false, &[]),
        resource("orphan", "descriptor", inputs[7].1, false, &[]),
    ];
    let spec = specification(
        &composition,
        &resources,
        &[
            "snapshot",
            "descriptor",
            "mapping",
            "raw",
            "transition",
            "catalogue",
            "orphan",
        ],
    )?;
    let artifacts = inputs
        .iter()
        .map(|(id, bytes)| CleanupArtifact { id, bytes })
        .collect::<Vec<_>>();
    // Verified metadata and supplied bytes suffice after all catalogue files disappear.
    fs::remove_dir_all(f.0.join("candidate"))?;
    fs::remove_dir_all(f.base())?;
    fs::remove_dir_all(f.0.join("acquisition"))?;
    let plan = CleanupPlan::compile(&composition, spec.as_bytes(), &artifacts)?;
    assert_eq!(plan.nickel_source(), spec.as_bytes());
    let result = report(&plan)?;
    assert_eq!(result["deletion_authorized"], false);
    assert_eq!(result["findings"]["snapshot"]["decision"], "retained");
    assert_eq!(result["findings"]["report"]["decision"], "retained");
    for id in ["descriptor", "mapping", "raw", "transition", "catalogue"] {
        assert_eq!(result["findings"][id]["decision"], "referenced", "{id}");
    }
    assert_eq!(result["findings"]["mapping"]["root"], "snapshot");
    assert_eq!(result["findings"]["mapping"]["retained_by"], "descriptor");
    assert_eq!(result["findings"]["raw"]["root"], "report");
    assert_eq!(
        result["findings"]["orphan"]["decision"],
        "eligible_in_declared_scope"
    );
    assert_eq!(result["coverage_gaps"], serde_json::json!([]));
    assert_eq!(
        report(&CleanupPlan::compile(
            &composition,
            spec.as_bytes(),
            &artifacts
        )?)?,
        result
    );
    assert!(!result.to_string().contains("raw log"));
    Ok(())
}

#[test]
fn cleanup_protects_composition_sources_even_under_a_different_id_or_kind() -> Result<(), Error> {
    let (f, composition) = composition()?;
    let inputs = [
        f.0.join("acquisition/demo/manifest.ncl"),
        f.base().join("catalogue/release.ncl"),
        f.0.join("candidate/catalogue/manifest.ncl"),
        f.0.join("acquisition/demo/object.ncl"),
        f.0.join("candidate/composition/receipt.json"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, path)| Ok((format!("disguised{i}"), fs::read(path)?)))
    .collect::<Result<Vec<_>, Error>>()?;
    let resources = inputs
        .iter()
        .map(|(id, bytes)| resource(id, "normalized_output", bytes, false, &[]))
        .collect::<Vec<_>>();
    let candidates = inputs.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>();
    let spec = specification(&composition, &resources, &candidates)?;
    let artifacts = inputs
        .iter()
        .map(|(id, bytes)| CleanupArtifact { id, bytes })
        .collect::<Vec<_>>();
    let result = report(&CleanupPlan::compile(
        &composition,
        spec.as_bytes(),
        &artifacts,
    )?)?;
    for id in candidates {
        assert_eq!(result["findings"][id]["decision"], "retained", "{id}");
        assert_eq!(
            result["findings"][id]["causes"],
            serde_json::json!(["composition_replay"]),
            "{id}"
        );
    }
    Ok(())
}

#[test]
fn cleanup_refuses_orphan_eligibility_without_complete_coverage() -> Result<(), Error> {
    let (_f, composition) = composition()?;
    let spec = specification(
        &composition,
        &[resource("orphan", "descriptor", b"orphan", false, &[])],
        &["orphan"],
    )?;
    for kind in KINDS {
        let declaration = format!(
            r#"{{kind="{kind}",state="declared_complete",detail="fixture scope includes empty kinds"}}"#
        );
        let missing = spec
            .replace(&format!("{declaration},"), "")
            .replace(&format!(",{declaration}"), "");
        for text in [
            spec.replace(
                &declaration,
                &declaration.replace("declared_complete", "unknown"),
            ),
            spec.replace(
                &declaration,
                &declaration.replace("declared_complete", "incomplete"),
            ),
            missing,
        ] {
            let plan = CleanupPlan::compile(
                &composition,
                text.as_bytes(),
                &[CleanupArtifact {
                    id: "orphan",
                    bytes: b"orphan",
                }],
            )?;
            let result = report(&plan)?;
            assert_eq!(
                result["findings"]["orphan"]["decision"], "refused",
                "{kind}"
            );
            assert_eq!(
                result["coverage_gaps"].as_array().map(Vec::len),
                Some(1),
                "{kind}"
            );
            assert_eq!(result["coverage_gaps"][0]["kind"], kind);
        }
    }
    Ok(())
}

#[test]
fn cleanup_cycles_preserve_reachable_members_and_do_not_invent_external_roots() -> Result<(), Error>
{
    let (_f, composition) = composition()?;
    let resources = [
        resource("a", "descriptor", b"a", false, &["b"]),
        resource("b", "correspondence", b"b", false, &["a"]),
        resource("self", "descriptor", b"self", false, &["self"]),
    ];
    let artifacts = [
        CleanupArtifact {
            id: "a",
            bytes: b"a",
        },
        CleanupArtifact {
            id: "b",
            bytes: b"b",
        },
        CleanupArtifact {
            id: "self",
            bytes: b"self",
        },
    ];
    let spec = specification(&composition, &resources, &["a", "b", "self"])?;
    let value = report(&CleanupPlan::compile(
        &composition,
        spec.as_bytes(),
        &artifacts,
    )?)?;
    for id in ["a", "b", "self"] {
        assert_eq!(
            value["findings"][id]["decision"],
            "eligible_in_declared_scope"
        );
    }
    let spec = specification(&composition, &resources, &["a", "self"])?;
    let value = report(&CleanupPlan::compile(
        &composition,
        spec.as_bytes(),
        &artifacts,
    )?)?;
    assert_eq!(value["findings"]["b"]["decision"], "retained");
    assert_eq!(value["findings"]["a"]["decision"], "referenced");
    assert_eq!(value["findings"]["a"]["root"], "b");
    assert_eq!(value["findings"]["a"]["retained_by"], "b");
    Ok(())
}

#[test]
fn cleanup_rejects_drift_and_nonclosed_or_ambiguous_inventory() -> Result<(), Error> {
    let (_f, composition) = composition()?;
    let item = resource("a", "descriptor", b"a", false, &[]);
    let spec = specification(&composition, std::slice::from_ref(&item), &["a"])?;
    let artifacts = [CleanupArtifact {
        id: "a",
        bytes: b"a",
    }];
    for invalid in [
        spec.replace(&composition.fingerprint()?, &"0".repeat(64)),
        spec.replace("format_version=1", "format_version=2"),
        spec.replace(
            r#"kind="normalized_output",state="#,
            r#"kind="raw_input",state="#,
        ),
        spec.replace("kind=\"descriptor\",sha256", "kind=\"unknown\",sha256"),
        spec.replace(
            "references=[]",
            r#"references=[{target="missing",reason="dangling"}]"#,
        ),
        spec.replace(
            "references=[]",
            r#"references=[{target="a",reason="first"},{target="a",reason="duplicate"}]"#,
        ),
        spec.replace("candidates=[\"a\"]", "candidates=[\"a\",\"a\"]"),
        spec.replace("candidates=[\"a\"]", "candidates=[\"unknown\"]"),
        spec.replace("candidates=[\"a\"]", "candidates=[]"),
        spec.replace("id=\"a\"", "id=\"../a\""),
        spec.replace("state=\"ordinary\"", "state=\"protected\",reason=\"\""),
        format!("let unused = import \"secret-file\" in {spec}"),
        specification(&composition, &[item.clone(), item], &["a"])?,
    ] {
        assert!(
            CleanupPlan::compile(&composition, invalid.as_bytes(), &artifacts).is_err(),
            "{invalid}"
        );
    }
    for invalid in [
        vec![],
        vec![CleanupArtifact {
            id: "b",
            bytes: b"a",
        }],
        vec![CleanupArtifact {
            id: "a",
            bytes: b"secret_payload",
        }],
        vec![
            CleanupArtifact {
                id: "a",
                bytes: b"a",
            },
            CleanupArtifact {
                id: "a",
                bytes: b"a",
            },
        ],
        vec![
            CleanupArtifact {
                id: "a",
                bytes: b"a",
            },
            CleanupArtifact {
                id: "extra",
                bytes: b"a",
            },
        ],
    ] {
        let error = CleanupPlan::compile(&composition, spec.as_bytes(), &invalid)
            .err()
            .ok_or_else(|| Error::Invalid("invalid artifacts admitted".into()))?;
        assert!(!error.to_string().contains("secret_payload"));
    }
    Ok(())
}

#[test]
fn cleanup_bounds_metadata_and_artifacts_before_reporting() -> Result<(), Error> {
    let (_f, composition) = composition()?;
    assert!(CleanupPlan::compile(&composition, &vec![b' '; 512 * 1024 + 1], &[]).is_err());
    let huge = vec![0; 16 * 1024 * 1024 + 1];
    let spec = specification(
        &composition,
        &[resource("a", "descriptor", &huge, false, &[])],
        &["a"],
    )?;
    assert!(
        CleanupPlan::compile(
            &composition,
            spec.as_bytes(),
            &[CleanupArtifact {
                id: "a",
                bytes: &huge
            }]
        )
        .is_err()
    );
    let small = specification(
        &composition,
        &[resource("a", "descriptor", b"a", false, &[])],
        &["a"],
    )?;
    let expanded = small
        .replace("resources=[", "resources=std.array.replicate 4097 (")
        .replace("],candidates=", "),candidates=");
    let error = CleanupPlan::compile(
        &composition,
        expanded.as_bytes(),
        &[CleanupArtifact {
            id: "a",
            bytes: b"a",
        }],
    )
    .err()
    .ok_or_else(|| Error::Invalid("oversized resource graph admitted".into()))?;
    assert!(error.to_string().contains("resource count"), "{error}");
    let expanded_edges = small.replace(
        "references=[]",
        r#"references=std.array.replicate 16385 {target="a",reason="loop"}"#,
    );
    let error = CleanupPlan::compile(
        &composition,
        expanded_edges.as_bytes(),
        &[CleanupArtifact {
            id: "a",
            bytes: b"a",
        }],
    )
    .err()
    .ok_or_else(|| Error::Invalid("oversized edge graph admitted".into()))?;
    assert!(error.to_string().contains("edge budget"), "{error}");
    let block = vec![0; 16 * 1024 * 1024];
    let artifacts = (0..9)
        .map(|_| CleanupArtifact {
            id: "a",
            bytes: block.as_slice(),
        })
        .collect::<Vec<_>>();
    let error = CleanupPlan::compile(&composition, small.as_bytes(), &artifacts)
        .err()
        .ok_or_else(|| Error::Invalid("oversized artifact batch admitted".into()))?;
    assert!(error.to_string().contains("byte budget"), "{error}");
    Ok(())
}

#[test]
fn cleanup_keeps_long_reference_chains_iterative_and_witnesses_bounded() -> Result<(), Error> {
    let (_f, composition) = composition()?;
    let ids = (0..512).map(|i| format!("r{i:04}")).collect::<Vec<_>>();
    let resources = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let target = ids.get(i + 1).map(String::as_str);
            resource(
                id,
                "descriptor",
                id.as_bytes(),
                i == 0,
                &target.into_iter().collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    let spec = specification(
        &composition,
        &resources,
        &ids.iter().map(String::as_str).collect::<Vec<_>>(),
    )?;
    let artifacts = ids
        .iter()
        .map(|id| CleanupArtifact {
            id,
            bytes: id.as_bytes(),
        })
        .collect::<Vec<_>>();
    let result = report(&CleanupPlan::compile(
        &composition,
        spec.as_bytes(),
        &artifacts,
    )?)?;
    assert_eq!(
        result["findings"].as_object().map(serde_json::Map::len),
        Some(512)
    );
    assert_eq!(result["findings"]["r0511"]["decision"], "referenced");
    assert_eq!(result["findings"]["r0511"]["root"], "r0000");
    assert_eq!(result["findings"]["r0511"]["retained_by"], "r0510");
    assert!(serde_json::to_vec(&result)?.len() < 1024 * 1024);
    Ok(())
}

#[test]
fn cleanup_review_refuses_unknown_retention_keys_instead_of_discarding_a_hold() -> Result<(), Error>
{
    let (_f, composition) = composition()?;
    let spec = specification(
        &composition,
        &[resource("a", "descriptor", b"a", false, &[])],
        &["a"],
    )?;
    for retention in [
        r#"state="ordinary",legal_hold=true"#,
        r#"state="ordinary",reason="legal hold""#,
        r#"state="protected",reason="hold",unexpected=true"#,
    ] {
        let spec = spec.replace(r#"state="ordinary""#, retention);
        assert!(
            CleanupPlan::compile(
                &composition,
                spec.as_bytes(),
                &[CleanupArtifact {
                    id: "a",
                    bytes: b"a"
                }]
            )
            .is_err(),
            "unknown retention keys were discarded: {retention}"
        );
    }
    Ok(())
}

#[test]
fn cleanup_review_binds_exact_receipt_bytes_across_canonical_replay() -> Result<(), Error> {
    let (f, _) = composition()?;
    let root = f.0.join("candidate");
    let receipt = root.join("composition/receipt.json");
    let mut bytes = fs::read(&receipt)?;
    bytes.push(b'\n');
    fs::write(&receipt, &bytes)?;
    let verified = ecspect_core::packages::verify(&root)?
        .ok_or_else(|| Error::Invalid("composition missing".into()))?;
    let replayed = ecspect_core::packages::replay(&root, &f.0.join("replayed"))?;
    assert_eq!(verified.fingerprint()?, replayed.fingerprint()?);
    assert_ne!(
        hash(&bytes),
        hash(&fs::read(f.0.join("replayed/composition/receipt.json"))?)
    );
    let spec = specification(
        &verified,
        &[resource("receipt", "manifest", &bytes, false, &[])],
        &["receipt"],
    )?;
    let artifacts = [CleanupArtifact {
        id: "receipt",
        bytes: &bytes,
    }];
    let result = report(&CleanupPlan::compile(
        &verified,
        spec.as_bytes(),
        &artifacts,
    )?)?;
    assert_eq!(result["findings"]["receipt"]["decision"], "retained");
    assert_eq!(result["source_receipt_sha256"], hash(&bytes));
    let error = CleanupPlan::compile(&replayed, spec.as_bytes(), &artifacts)
        .err()
        .ok_or_else(|| {
            Error::Invalid("same inventory was admitted with a different source receipt".into())
        })?;
    assert!(
        error.to_string().contains("source receipt fingerprint"),
        "{error}"
    );
    Ok(())
}

#[test]
fn cleanup_review_bounds_caller_identifiers_before_metadata_evaluation() -> Result<(), Error> {
    let (_f, composition) = composition()?;
    for id in ["x".repeat(129), "../a".into(), String::new()] {
        let error = CleanupPlan::compile(
            &composition,
            b"invalid Nickel",
            &[CleanupArtifact {
                id: &id,
                bytes: b"a",
            }],
        )
        .err()
        .ok_or_else(|| Error::Invalid("invalid caller identity admitted".into()))?;
        assert!(error.to_string().contains("artifact identity"), "{error}");
    }
    Ok(())
}
