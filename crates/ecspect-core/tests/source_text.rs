//! Tests the exact runtime module, not a reimplementation of source admission.
#[path = "../src/conversion/source_text.rs"]
mod source_text;
use serde_json::{Value, json};

fn reference() -> Value {
    json!({"dictionary":{"types":{"attributes":{
        "url_t":{"type":"string_t"},"link_t":{"type":"url_t"},
        "cycle_a":{"type":"cycle_b"},"cycle_b":{"type":"cycle_a"},
        "number_t":{"type":"integer_t"}
    }}}})
}

#[test]
fn pinned_text_aliases_and_plain_strings_are_admitted() {
    let r = reference();
    for kind in ["string_t", "url_t", "link_t"] {
        for presence in ["required", "recommended", "optional"] {
            let a = json!({"type":kind,"requirement":presence});
            assert!(source_text::scalar(&r, &a));
        }
    }
}

#[test]
fn alias_resolution_does_not_guess_from_names_or_loop() {
    let r = reference();
    for kind in [
        "missing_url_t",
        "cycle_a",
        "number_t",
        "object_t",
        "integer_t",
        "",
    ] {
        assert!(!source_text::scalar(
            &r,
            &json!({"type":kind,"requirement":"optional"})
        ));
    }
    for a in [
        json!(null),
        json!({}),
        json!({"type":false,"requirement":"optional"}),
    ] {
        assert!(!source_text::scalar(&r, &a));
    }
}

#[test]
fn arrays_enumerations_and_unspecified_presence_are_refused() {
    let r = reference();
    let base = json!({"type":"url_t","requirement":"recommended"});
    assert!(source_text::scalar(&r, &base));
    let mut scalar = base.clone();
    scalar["is_array"] = json!(false);
    assert!(source_text::scalar(&r, &scalar));
    for (key, value) in [
        ("is_array", json!(true)),
        ("is_array", json!(null)),
        ("is_array", json!("false")),
        ("enum", json!({})),
        ("enum", json!(null)),
        ("requirement", json!(null)),
        ("requirement", json!("unknown")),
    ] {
        let mut a = base.clone();
        a[key] = value;
        assert!(!source_text::scalar(&r, &a), "accepted malformed {key}");
    }
    assert!(!source_text::scalar(&r, &json!({"type":"url_t"})));
}

#[test]
fn long_alias_chains_are_bounded() {
    let mut attrs = serde_json::Map::new();
    for i in 0..64 {
        attrs.insert(
            format!("alias_{i}"),
            json!({"type":format!("alias_{}",i+1)}),
        );
    }
    attrs.insert("alias_64".into(), json!({"type":"string_t"}));
    let r = json!({"dictionary":{"types":{"attributes":attrs}}});
    assert!(!source_text::scalar(
        &r,
        &json!({"type":"alias_0","requirement":"optional"})
    ));
    assert!(source_text::scalar(
        &r,
        &json!({"type":"alias_63","requirement":"optional"})
    ));
}
