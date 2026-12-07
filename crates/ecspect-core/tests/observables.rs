use ecspect_core::{Error, catalogue::Kind, model};
use serde_json::{Value, json};

fn declarations() -> Value {
    json!({"format_version":1,"observables":{
        "ip":{"value_type":"ip","fields":[{"path":"source.ip","owner":"source"}]},
        "port":{"value_type":"port","fields":[{"path":"source.port","owner":"source"}]},
        "endpoint":{"required_observables":["ip","port"],"linked_fields":[{"ip":"source.ip","port":"source.port"}]},
        "hash":{"value_type":"string","fields":[{"path":"file.hash.sha256","owner":"file"}]},
        "sha256":{"required_observables":["hash"],"algorithm":"sha256"},
        "referenced-ip":{"value_type":"ip","role":"observed","fields":[{
            "path":"event.ecspect.observation.native_ref","owner":"event.ecspect.observation",
            "selector":{"kind":"reference","schema":"events/identity/authentication","binding":"seen_ip","target":"related.ip"}
        }]},
        "conditioned":{"required_observables":["ip"],"optional_observables":["port"],"associations":[{
            "fields":{"ip":"source.ip"},"optional_fields":{"port":"source.port"},
            "conditions":[{"field":"event.action","equals":"connect","comparison":"exact"}],
            "context_fields":[{"path":"source.domain","owner":"source"}],"relation":"same_occurrence"
        }]}
    }})
}

#[test]
fn native_observable_declarations_decode_without_hidden_reference_context() -> Result<(), Error> {
    let decoded = model::decode(Kind::Observables, declarations())?;
    assert!(decoded.schema().is_none());
    assert!(model::supported(Kind::Observables));
    // Decoding is not admission: a compiler must reject missing dependencies.
    let declaration =
        json!({"format_version":1,"observables":{"derived":{"required_observables":["absent"]}}});
    assert!(model::decode(Kind::Observables, declaration).is_ok());
    Ok(())
}

#[test]
fn observable_grammar_refuses_null_unknown_fields_and_nontextual_enums() {
    for patch in [
        json!({"unexpected":true}),
        json!({"role":null}),
        json!({"description":null}),
        json!({"value_type":null}),
        json!({"fields":null}),
        json!({"required_observables":null}),
        json!({"optional_observables":null}),
        json!({"algorithm":null}),
        json!({"linked_fields":null}),
        json!({"associations":null}),
        json!({"value_type":{"ip":null}}),
        json!({"algorithm":{"sha256":null}}),
        json!({"fields":[{"path":"source.ip","owner":"source","selector":null}]}),
        json!({"fields":[{"path":"source.ip","owner":"source","typo":true}]}),
        json!({"fields":[{"path":"source.ip","owner":"source","selector":{"kind":"reference","schema":"events/identity/authentication","binding":"x","target":"related.ip","typo":true}}]}),
        json!({"associations":[{"fields":{},"relation":{"same_occurrence":null}}]}),
        json!({"associations":[{"fields":{},"conditions":[{"field":"x","equals":"y","comparison":{"exact":null}}]}]}),
        json!({"associations":[{"fields":{},"context_fields":null}]}),
        json!({"associations":[{"fields":{},"optional_fields":null}]}),
        json!({"associations":[{"fields":{},"conditions":null}]}),
        json!({"associations":[{"fields":{},"typo":true}]}),
    ] {
        let mut source = declarations();
        source["observables"]["ip"] = patch.clone();
        assert!(model::decode(Kind::Observables, source).is_err(), "{patch}");
    }
}
