//! Record injectivity must not forbid multi-input scalar transformations.
use ecspect_core::conversion;
#[path = "../src/conversion/anchored_records/associated/ownership.rs"]
mod ownership;
#[test]
fn shared_scalar_provenance_is_allowed_but_shared_record_identity_is_not() {
    let fields = [
        ("/source/0", "/target/0"),
        ("/source/0/uid", "/target/0/id"),
        ("/source/0/uid_numeric", "/target/0/id"),
        ("/source/1", "/target/1"),
    ];
    assert!(
        ownership::check(fields, ["/source/0", "/source/1"], &mut 4096).is_ok(),
        "several inputs may justify one scalar value without merging record occurrences"
    );
    let alias = [("/source/0", "/target/0"), ("/source/1", "/target/0")];
    assert!(ownership::check(alias, ["/source/0", "/source/1"], &mut 4096).is_err());
    assert!(ownership::check(fields, ["/source/0", "/source/1"], &mut 0).is_err());
}
