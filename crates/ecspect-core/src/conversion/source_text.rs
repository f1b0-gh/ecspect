//! Textual source admission, not lexical or complete OCSF conformance.
use serde_json::Value;

pub(super) fn text_type(reference: &Value, attr: &Value) -> bool {
    let mut kind = attr["type"].as_str();
    // Resolve aliases from the pinned dictionary, never from a name heuristic.
    // A malformed cycle or overly long chain fails closed.
    for _ in 0..32 {
        match kind {
            Some("string_t") => return true,
            Some(name) => {
                kind = reference["dictionary"]["types"]["attributes"][name]["type"].as_str();
            }
            None => return false,
        }
    }
    false
}

pub(super) fn scalar(reference: &Value, attr: &Value) -> bool {
    with_shape(reference, attr, false)
}

pub(super) fn with_shape(reference: &Value, attr: &Value, array: bool) -> bool {
    let shape = if array {
        attr["is_array"] == true
    } else {
        matches!(attr.get("is_array"), None | Some(Value::Bool(false)))
    };
    text_type(reference, attr)
        && shape
        && attr.get("enum").is_none()
        && matches!(
            attr["requirement"].as_str(),
            Some("required" | "recommended" | "optional")
        )
}

/// Require the pinned IP alias chain, not arbitrary text that happens to parse.
pub(super) fn ip_type(reference: &Value, attr: &Value) -> bool {
    let mut kind = attr["type"].as_str();
    for _ in 0..32 {
        match kind {
            Some("ip_t") => return text_type(reference, attr),
            Some(name) => {
                kind = reference["dictionary"]["types"]["attributes"][name]["type"].as_str()
            }
            None => return false,
        }
    }
    false
}

#[cfg(test)]
mod ip_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn ip_aliases_require_pinned_ip_semantics_and_text_representation() {
        let reference = json!({"dictionary":{"types":{"attributes":{
            "ip_t":{"type":"string_t"},"alias":{"type":"ip_t"},"loop":{"type":"loop"}
        }}}});
        for kind in ["ip_t", "alias"] {
            assert!(ip_type(&reference, &json!({"type":kind})));
        }
        for kind in ["string_t", "keyword", "loop", "unknown"] {
            assert!(!ip_type(&reference, &json!({"type":kind})));
        }
        let mut wrong = reference;
        wrong["dictionary"]["types"]["attributes"]["ip_t"]["type"] = json!("integer_t");
        assert!(!ip_type(&wrong, &json!({"type":"ip_t"})));
    }
}
