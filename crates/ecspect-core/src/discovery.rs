//! Candidate retrieval only: never turns similarity into a validated mapping.
use crate::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Deserialize)]
struct Index {
    version: String,
    source_sha256: String,
    classes: BTreeMap<String, Class>,
    objects: BTreeMap<String, BTreeMap<String, Attribute>>,
}
#[derive(Deserialize)]
struct Class {
    uid: u64,
    caption: String,
    attributes: BTreeMap<String, Attribute>,
}
#[derive(Deserialize)]
struct Attribute {
    #[serde(rename = "type")]
    kind: String,
    object_type: Option<String>,
    #[serde(default)]
    is_array: bool,
    #[serde(default)]
    caption: String,
    #[serde(default)]
    description: String,
    #[serde(rename = "enum")]
    enumeration: Option<Value>,
}

fn tokens(value: &str) -> BTreeSet<String> {
    value
        .to_ascii_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty() && !matches!(*s, "ecs" | "esxi" | "event" | "sub"))
        .flat_map(|s| {
            let words = match s {
                "src" => vec!["source"],
                "dst" => vec!["destination"],
                "uid" => vec!["id"],
                "hostname" => vec!["host", "name"],
                "timestamp" => vec!["time"],
                _ => vec![s],
            };
            words.into_iter().map(str::to_owned)
        })
        .collect()
}
fn compatible(source: &str, target: &str) -> bool {
    match source {
        "ip" => target == "ip_t",
        "date" => target == "timestamp_t",
        "long" => matches!(target, "integer_t" | "long_t" | "port_t"),
        "boolean" => target == "boolean_t",
        "keyword" | "match_only_text" => matches!(
            target,
            "string_t"
                | "username_t"
                | "hostname_t"
                | "email_t"
                | "url_t"
                | "uuid_t"
                | "file_hash_t"
                | "mac_t"
        ),
        _ => false,
    }
}
struct Leaf<'a> {
    path: String,
    attr: &'a Attribute,
    many: bool,
}
fn flatten<'a>(
    attrs: &'a BTreeMap<String, Attribute>,
    index: &'a Index,
    prefix: &str,
    array_parent: bool,
    ancestors: &[&str],
    out: &mut Vec<Leaf<'a>>,
    omitted: &mut usize,
) {
    for (name, attr) in attrs {
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}.{name}")
        };
        let many = array_parent || attr.is_array;
        if let Some(object) = &attr.object_type {
            if ancestors.len() >= 3 || ancestors.contains(&object.as_str()) {
                *omitted += 1;
                continue;
            }
            if let Some(children) = index.objects.get(object) {
                let mut stack = ancestors.to_vec();
                stack.push(object);
                flatten(children, index, &path, many, &stack, out, omitted);
            } else {
                *omitted += 1;
            }
        } else if attr.kind != "object_t" {
            out.push(Leaf { path, attr, many });
        }
    }
}

pub(crate) fn suggest(
    id: &str,
    fields: &[(&str, &str, bool)],
    reference: Value,
) -> Result<Value, Error> {
    let index: Index = serde_json::from_value(reference)?;
    let context = tokens(id);
    let mut classes: Vec<_> = index
        .classes
        .iter()
        .filter_map(|(name, class)| {
            let terms = tokens(&format!("{name} {}", class.caption));
            let score = context.intersection(&terms).count();
            (score > 0).then_some((score, name, class))
        })
        .collect();
    classes.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let class_candidates: Vec<_> = classes
        .iter()
        .take(3)
        .map(|(score, name, class)| json!({"name":name,"uid":class.uid,"score":score}))
        .collect();
    let mut report = json!({"status":"candidate-retrieval-only","source_catalogue":id,
        "ocsf_version":index.version,"ocsf_source_sha256":index.source_sha256,
        "class_candidates":class_candidates,"existing_correspondences_used":false,
        "validated_links":0,"class_selection":"unresolved","fields":[]});
    let Some(best) = classes.first() else {
        return Ok(report);
    };
    if classes.get(1).is_some_and(|next| next.0 == best.0) {
        return Ok(report);
    }
    report["class_selection"] = json!({"name":best.1,"uid":best.2.uid,"status":"candidate"});
    let mut leaves = Vec::new();
    let mut omitted = 0;
    flatten(
        &best.2.attributes,
        &index,
        "",
        false,
        &[],
        &mut leaves,
        &mut omitted,
    );
    let rows: Vec<_> = fields.iter().map(|(path,kind,many)| {
        let source = tokens(path);
        let mut scored: Vec<_> = leaves.iter().filter_map(|leaf| {
            if !compatible(kind,&leaf.attr.kind) { return None; }
            let target = tokens(&leaf.path);
            let overlaps: Vec<_> = source.intersection(&target).cloned().collect();
            // Require structural lexical evidence; prose alone cannot create a link.
            if overlaps.is_empty() { return None; }
            let description = tokens(&format!("{} {}",leaf.attr.caption,leaf.attr.description));
            let score = (overlaps.len()*10 + source.intersection(&description).count().min(3)
                + usize::from(leaf.path == *path)*5).saturating_sub(leaf.path.matches('.').count());
            Some((score,leaf,overlaps))
        }).collect();
        scored.sort_by(|a,b| b.0.cmp(&a.0).then(a.1.path.cmp(&b.1.path)));
        let candidates: Vec<_> = scored.iter().take(3).map(|(score,leaf,overlaps)| {
            json!({"path":leaf.path,"score":score,"shared_tokens":overlaps,
                "ocsf_type":leaf.attr.kind,"array_on_path":leaf.many,
                "cardinality_matches":*many==leaf.many,"enum_review_required":leaf.attr.enumeration.is_some(),
                "conversion_required":*kind=="date","role_and_occurrence_review_required":true,
                "semantic_validation_required":true})
        }).collect();
        json!({"nickel_field":path,"status":if candidates.is_empty() {"unlinked"} else if scored.get(1).is_some_and(|s| s.0 == scored[0].0) {"ambiguous"} else {"candidate"},"candidates":candidates})
    }).collect();
    report["fields"] = json!(rows);
    report["omitted_recursive_or_deep_objects"] = json!(omitted);
    report["indexed_leaf_paths_in_class"] = json!(leaves.len());
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn index() -> Value {
        json!({"version":"1.9.0","source_sha256":"fixture",
            "classes":{"authentication":{"uid":3002,"caption":"Authentication","attributes":{
                "src_endpoint":{"type":"object_t","object_type":"endpoint"},
                "dst_endpoint":{"type":"object_t","object_type":"endpoint"},
                "actor":{"type":"object_t","object_type":"actor"},
                "subject":{"type":"object_t","object_type":"actor"}}}},
            "objects":{"endpoint":{"ip":{"type":"ip_t"},"port":{"type":"port_t"}},
                "actor":{"user":{"type":"object_t","object_type":"user"}},
                "user":{"name":{"type":"username_t"}}}})
    }
    #[test]
    fn ranks_role_tokens_but_keeps_ambiguity_and_unlinked_fields() -> Result<(), Error> {
        let result = suggest(
            "esxi-authentication",
            &[
                ("source.ip", "ip", false),
                ("user.name", "keyword", false),
                ("esxi.sub", "keyword", false),
            ],
            index(),
        )?;
        assert_eq!(result["class_selection"]["uid"], 3002);
        assert_eq!(
            result["fields"][0]["candidates"][0]["path"],
            "src_endpoint.ip"
        );
        assert_eq!(result["fields"][1]["status"], "ambiguous");
        assert_eq!(result["fields"][2]["status"], "unlinked");
        assert_eq!(result["validated_links"], 0);
        assert_eq!(result["existing_correspondences_used"], false);
        Ok(())
    }
    #[test]
    fn refuses_type_mismatch_and_unknown_class_context() -> Result<(), Error> {
        let result = suggest(
            "authentication",
            &[("source.ip", "boolean", false)],
            index(),
        )?;
        assert_eq!(result["fields"][0]["status"], "unlinked");
        let result = suggest("unknownvendor", &[("source.ip", "ip", false)], index())?;
        assert_eq!(result["class_selection"], "unresolved");
        Ok(())
    }
}
