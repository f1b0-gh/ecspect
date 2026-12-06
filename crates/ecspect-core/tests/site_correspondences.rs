//! Consultation must preserve qualified audit facts without putting details in inventories.
use ecspect_core::{Error, site_export, snapshot};
use serde_json::{Value, json};
use std::{env, fs, path::PathBuf};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
impl Fixture {
    fn new(name: &str, count: usize) -> Result<Self, Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN")
            .ok_or_else(|| Error::Invalid("explicit scratch root required".into()))?;
        let root = PathBuf::from(parent).join(format!(
            "site-correspondences-{name}-{}",
            std::process::id()
        ));
        fs::create_dir(&root)?;
        let fixture = Self(root);
        for directory in ["catalogue", "reference/ocsf", "correspondences", "audit"] {
            fs::create_dir_all(fixture.0.join(directory))?;
        }
        fs::write(
            fixture.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[{id="objects/example",kind="native_object",module="object.ncl"}]}"#,
        )?;
        fs::write(
            fixture.0.join("catalogue/object.ncl"),
            r#"{name="example"}"#,
        )?;
        fs::write(
            fixture.0.join("reference/ocsf/1.9.0.ncl"),
            r#"{classes={sample={caption="Sample",attributes={x={type="string_t",description="Source meaning"},y={type="long_t"}}}},objects={}}"#,
        )?;
        let verified: Vec<_> = (0..count.saturating_sub(1)).collect();
        let fields: Vec<_> = (0..count).map(|id| json!({
            "id":id,"target":"user.name","source":"class:sample.x",
            "canonical":"classes.sample.attributes.x", "group_verified":id+1<count,
            "path_verified":id+1<count, "semantic_equivalence":"not_certified",
            "nickel_definitions":["object.ncl"], "target_type":"keyword",
            "source_resolution":{"type":"string_t","owners":[["classes","sample"]]},
            "target_context":{"meaning":"Exact owner required <script>window.attacked=1</script> | [bad](javascript:alert(1))",
                "routes":[{"source_activities":[1],"context":[{"path":"network.protocol","predicate":"nonempty_text"}],
                    "source_identities":[{"source_path":["src_endpoint"],"target_owner":"source",
                        "when_present":["initiator_id"], "witnesses":[{"source_field":"ip","target_field":"ip","comparison":"ip","anchor":true}]}]}],
                "limit":9007199254740993_u64},
            "diagnostics":if id+1<count {json!([])} else {json!(["unresolved source owner"])},
            "provenance":{"declaration":"correspondences/example.ncl","qualification":"test audit, no semantic certificate"}
        })).collect();
        for (name, value) in [
            (
                "inputs.json",
                serde_json::to_value(snapshot::capture(&fixture.0)?)?,
            ),
            (
                "summary.json",
                json!({"ocsf_version":"1.9.0","source_attributes":2,"linked_attributes":1,"unlinked_attributes":1,"excluded_attributes":0,"semantic_equivalence":"not_certified"}),
            ),
            (
                "source_inventory.json",
                json!([
                {"canonical":"classes.sample.attributes.x","type":"string_t","mapping_rows":verified,"status":"paths_verified"},
                {"canonical":"classes.sample.attributes.y","type":"long_t","mapping_rows":[],"status":"unlinked"}]),
            ),
            ("fields.json", Value::Array(fields)),
            (
                "nickel_inventory.json",
                json!([{"nickel_field":"user.name","type":"keyword","definitions":["object.ncl"],"mapping_rows":verified}]),
            ),
        ] {
            fs::write(
                fixture.0.join("audit").join(name),
                serde_json::to_vec(&value)?,
            )?;
        }
        Ok(fixture)
    }
    fn export(&self) -> Result<PathBuf, Error> {
        let output = self.0.join("export");
        site_export::export(&self.0, &self.0.join("audit"), &output)?;
        Ok(output.join("knowledge"))
    }
}

#[test]
fn field_links_reveal_conditions_provenance_and_exact_numbers_only_on_detail() -> Result<(), Error>
{
    let fixture = Fixture::new("details", 2)?;
    let output = fixture.export()?;
    let source = fs::read_to_string(output.join("classes/sample.md"))?;
    assert!(
        source.contains("../correspondences/") && source.contains("/rows/0.md"),
        "source field must open its correspondence"
    );
    let targets = fs::read_to_string(output.join("targets.md"))?;
    assert!(
        targets.contains("correspondences/") && targets.contains("/targets/"),
        "target must open inverse correspondence list"
    );
    let details = fs::read_to_string(detail_path(&fixture, &output, 0)?)?;
    for fact in [
        "network.protocol",
        "nonempty",
        "src",
        "initiator",
        "comparison",
        "9007199254740993",
        "correspondences/example.ncl",
        "non certifiée",
    ] {
        assert!(details.contains(fact), "lost detail: {fact}");
    }
    for inventory in [
        source,
        targets,
        fs::read_to_string(output.join("correspondences.md"))?,
    ] {
        assert!(
            !inventory.contains("Exact owner required"),
            "detail loaded with inventory"
        );
        assert!(!inventory.contains("9007199254740993"));
    }
    Ok(())
}

#[test]
fn unverified_correspondence_remains_visible_and_hostile_metadata_is_literal() -> Result<(), Error>
{
    let fixture = Fixture::new("review", 2)?;
    let output = fixture.export()?;
    let index = fs::read_to_string(output.join("correspondences.md"))?;
    assert!(
        index.contains("/rows/1.md"),
        "review row must not disappear"
    );
    let details = fs::read_to_string(detail_path(&fixture, &output, 1)?)?;
    assert!(details.contains("unresolved source owner"));
    assert!(details.contains("<script>window.attacked=1</script>"));
    assert!(details.contains("javascript:alert(1)")); // Browser tests verify literal, inactive rendering.
    assert!(details.contains("non certifiée"));
    Ok(())
}

#[test]
fn inverse_field_navigation_is_bounded_without_losing_rows() -> Result<(), Error> {
    let fixture = Fixture::new("pages", 122)?;
    let output = fixture.export()?;
    let target_page = fs::read_to_string(output.join("targets.md"))?;
    let href = target_page
        .split("](")
        .skip(1)
        .filter_map(|part| part.split(')').next())
        .find(|href| href.contains("/targets/"))
        .ok_or_else(|| Error::Invalid("inverse target page required".into()))?;
    let inverse_path = output.join(href);
    let directory = inverse_path
        .parent()
        .ok_or_else(|| Error::Invalid("inverse parent required".into()))?;
    let mut counts = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for entry in fs::read_dir(directory)? {
        let body = fs::read_to_string(entry?.path())?;
        let links: Vec<_> = body
            .lines()
            .filter(|line| line.starts_with("| ") && line.contains("../rows/"))
            .collect();
        counts.push(links.len());
        for row in links {
            assert!(
                seen.insert(row.to_owned()),
                "duplicate row in inverse pages"
            );
        }
        assert!(!body.contains("Exact owner required"));
    }
    counts.sort_unstable();
    assert_eq!(counts, [22, 50, 50]);
    assert_eq!(seen.len(), 122);
    let targets = fs::read_to_string(output.join("targets.md"))?;
    assert!(targets.contains("[121](correspondences/"));
    Ok(())
}

fn detail_path(fixture: &Fixture, output: &std::path::Path, id: usize) -> Result<PathBuf, Error> {
    let source = fs::read_to_string(output.join("classes/sample.md"))?;
    let suffix = format!("/rows/{id}.md");
    let href = source
        .split("](")
        .skip(1)
        .filter_map(|part| part.split(')').next())
        .find(|href| href.ends_with(&suffix))
        .ok_or_else(|| Error::Invalid("field detail link required".into()))?;
    let _ = fixture;
    Ok(output.join("classes").join(href))
}

#[test]
fn review_old_link_does_not_alias_new_audit_with_same_nickel() -> Result<(), Error> {
    let first = Fixture::new("review-version-a", 2)?;
    let second = Fixture::new("review-version-b", 2)?;
    let path = second.0.join("audit/fields.json");
    let mut fields: Value = serde_json::from_slice(&fs::read(&path)?)?;
    fields[0]["target"] = json!("user.full_name");
    fs::write(path, serde_json::to_vec(&fields)?)?;
    let path = second.0.join("audit/nickel_inventory.json");
    let mut targets: Value = serde_json::from_slice(&fs::read(&path)?)?;
    targets[0]["nickel_field"] = json!("user.full_name");
    fs::write(path, serde_json::to_vec(&targets)?)?;
    assert_eq!(
        snapshot::capture(&first.0)?.sha256,
        snapshot::capture(&second.0)?.sha256
    );
    let a = first.export()?;
    let b = second.export()?;
    let a_path = detail_path(&first, &a, 0)?.canonicalize()?;
    let b_path = detail_path(&second, &b, 0)?.canonicalize()?;
    let a_relative = a_path
        .strip_prefix(a.canonicalize()?)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    let b_relative = b_path
        .strip_prefix(b.canonicalize()?)
        .map_err(|error| Error::Invalid(error.to_string()))?;
    assert_ne!(
        a_relative, b_relative,
        "cached link aliases a different correspondence under identical Nickel"
    );
    assert!(
        !b.join(a_relative).exists(),
        "old link must not silently resolve to another audit"
    );
    Ok(())
}

#[test]
fn review_rows_are_linked_from_resolved_source_and_target() -> Result<(), Error> {
    let fixture = Fixture::new("review-navigation", 2)?;
    let output = fixture.export()?;
    let source = fs::read_to_string(output.join("classes/sample.md"))?;
    assert!(
        source.contains("/rows/1.md"),
        "source hides its resolved review row"
    );
    let targets = fs::read_to_string(output.join("targets.md"))?;
    let href = targets
        .split("](")
        .skip(1)
        .filter_map(|part| part.split(')').next())
        .find(|href| href.contains("/targets/"))
        .ok_or_else(|| Error::Invalid("inverse link required".into()))?;
    let inverse = fs::read_to_string(output.join(href))?;
    assert!(
        inverse.contains("../rows/1.md"),
        "target hides its resolved review row"
    );
    assert!(inverse.contains("À revoir"));
    Ok(())
}

#[test]
fn review_full_literal_metadata_retains_shapes_and_patterns() -> Result<(), Error> {
    let fixture = Fixture::new("review-literals", 2)?;
    let path = fixture.0.join("audit/fields.json");
    let mut fields: Value = serde_json::from_slice(&fs::read(&path)?)?;
    fields[0]["target_context"]["literal_cases"] = json!({
        "patterns":["--flag","a...b","~~must_match~~","https://example.invalid/","```","|","\\","\n"],
        "array":["v"],"object":{"0":"v"}});
    fs::write(path, serde_json::to_vec(&fields)?)?;
    let output = fixture.export()?;
    let body = fs::read_to_string(detail_path(&fixture, &output, 0)?)?;
    let mut fence = String::new();
    let mut block = String::new();
    let mut decoded = None;
    for line in body.lines() {
        if fence.is_empty() && line.len() >= 3 && line.chars().all(|c| c == '`') {
            fence = line.to_owned();
        } else if !fence.is_empty() && line == fence {
            if let Ok(value) = serde_json::from_str::<Value>(&block) {
                decoded = Some(value);
            }
            fence.clear();
            block.clear();
        } else if !fence.is_empty() {
            block.push_str(line);
            block.push('\n');
        }
    }
    assert_eq!(
        decoded,
        Some(fields[0].clone()),
        "literal copy must preserve arrays, objects and exact metadata"
    );
    Ok(())
}
