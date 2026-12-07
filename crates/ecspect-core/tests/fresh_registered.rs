//! Authenticated native correspondence preparation must expose fresh WHOIS construction.
use ecspect_core::{Error, catalogue::Catalogue, conversion::ConversionPlan};
use std::path::PathBuf;
#[test]
fn fresh_whois_declaration_prepares_all_authored_routes() -> Result<(), Error> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let catalogue = Catalogue::load(&root)?;
    let plan = ConversionPlan::load(
        &catalogue,
        "ocsf.osint_inventory_info.whois.osint_inventory",
    )?;
    assert_eq!(plan.routes().len(), 3);
    assert!(
        plan.source_descriptions()
            .contains_key("osint.whois.autonomous_system.number")
    );
    for parent in [
        "osint.whois.autonomous_system",
        "osint.whois.domain_contacts.location",
    ] {
        assert!(
            plan.source_descriptions()
                .get(parent)
                .is_some_and(|text| !text.trim().is_empty()),
            "missing parent meaning: {parent}"
        );
    }
    Ok(())
}
