//! Resolve an additive declaration only after the existing global object checks.
use super::{RESULT_BYTES, bounded, encoded_size, invalid};
use crate::{
    Error,
    catalogue::{Catalogue, Kind},
    compatibility::Compatibility,
    evaluation::EvaluationSession,
    model::{self, Definition},
};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Serialize)]
struct Candidate<'a> {
    origin: &'a str,
    field: &'a Value,
    owner: Owner<'a>,
    documentation_status: &'a str,
    ownership_admission: &'a str,
}
#[derive(Serialize)]
struct Owner<'a> {
    id: &'a str,
    kind: Kind,
    module: &'a std::path::Path,
    evaluated_sha256: &'a str,
    pointer: &'a str,
}

pub(super) fn resolve(catalogue: &Catalogue, path: &str) -> Result<Option<Value>, Error> {
    // 791 maintained objects total 787,543 encoded bytes / 32,451 nodes.
    // Bound retained typed objects in aggregate, not only each evaluated source.
    // This excludes Nickel interpreter allocations before evaluation returns.
    resolve_with_budget(catalogue, path, 16 * 1024 * 1024, 200_000)
}

fn resolve_with_budget(
    catalogue: &Catalogue,
    path: &str,
    mut bytes_left: usize,
    mut nodes_left: usize,
) -> Result<Option<Value>, Error> {
    let mut objects = BTreeMap::new();
    let mut found = None;
    let mut evaluator = EvaluationSession::default();
    for entry in catalogue
        .entries()
        .filter(|entry| matches!(entry.kind, Kind::NativeObject | Kind::ExtensionObject))
    {
        let value = catalogue.definition_in_session(&entry.id, &mut evaluator)?;
        let (bytes, nodes) = bounded(&value)?;
        bytes_left = bytes_left
            .checked_sub(bytes)
            .ok_or_else(|| invalid("consultation ownership aggregate byte budget exceeded"))?;
        nodes_left = nodes_left
            .checked_sub(nodes)
            .ok_or_else(|| invalid("consultation ownership aggregate node budget exceeded"))?;
        // Serde accepts positional structs, but those cannot substantiate named
        // field provenance. Keep this restriction local to consultation.
        if !value.is_object()
            || value.get("fields").is_some_and(|fields| {
                fields
                    .as_array()
                    .is_none_or(|fields| fields.iter().any(|field| !field.is_object()))
            })
        {
            return Err(invalid(
                "consultation ownership requires named object and field declarations",
            ));
        }
        let object =
            match model::decode(entry.kind, value.clone()).map_err(|source| Error::Definition {
                id: entry.id.clone(),
                source: Box::new(source),
            })? {
                Definition::NativeObject(object) | Definition::ExtensionObject(object) => object,
                _ => return Err(invalid("expected object declaration")),
            };
        if let Some((index, declaration)) = object
            .fields
            .iter()
            .enumerate()
            .find(|(_, field)| field.path == path)
        {
            let hash: String = Sha256::digest(serde_json::to_vec(&value)?)
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            let pointer = format!("/fields/{index}");
            let field = value
                .pointer(&pointer)
                .ok_or_else(|| invalid("consultation owner field pointer does not resolve"))?;
            let candidate = Candidate {
                origin: "ecspect",
                field,
                owner: Owner {
                    id: &entry.id,
                    kind: entry.kind,
                    module: &entry.module,
                    evaluated_sha256: &hash,
                    pointer: &pointer,
                },
                documentation_status: if declaration.description.is_some() {
                    "description_authored"
                } else {
                    "description_not_authored"
                },
                ownership_admission: "checked",
            };
            // Measure the borrowed candidate before allocating its owned JSON.
            // Never return it before all competing owners are checked.
            encoded_size(&candidate, RESULT_BYTES)?;
            found = Some(serde_json::to_value(&candidate)?);
        }
        objects.insert(entry.id.clone(), object);
    }
    let findings = Compatibility::load()?.check_objects(&objects);
    if !findings.is_empty() {
        return Err(invalid(&format!(
            "additive field ownership admission failed: {findings:?}"
        )));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, path::PathBuf};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn ownership_budget_counts_all_objects_before_retaining_them() -> Result<(), Error> {
        let parent = env::var_os("ECSPECT_TEST_RUN").ok_or_else(|| invalid("test run required"))?;
        let fixture =
            Fixture(PathBuf::from(parent).join(format!("owner-budget-{}", std::process::id())));
        fs::create_dir(&fixture.0)?;
        fs::create_dir(fixture.0.join("catalogue"))?;
        fs::write(
            fixture.0.join("catalogue/manifest.ncl"),
            r#"{format_version=1,ecs_version="9.5.0",entries=[
                {id="objects/a",kind="extension_object",module="a.ncl"},
                {id="objects/b",kind="extension_object",module="b.ncl"}]}"#,
        )?;
        for name in ["a", "b"] {
            fs::write(
                fixture.0.join(format!("catalogue/{name}.ncl")),
                format!(r#"{{name="{name}",instantiated_as="{name}",roles=["target"],fields=[]}}"#),
            )?;
        }
        let catalogue = Catalogue::load(&fixture.0)?;
        // Each object has six JSON value nodes and 65 encoded bytes.
        assert!(resolve_with_budget(&catalogue, "ecspect.target.absent.id", 130, 12)?.is_none());
        let byte_overflow = resolve_with_budget(&catalogue, "ecspect.target.absent.id", 129, 12);
        let node_overflow = resolve_with_budget(&catalogue, "ecspect.target.absent.id", 130, 11);
        assert!(
            byte_overflow.is_err(),
            "two individually admissible objects exceed the byte budget"
        );
        assert!(
            node_overflow.is_err(),
            "two individually admissible objects exceed the node budget"
        );
        Ok(())
    }
}
