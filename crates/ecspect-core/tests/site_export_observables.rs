use ecspect_core::{Error, catalogue::Catalogue, observables::Registry, site_export, snapshot};
use serde_json::{Value, json};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

struct Fixture(PathBuf);
fn nickel(value: &Value) -> Result<String, Error> {
    Ok(match value {
        Value::Object(values) => format!(
            "{{{}}}",
            values
                .iter()
                .map(|(k, v)| Ok(format!("{}={}", serde_json::to_string(k)?, nickel(v)?)))
                .collect::<Result<Vec<_>, Error>>()?
                .join(",")
        ),
        Value::Array(values) => format!(
            "[{}]",
            values
                .iter()
                .map(nickel)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        ),
        _ => serde_json::to_string(value)?,
    })
}
impl Fixture {
    fn new() -> Result<Self, Error> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = PathBuf::from(
            env::var_os("ECSPECT_TEST_RUN")
                .ok_or_else(|| Error::Invalid("test root missing".into()))?,
        );
        let root = parent.join(format!(
            "observable-site-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for part in [
            "catalogue",
            "reference/ecs",
            "reference/ocsf",
            "correspondences",
            "audit",
        ] {
            fs::create_dir_all(root.join(part))?;
        }
        let fixture = Self(root);
        let core = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        for name in [
            "ecs/9.5.0.ncl",
            "compatibility-policy.ncl",
            "field-policy.ncl",
            "lexical-policy.ncl",
        ] {
            fs::copy(
                core.join("reference").join(name),
                fixture.0.join("reference").join(name),
            )?;
        }
        fs::write(
            fixture.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="observables",kind="observables",module="observables.ncl"}]}"#,
        )?;
        let definitions = json!({"format_version":1,"observables":{
            "ip":{"description":"IP observée <script>bad()</script>","role":"observed","value_type":"ip","fields":[{"path":"source.nat.ip","owner":"source.nat"}]},
            "port":{"description":"Port observé","value_type":"port","fields":[{"path":"source.nat.port","owner":"source.nat"}]},
            "endpoint":{"description":"Adresse et port dans une même occurrence","required_observables":["ip","port"],"linked_fields":[{"ip":"source.nat.ip","port":"source.nat.port"}]}
        }});
        fixture.write("catalogue/observables.ncl", &definitions)?;
        fixture.write("reference/ocsf/1.9.0.ncl",&json!({"classes":{"sample":{"caption":"Sample","attributes":{"ip":{"type":"ip_t"}}}},"objects":{"observable":{"caption":"Observable","attributes":{"type_id":{"type":"integer_t","enum":{"1":{"caption":"IP Address"},"2":{"caption":"Port"}}}}}}}))?;
        let forward = json!([
            {"ocsf_type_id":1,"ocsf_caption":"IP Address","ocsf_properties":[],"ecspect_observables":["ip","endpoint"],"relation":"rapprochement_valeurs","resolution":"valeur_conditionnelle","ocsf_description":"Adresse IP native <code>OCSF</code>","conditions_and_limits":"Occurrence qualifiée requise","excluded_scope":"Port seul exclu"},
            {"ocsf_type_id":2,"ocsf_caption":"Port","ocsf_properties":[],"ecspect_observables":["port","endpoint"],"relation":"rapprochement_valeurs","resolution":"valeur_conditionnelle"}
        ]);
        let reverse=[("ip",vec![1]),("port",vec![2]),("endpoint",vec![1,2])].into_iter().map(|(name,ids)|json!({
            "ecspect_observable":name,"ecspect_definition":definitions["observables"][name],
            "ocsf_correspondences":ids.into_iter().map(|id|json!({"ocsf_type_id":id,"complete_equivalence":"conditionnelle","conditions_and_limits":"Même occurrence uniquement","excluded_scope":"Aucune inférence de rôle","ocsf_properties":["classes.sample.attributes.ip"]})).collect::<Vec<_>>(),
            "exclusion_reason":"","status":"rapprochements_declares"
        })).collect::<Vec<_>>();
        fixture.write(
            "correspondences/observables.ncl",
            &json!({"ocsf_to_ecspect":forward,"ecspect_to_ocsf":reverse}),
        )?;
        for (name, value) in [
            (
                "summary.json",
                json!({"ocsf_version":"1.9.0","source_attributes":2,"linked_attributes":1,"unlinked_attributes":1,"excluded_attributes":0,"semantic_equivalence":"not_certified"}),
            ),
            (
                "source_inventory.json",
                json!([
                    {"canonical":"classes.sample.attributes.ip","mapping_rows":[0],"status":"paths_verified"},
                    {"canonical":"objects.observable.attributes.type_id","mapping_rows":[],"status":"unlinked"}
                ]),
            ),
            (
                "fields.json",
                json!([{"id":0,"target":"source.nat.ip","source":"class:sample.ip","canonical":"classes.sample.attributes.ip","group_verified":true,"path_verified":true,"semantic_equivalence":"not_certified","nickel_definitions":[]}]),
            ),
            (
                "nickel_inventory.json",
                json!([{"nickel_field":"source.nat.ip","type":"ip","definitions":[],"mapping_rows":[0]}]),
            ),
        ] {
            fs::write(
                fixture.0.join("audit").join(name),
                serde_json::to_vec(&value)?,
            )?;
        }
        fixture.refresh()?;
        Ok(fixture)
    }
    fn write(&self, path: &str, value: &Value) -> Result<(), Error> {
        fs::write(self.0.join(path), nickel(value)?)?;
        Ok(())
    }
    fn refresh(&self) -> Result<(), Error> {
        fs::write(
            self.0.join("audit/inputs.json"),
            serde_json::to_vec(&snapshot::capture(&self.0)?)?,
        )?;
        Ok(())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn web_export_uses_admitted_recipes_and_preserves_composite_context_and_reverse_links()
-> Result<(), Error> {
    let f = Fixture::new()?;
    let registry =
        Registry::compile(&Catalogue::load(&f.0)?).map_err(|e| Error::Invalid(e.to_string()))?;
    let out = f.0.join("export");
    let receipt = site_export::export(&f.0, &f.0.join("audit"), &out)?;
    assert_eq!(receipt["observables"]["recipes"], 3);
    assert_eq!(
        receipt["observables"]["registry_fingerprint"],
        registry.fingerprint()
    );
    assert_eq!(receipt["observables"]["ocsf_types"], 2);
    let index = fs::read_to_string(out.join("knowledge/observables.md"))?;
    assert!(index.contains("Simple"));
    assert!(index.contains("Composite"));
    assert!(index.contains("observables/endpoint.md"));
    assert!(index.contains("source.nat.ip"));
    let ip = fs::read_to_string(out.join("knowledge/observables/ip.md"))?;
    assert!(ip.contains("observed"));
    assert!(ip.contains("&lt;script&gt;"));
    assert!(!ip.contains("<script>"));
    assert!(ip.contains("../targets.md?field=source.nat.ip"));
    assert!(ip.contains(registry.fingerprint()));
    let composite = fs::read_to_string(out.join("knowledge/observables/endpoint.md"))?;
    assert!(composite.contains("source.nat.ip"));
    assert!(composite.contains("source.nat.port"));
    assert!(composite.contains("../observables/ip.md"));
    assert!(composite.contains("../observables/port.md"));
    assert!(composite.contains("Même occurrence"));
    assert!(composite.contains("../ocsf-observables/1.md"));
    assert!(composite.contains("conversion"));
    assert!(composite.contains("Aucune inférence de rôle"));
    assert!(composite.contains("classes.sample.attributes.ip"));
    assert!(composite.contains("historique"));
    let reverse = fs::read_to_string(out.join("knowledge/ocsf-observables/1.md"))?;
    assert!(reverse.contains("../observables/ip.md"));
    assert!(reverse.contains("../observables/endpoint.md"));
    assert!(reverse.contains("Occurrence qualifiée requise"));
    assert!(reverse.contains("Port seul exclu"));
    assert!(reverse.contains("Adresse IP native &lt;code&gt;OCSF&lt;/code&gt;"));
    assert!(fs::read_to_string(out.join("knowledge/targets.md"))?.contains("source.nat.ip"));
    assert!(receipt["files"].get("observables/endpoint.md").is_some());
    Ok(())
}
#[test]
fn web_export_refuses_invalid_recipe_even_with_refreshed_audit_snapshot() -> Result<(), Error> {
    let f = Fixture::new()?;
    let p = f.0.join("catalogue/observables.ncl");
    fs::write(
        &p,
        fs::read_to_string(&p)?.replace("\"owner\"=\"source.nat\"", "\"owner\"=\"file\""),
    )?;
    f.refresh()?;
    let out = f.0.join("invalid");
    assert!(site_export::export(&f.0, &f.0.join("audit"), &out).is_err());
    assert!(!out.exists());
    Ok(())
}
#[test]
fn web_export_refuses_observable_correspondence_drift_before_writing() -> Result<(), Error> {
    let f = Fixture::new()?;
    let p = f.0.join("correspondences/observables.ncl");
    fs::write(
        &p,
        fs::read_to_string(&p)?.replace("Port observé", "different source definition"),
    )?;
    f.refresh()?;
    let out = f.0.join("invalid");
    assert!(site_export::export(&f.0, &f.0.join("audit"), &out).is_err());
    assert!(!out.exists());
    Ok(())
}

#[test]
fn web_export_preserves_unmapped_status_and_reason() -> Result<(), Error> {
    let f = Fixture::new()?;
    let p = f.0.join("correspondences/observables.ncl");
    let mut mapping = ecspect_core::evaluate(&p, None)?;
    mapping["ocsf_to_ecspect"][0]["ecspect_observables"] = json!(["endpoint"]);
    mapping["ecspect_to_ocsf"][0]["ocsf_correspondences"] = json!([]);
    mapping["ecspect_to_ocsf"][0]["status"] = json!("sens_distinct");
    mapping["ecspect_to_ocsf"][0]["exclusion_reason"] = json!("Rôle <non prouvé>");
    f.write("correspondences/observables.ncl", &mapping)?;
    f.refresh()?;
    let out = f.0.join("export");
    site_export::export(&f.0, &f.0.join("audit"), &out)?;
    let page = fs::read_to_string(out.join("knowledge/observables/ip.md"))?;
    assert!(page.contains("sens&#95;distinct"));
    assert!(page.contains("Rôle &lt;non prouvé&gt;"));
    Ok(())
}
