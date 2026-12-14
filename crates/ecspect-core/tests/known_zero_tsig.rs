//! TSIG requires the joint constructor; generic association keeps its hierarchy guard.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan, evaluate};
use serde_json::{Value, json};
use std::{env, path::PathBuf};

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
        _ => serde_json::to_string(value)?.replace("%{", "\\%{"),
    })
}

#[test]
fn nested_tsig_without_compatible_hierarchy_and_witness_is_refused() -> Result<(), Error> {
    let root = env::var_os("ECSPECT_DNS_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."));
    let catalogue = Catalogue::load(&root)?;
    let owned = evaluate(
        &root.join("correspondences/native/dns_supplementary_records.ncl"),
        None,
    )?;
    let spec = json!({"format_version":1,"id":"qualification.dns.tsig.zero",
    "source":owned["source"],"routes":owned["routes"],"rules":[{
        "operation":"object_paired_enumeration","association_id":"query_tsig_error",
        "source_field":"query_additional","source_descend":["tsig"],"source_object":"tsig",
        "source_id_field":"error_id","source_label_field":"error",
        "target_path":"ecspect.target.dns_tsig.error",
        "target_label_path":"ecspect.target.dns_tsig.error_label",
        "target_unmapped_path":"ecspect.target.dns_tsig.unmapped_error_code",
        "target_object":"objects/extensions/dns_tsig","witnesses":[],
        "known_values":[{"source_id":0,"target_value":"no_error"},
            {"source_id":16,"target_value":"bad_signature"},
            {"source_id":17,"target_value":"bad_key"},{"source_id":18,"target_value":"bad_time"}],
        "require_other_label":true,"target_validation":"supplied_context",
        "meaning":"Preserve TSIG authentication error; do not infer DNS header response code or event outcome."
    }]});
    let result = ConversionPlan::compile(&catalogue, nickel(&spec)?.as_bytes());
    let Err(Error::Invalid(reason)) = result else {
        return Err(Error::Invalid(
            "incompatible unwitnessed TSIG association was not refused".into(),
        ));
    };
    assert_eq!(
        reason,
        "explicit compatible object hierarchy and bounded witnesses required"
    );
    Ok(())
}
