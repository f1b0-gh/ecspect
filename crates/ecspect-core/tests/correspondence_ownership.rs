//! Every maintained catalogue definition must remain visible to the complete audit.
use ecspect_core::{Error, catalogue::Catalogue, evaluate};
use std::{collections::BTreeSet, path::Path};

#[test]
fn maintained_correspondence_manifest_covers_every_catalogue_owner() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let manifest = evaluate(&root.join("correspondences/catalogue_manifest.ncl"), None)?;
    let entries = manifest["entries"]
        .as_array()
        .ok_or_else(|| Error::Invalid("correspondence entries must be an array".into()))?;
    let mut modules = BTreeSet::new();
    let mut aliases = BTreeSet::new();
    for entry in entries {
        let module = entry["entry"]
            .as_str()
            .ok_or_else(|| Error::Invalid("correspondence module must be text".into()))?;
        let alias = entry["yaml"]
            .as_str()
            .ok_or_else(|| Error::Invalid("correspondence alias must be text".into()))?;
        assert!(
            !alias.is_empty() && aliases.insert(alias),
            "duplicate or empty alias"
        );
        assert!(
            modules.insert(module.to_owned()),
            "duplicate module {module}"
        );
    }
    let declared = catalogue
        .entries()
        .map(|entry| entry.module.to_string_lossy().into_owned())
        .collect::<BTreeSet<_>>();
    assert_eq!(
        declared.difference(&modules).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "catalogue definitions missing from correspondence ownership"
    );
    assert_eq!(
        modules.difference(&declared).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "correspondence ownership refers to undeclared catalogue definitions"
    );
    Ok(())
}
