use super::*;
use crate::raw_document::RawDocument;

fn compare(kind: IdentityComparison, left: &str, right: &str) -> Result<bool, IdentityReason> {
    let source =
        RawDocument::parse(left.as_bytes()).map_err(|_| IdentityReason::SourceMalformed)?;
    let target =
        RawDocument::parse(right.as_bytes()).map_err(|_| IdentityReason::ContextMalformed)?;
    compare_values(kind, Some(source.root()), Some(target.root()))
}

#[test]
fn ip_identity_accepts_equivalent_ipv6_but_not_other_addresses_or_nat_inferences() {
    for (left, right) in [
        (r#""192.0.2.1""#, r#""192.0.2.1""#),
        (r#""2001:db8::1""#, r#""2001:0db8:0:0:0:0:0:1""#),
    ] {
        assert_eq!(compare(IdentityComparison::Ip, left, right), Ok(true));
    }
    for right in [r#""192.0.2.2""#, r#""::ffff:192.0.2.1""#] {
        assert_eq!(
            compare(IdentityComparison::Ip, r#""192.0.2.1""#, right),
            Err(IdentityReason::Conflict)
        );
    }
    for wrong in [r#""invalid""#, r#""192.0.2.1/24""#, "null", "[]", "42"] {
        assert_eq!(
            compare(IdentityComparison::Ip, wrong, r#""192.0.2.1""#),
            Err(IdentityReason::SourceMalformed)
        );
        assert_eq!(
            compare(IdentityComparison::Ip, r#""192.0.2.1""#, wrong),
            Err(IdentityReason::ContextMalformed)
        );
    }
}

#[test]
fn port_identity_uses_exact_bounded_integer_values() {
    for (left, right) in [("0", "-0"), ("65535", "65535.0"), ("443", "4.43e2")] {
        assert_eq!(compare(IdentityComparison::Port, left, right), Ok(true));
    }
    assert_eq!(
        compare(IdentityComparison::Port, "443", "8443"),
        Err(IdentityReason::Conflict)
    );
    for wrong in [
        "-1",
        "65536",
        "9007199254740993",
        "443.5",
        r#""443""#,
        "null",
        "[]",
    ] {
        assert_eq!(
            compare(IdentityComparison::Port, wrong, "443"),
            Err(IdentityReason::SourceMalformed)
        );
        assert_eq!(
            compare(IdentityComparison::Port, "443", wrong),
            Err(IdentityReason::ContextMalformed)
        );
    }
}

#[test]
fn text_identity_is_explicit_nonblank_equality_without_hostname_resolution() {
    assert_eq!(
        compare(
            IdentityComparison::Text,
            r#""host.example""#,
            r#""host.example""#
        ),
        Ok(true)
    );
    for wrong in [
        r#""HOST.example""#,
        r#""host.example.""#,
        r#""other.example""#,
    ] {
        assert_eq!(
            compare(IdentityComparison::Text, r#""host.example""#, wrong),
            Err(IdentityReason::Conflict)
        );
    }
    for wrong in [r#""""#, r#""  ""#, "null", "{}"] {
        assert_eq!(
            compare(IdentityComparison::Text, wrong, r#""host.example""#),
            Err(IdentityReason::SourceMalformed)
        );
    }
}

#[test]
fn absence_is_not_null_and_one_sided_witnesses_do_not_prove_identity() -> Result<(), Error> {
    let value = RawDocument::parse(br#""host.example""#)?;
    assert_eq!(
        compare_values(IdentityComparison::Text, None, None),
        Ok(false)
    );
    assert_eq!(
        compare_values(IdentityComparison::Text, Some(value.root()), None),
        Err(IdentityReason::Missing)
    );
    assert_eq!(
        compare_values(IdentityComparison::Text, None, Some(value.root())),
        Err(IdentityReason::Missing)
    );
    Ok(())
}

#[test]
fn source_aliases_keep_ip_and_port_semantics_instead_of_erasing_them_to_primitives() {
    let reference = serde_json::json!({"dictionary":{"types":{"attributes":{
        "ip_t":{"type":"string_t"}, "port_t":{"type":"integer_t"},
        "address_alias_t":{"type":"ip_t"}, "service_alias_t":{"type":"port_t"},
        "hostname_t":{"type":"string_t"}, "loop_t":{"type":"loop_t"}
    }}}});
    for kind in ["ip_t", "address_alias_t"] {
        let attr = serde_json::json!({"type":kind});
        assert!(source_type_matches(
            IdentityComparison::Ip,
            &reference,
            &attr
        ));
        assert!(!source_type_matches(
            IdentityComparison::Text,
            &reference,
            &attr
        ));
        assert!(!source_type_matches(
            IdentityComparison::Port,
            &reference,
            &attr
        ));
    }
    for kind in ["port_t", "service_alias_t"] {
        let attr = serde_json::json!({"type":kind});
        assert!(source_type_matches(
            IdentityComparison::Port,
            &reference,
            &attr
        ));
        assert!(!source_type_matches(
            IdentityComparison::Text,
            &reference,
            &attr
        ));
    }
    for kind in ["hostname_t", "string_t"] {
        let attr = serde_json::json!({"type":kind});
        assert!(source_type_matches(
            IdentityComparison::Text,
            &reference,
            &attr
        ));
        assert!(!source_type_matches(
            IdentityComparison::Ip,
            &reference,
            &attr
        ));
    }
    for kind in ["unknown_t", "loop_t", "integer_t"] {
        for comparison in [
            IdentityComparison::Ip,
            IdentityComparison::Port,
            IdentityComparison::Text,
        ] {
            assert!(!source_type_matches(
                comparison,
                &reference,
                &serde_json::json!({"type":kind})
            ));
        }
    }
}
