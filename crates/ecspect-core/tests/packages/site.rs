use super::support::{Fixture, hash};
use ecspect_core::{Error, packages, site_export, snapshot};
use serde_json::{Value, json};
use std::{fs, path::Path};

fn fixture() -> Result<Fixture, Error> {
    let f = Fixture::new()?;
    fs::create_dir_all(f.base().join("reference/ocsf"))?;
    fs::write(
        f.base().join("reference/ocsf/1.9.0.ncl"),
        "{classes={},objects={}}",
    )?;
    Ok(f)
}

fn audit(root: &Path, destination: &Path) -> Result<(), Error> {
    fs::create_dir(destination)?;
    for (name, value) in [
        (
            "inputs.json",
            serde_json::to_value(snapshot::capture(root)?)?,
        ),
        (
            "summary.json",
            json!({"ocsf_version":"1.9.0","source_attributes":0,
            "linked_attributes":0,"unlinked_attributes":0,"excluded_attributes":0,
            "semantic_equivalence":"not_certified"}),
        ),
        ("source_inventory.json", json!([])),
        ("fields.json", json!([])),
        ("nickel_inventory.json", json!([])),
    ] {
        fs::write(destination.join(name), serde_json::to_vec(&value)?)?;
    }
    Ok(())
}

#[test]
fn site_preserves_verified_package_and_literal_deprecation_intent() -> Result<(), Error> {
    for kind in ["manual", "identity"] {
        let f = fixture()?;
        let declaration = format!(
            r#"{{field="dns.ecspect.demo.flag",replacement="container.security_context.privileged",since="V20261120.1",reason="<script>bad()</script> [link](https://invalid.example) ``` Ω",migration={{kind="{kind}",detail="intent only; qualify meaning"}}}}"#
        );
        let package = f.package("demo", "", &declaration)?;
        let candidate = f.0.join("candidate");
        let composition = packages::prepare(&f.base(), &f.plan(&[package])?, &candidate)?;
        let fingerprint = composition.fingerprint()?;
        let receipt_bytes = fs::read(candidate.join("composition/receipt.json"))?;
        let audit_path = f.0.join("audit");
        audit(&candidate, &audit_path)?;
        let output = f.0.join("export");
        let receipt = site_export::export(&candidate, &audit_path, &output)?;
        assert_eq!(receipt["packages"]["status"], "verified_composition");
        assert_eq!(receipt["packages"]["count"], 1);
        assert_eq!(receipt["packages"]["deprecations"], 1);
        assert_eq!(receipt["packages"]["composition_sha256"], fingerprint);
        assert_eq!(
            receipt["packages"]["source_receipt_sha256"],
            hash(&receipt_bytes)
        );
        let knowledge = output.join("knowledge");
        assert!(fs::read_to_string(knowledge.join("index.md"))?.contains("(packages.md)"));
        let package_path = format!("packages/{fingerprint}/demo.md");
        let detail_path = format!("deprecations/{fingerprint}/0.md");
        assert!(fs::read_to_string(knowledge.join("packages.md"))?.contains(&package_path));
        assert!(fs::read_to_string(knowledge.join("deprecations.md"))?.contains(&detail_path));
        let detail = fs::read_to_string(knowledge.join(&detail_path))?;
        let expected = json!({
            "package": {"id":"demo","version":"1.0.0","maintainer":"fixture",
                "manifest_sha256":composition.packages()[0].manifest_sha256},
            "declaration": {"field":"dns.ecspect.demo.flag",
                "replacement":"container.security_context.privileged","since":"V20261120.1",
                "reason":"<script>bad()</script> [link](https://invalid.example) ``` Ω",
                "migration":{"kind":kind,"detail":"intent only; qualify meaning"}}
        });
        assert!(detail.contains(&serde_json::to_string_pretty(&expected)?));
        assert!(
            detail.contains("````\n"),
            "authored ticks must remain inside a longer fence"
        );
        assert!(detail.contains("ne prouve ni conversion"));
        assert!(detail.contains("../../packages.md"));
        assert!(detail.contains(&format!("../../{package_path}")));
        assert_eq!(receipt["files"][&detail_path], hash(detail.as_bytes()));
        let package_page = fs::read_to_string(knowledge.join(&package_path))?;
        assert!(package_page.contains(&composition.packages()[0].manifest_sha256));
        assert!(package_page.contains(composition.base_fingerprint()));
        assert_eq!(
            fs::read(candidate.join("composition/receipt.json"))?,
            receipt_bytes
        );
    }
    Ok(())
}

#[test]
fn site_refuses_tampered_or_missing_composition_before_publication() -> Result<(), Error> {
    let f = fixture()?;
    let package = f.package("demo", "", "")?;
    let candidate = f.0.join("candidate");
    packages::prepare(&f.base(), &f.plan(&[package])?, &candidate)?;
    let audit_path = f.0.join("audit");
    audit(&candidate, &audit_path)?;
    let path = candidate.join("composition/receipt.json");
    let raw = fs::read(&path)?;
    let mut tampered: Value = serde_json::from_slice(&raw)?;
    tampered["packages"][0]["maintainer"] = json!("unverified attribution");
    fs::write(&path, serde_json::to_vec(&tampered)?)?;
    let output = f.0.join("tampered-export");
    assert!(site_export::export(&candidate, &audit_path, &output).is_err());
    assert!(!output.exists());
    fs::remove_file(&path)?;
    let output = f.0.join("missing-export");
    assert!(site_export::export(&candidate, &audit_path, &output).is_err());
    assert!(!output.exists());
    fs::write(path, raw)?;
    Ok(())
}

#[test]
fn site_distinguishes_plain_catalogue_from_verified_composition() -> Result<(), Error> {
    let f = fixture()?;
    let audit_path = f.0.join("audit");
    audit(&f.base(), &audit_path)?;
    let output = f.0.join("export");
    let receipt = site_export::export(&f.base(), &audit_path, &output)?;
    assert_eq!(
        receipt["packages"],
        json!({"status":"no_composition","count":0,"deprecations":0})
    );
    let page = fs::read_to_string(output.join("knowledge/packages.md"))?;
    assert!(page.contains("Aucune composition custom"));
    assert!(!page.contains("verified_composition"));
    Ok(())
}
