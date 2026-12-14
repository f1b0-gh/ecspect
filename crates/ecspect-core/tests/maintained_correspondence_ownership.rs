use ecspect_core::{Error, catalogue::Catalogue, evaluate};
use std::{collections::BTreeSet, path::Path};

#[test]
fn maintained_correspondences_own_every_registered_module() -> Result<(), Error> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let modules = catalogue
        .entries()
        .map(|entry| entry.module.to_string_lossy().into_owned())
        .collect::<BTreeSet<_>>();
    let manifest = evaluate(&root.join("correspondences/catalogue_manifest.ncl"), None)?;
    let rows = manifest["entries"]
        .as_array()
        .ok_or_else(|| Error::Invalid("missing correspondence owners".into()))?;
    let mut owners = BTreeSet::new();
    for row in rows {
        let module = row["entry"]
            .as_str()
            .ok_or_else(|| Error::Invalid("missing correspondence owner module".into()))?;
        assert!(
            owners.insert(module.to_owned()),
            "duplicate owner for {module}"
        );
    }
    assert_eq!(
        modules.difference(&owners).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "catalogue modules without correspondence ownership"
    );
    assert_eq!(
        owners.difference(&modules).collect::<Vec<_>>(),
        Vec::<&String>::new(),
        "correspondence owners absent from catalogue"
    );
    Ok(())
}
