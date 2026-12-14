#[path = "support/flattened.rs"]
mod fixture;
use ecspect_core::Error;
use fixture::{Fixture, compiled};
use std::fs;

#[test]
fn native_flattened_domains_allow_object_arrays_and_still_reject_nonobjects() -> Result<(), Error> {
    for declaration in [
        "\"event.dataset\"={cardinality=\"scalar\"}",
        "\"dll.pe.go_imports\"={cardinality=\"scalar_or_array\"}",
    ] {
        let f = Fixture::new()?;
        fs::write(
            f.0.join("catalogue/record.ncl"),
            format!("{{record=\"raw\",schema={{format_version=1,fields={{{declaration}}}}}}}"),
        )?;
        let plan = compiled(&f)?;
        for (literal, accepted) in [
            ("{}", true),
            (r#"{"literal.key":[1e400,null,{"x":false}]}"#, true),
            ("[]", true),
            ("[{}]", true),
            (r#"[{},{"literal.key":[1e400,null,{"x":false}]}]"#, true),
            ("42", false),
            ("null", false),
            ("false", false),
            (r#""wrong""#, false),
            ("[{} ,42]", false),
            ("[null]", false),
        ] {
            let raw = format!(
                r#"{{"event":{{"dataset":"test.raw"}},"dll":{{"pe":{{"go_imports":{literal}}}}}}}"#
            );
            let report = plan.validate_raw("raw", raw.as_bytes())?;
            assert_eq!(
                report.structure_valid(),
                accepted,
                "{declaration}/{literal}: {report:?}"
            );
        }
    }
    Ok(())
}

#[test]
fn selected_scalar_constraint_still_refuses_flattened_arrays() -> Result<(), Error> {
    let f = Fixture::new()?;
    fs::write(
        f.0.join("catalogue/record.ncl"),
        r#"{record="raw",schema={format_version=1,fields={"dll.pe.go_imports"={cardinality="scalar"}}}}"#,
    )?;
    let plan = compiled(&f)?;
    for (literal, accepted) in [("{}", true), ("[]", false), ("[{}]", false)] {
        let raw = format!(
            r#"{{"event":{{"dataset":"test.raw"}},"dll":{{"pe":{{"go_imports":{literal}}}}}}}"#
        );
        let report = plan.validate_raw("raw", raw.as_bytes())?;
        assert_eq!(report.structure_valid(), accepted, "{literal}: {report:?}");
    }
    Ok(())
}
