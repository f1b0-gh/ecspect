//! Observe the actual query-owner application inside each maintained definition.
use ecspect_core::Error;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};

const OPERATOR: &str = "library/query-native-owners.ncl";
const OBSERVATION: &str = "ecspect_query_owner_contract_witness";

struct ObservedCatalogue(PathBuf);

impl Drop for ObservedCatalogue {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn copy_directory(source: &Path, destination: &Path) -> Result<(), Error> {
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let path = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            fs::create_dir(&path)?;
            copy_directory(&entry.path(), &path)?;
        } else {
            fs::copy(entry.path(), path)?;
        }
    }
    Ok(())
}

impl ObservedCatalogue {
    fn new(root: &Path) -> Result<Self, Error> {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = std::env::var_os("ECSPECT_TEST_RUN")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let path = parent.join(format!(
            "query-owner-contract-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path)?;
        let observed = Self(path);
        for area in ["catalogue", "reference", "crates/ecspect-core/reference"] {
            let destination = observed.0.join(area);
            fs::create_dir_all(&destination)?;
            copy_directory(&root.join(area), &destination)?;
        }
        let operator = fs::read_to_string(root.join("catalogue").join(OPERATOR))?;
        // Carry the input and output through subsequent overlays. The maintained
        // function still performs the grouping at its actual point of application.
        fs::write(
            observed.0.join("catalogue").join(OPERATOR),
            format!(
                "let apply = (\n{operator}\n) in\nfun input => let output = apply input in\n\
                 output & {{ {OBSERVATION} = {{ before = input, after = output }} }}\n"
            ),
        )?;
        Ok(observed)
    }
}

#[derive(Deserialize)]
struct Grouping {
    before: Value,
    after: Value,
}

pub(super) fn check(root: &Path, definitions: &[&str]) -> Result<(), Error> {
    let source = root.join("catalogue");
    let observed = ObservedCatalogue::new(root)?;
    for definition in definitions {
        let entry = Path::new(definition).join("main.ncl");
        let live = ecspect_core::evaluate(&source.join(&entry), None)?;
        let mut traced = ecspect_core::evaluate(&observed.0.join("catalogue").join(&entry), None)?;
        let witness = traced
            .as_object_mut()
            .and_then(|record| record.remove(OBSERVATION))
            .ok_or_else(|| {
                Error::Invalid(format!("{definition} lacks its query-owner application"))
            })?;
        assert_eq!(traced, live, "{definition}");
        let Grouping { mut before, after } = serde_json::from_value(witness)?;
        for (flat, parent, child) in [
            ("event.action", "event", "action"),
            ("span.id", "span", "id"),
        ] {
            assert!(before["schema"]["fields"].get(parent).is_none());
            let leaf = before["schema"]["fields"]
                .as_object_mut()
                .and_then(|fields| fields.remove(flat))
                .ok_or_else(|| Error::Invalid(format!("{definition} lacks {flat}")))?;
            let required = leaf.get("required").cloned().unwrap_or(json!(false));
            before["schema"]["fields"][parent] =
                json!({"cardinality":"scalar", "required":required, "fields":{child:leaf}});
        }
        before["schema"]["record_json_text"]["query_info_data"]["mode"] = json!("value_exact");
        assert_eq!(after, before, "{definition}");
    }
    Ok(())
}
