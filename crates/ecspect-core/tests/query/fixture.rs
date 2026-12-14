// Fixture ported from core/tests/conversion.rs; synthetic routes are not semantic mapping evidence.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
const FLAGS: [(&str, &str); 4] = [
    ("is_mfa", "mfa_used"),
    ("is_remote", "is_remote"),
    ("is_cleartext", "credentials_cleartext"),
    ("is_new_logon", "is_new_logon"),
];

fn nickel(value: &Value) -> Result<String, Error> {
    Ok(match value {
        Value::Object(map) => format!(
            "{{{}}}",
            map.iter()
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
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Result<Self, Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(env::temp_dir);
        let root = parent.join(format!(
            "query-{}-{}-{}",
            module_path!().replace("::", "-"),
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        for area in [
            "catalogue",
            "correspondences",
            "reference/ocsf",
            "reference/ecs",
        ] {
            fs::create_dir_all(root.join(area))?;
        }
        let maintained = super::catalogue_root();
        fs::copy(
            maintained.join("reference/ocsf/1.9.0.ncl"),
            root.join("reference/ocsf/1.9.0.ncl"),
        )?;
        fs::copy(
            maintained.join("crates/ecspect-core/reference/ecs/9.5.0.ncl"),
            root.join("reference/ecs/9.5.0.ncl"),
        )?;
        let entries = json!([
            {"id":"events/auth","kind":"event","module":"auth.ncl"},
            {"id":"events/session","kind":"event","module":"session.ncl"},
            {"id":"profiles/flags","kind":"profile","module":"flags.ncl"},
            {"id":"objects/flags","kind":"extension_object","module":"object.ncl"},
            {"id":"records/raw","kind":"record","module":"raw.ncl"}
        ]);
        fs::write(
            root.join("catalogue/manifest.ncl"),
            nickel(&json!({"format_version":1,"ecs_version":"9.5.0","entries":entries}))?,
        )?;
        let fields: serde_json::Map<_, _> = FLAGS
            .iter()
            .map(|(_, target)| {
                (
                    format!("event.ecspect.authentication.{target}"),
                    json!({"cardinality":"scalar"}),
                )
            })
            .collect();
        fs::write(
            root.join("catalogue/object.ncl"),
            nickel(
                &json!({"name":"flags","instantiated_as":"authentication","roles":["target"],"fields":FLAGS.iter().map(|(_,target)|json!({"path":format!("event.ecspect.authentication.{target}"),"type":"boolean"})).collect::<Vec<_>>()}),
            )?,
        )?;
        fs::write(
            root.join("catalogue/flags.ncl"),
            nickel(
                &json!({"name":"flags","classes":["authentication","session"],"requirements":{"format_version":1,"domain":"identity"},"schema":{"format_version":1,"fields":fields}}),
            )?,
        )?;
        for (file, class, activities) in [
            (
                "auth.ncl",
                "authentication",
                vec![
                    "logon",
                    "ticket_request",
                    "ticket_renewal",
                    "preauth",
                    "account_switch",
                ],
            ),
            ("session.ncl", "session", vec!["end"]),
        ] {
            fs::write(
                root.join("catalogue").join(file),
                nickel(
                    &json!({"class":class,"domain":"identity","compatible_event_category":["authentication"],"activities":activities.iter().map(|name|json!({"name":name})).collect::<Vec<_>>(),"schema":{"format_version":1,"fields":{"user.name":{"required":true,"cardinality":"scalar"},"service.name":{"required":true,"cardinality":"scalar"}}}}),
                )?,
            )?;
        }
        fs::write(
            root.join("catalogue/raw.ncl"),
            nickel(
                &json!({"record":"unclassified","schema":{"format_version":1,"fields":fields}}),
            )?,
        )?;
        Ok(Self(root))
    }
    fn spec(&self) -> Result<Value, Error> {
        let routes:Vec<_> = [(vec![1],"events/auth","logon"),(vec![2],"events/session","end"),(vec![3,4],"events/auth","ticket_request"),(vec![5],"events/auth","ticket_renewal"),(vec![6],"events/auth","preauth"),(vec![7],"events/auth","account_switch")].into_iter().map(|(ids,definition,activity)|json!({"source_activities":ids,"target":{"kind":"event","definition":definition,"activity":activity,"profiles":["profiles/flags"]}})).chain([json!({"source_activities":[0,99],"target":{"kind":"record","definition":"records/raw"}})]).collect();
        Ok(
            json!({"format_version":1,"id":"ocsf.authentication.flags","source":{"version":"1.9.0","nickel_sha256":Sha256::digest(fs::read(self.0.join("reference/ocsf/1.9.0.ncl"))?).iter().map(|b|format!("{b:02x}")).collect::<String>(),"class":"authentication","class_uid":3002},"routes":routes,"rules":FLAGS.iter().map(|(source,target)|json!({"source_field":source,"target_path":format!("event.ecspect.authentication.{target}"),"target_object":"objects/flags","operation":"identity_boolean","meaning":"Observed source authentication flag; no outcome or session creation inferred"})).collect::<Vec<_>>()}),
        )
    }
    fn compile(&self, spec: &Value) -> Result<ConversionPlan, Error> {
        ConversionPlan::compile(&Catalogue::load(&self.0)?, nickel(spec)?.as_bytes())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
