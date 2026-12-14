use super::{ProtocolNumber, read};
use crate::{conversion::Refusal, raw_document::RawDocument};

#[test]
fn distinguishes_absent_and_empty_port_lists() -> Result<(), Refusal> {
    let absent = RawDocument::parse(br"{}").map_err(|_| Refusal::SourceValue)?;
    let empty = RawDocument::parse(br#"{"open_ports":[]}"#).map_err(|_| Refusal::SourceValue)?;
    assert!(read(absent.root())?.is_none());
    assert_eq!(read(empty.root())?.map(Iterator::count), Some(0));
    Ok(())
}

#[test]
fn keeps_order_duplicates_and_reported_protocol_facts() -> Result<(), Refusal> {
    let document = RawDocument::parse(
        br#"{"open_ports":[{"port":65535,"protocol_num":9223372036854775808,
             "protocol_name":"custom","vendor_flag":true},
             {"port":0,"protocol_num":-9223372036854775808},
             {"port":65535,"protocol_name":""}]}"#,
    )
    .map_err(|_| Refusal::SourceValue)?;
    let ports = read(document.root())?
        .ok_or(Refusal::SourceValue)?
        .collect::<Result<Vec<_>, _>>()?;
    assert_eq!(
        ports.iter().map(|item| item.port).collect::<Vec<_>>(),
        [65535, 0, 65535],
    );
    let first = ports.first().ok_or(Refusal::SourceValue)?;
    assert_eq!(first.protocol_name, Some("custom"));
    let Some(ProtocolNumber::Exact(number)) = first.protocol_num else {
        return Err(Refusal::SourceValue);
    };
    assert_eq!(number.canonical_token(), "9223372036854775808e0");
    assert_eq!(first.unconverted().collect::<Vec<_>>(), ["vendor_flag"]);
    assert!(matches!(
        ports.get(1).and_then(|item| item.protocol_num),
        Some(ProtocolNumber::Signed(i64::MIN))
    ));
    assert_eq!(ports.get(2).and_then(|item| item.protocol_name), Some(""));
    Ok(())
}

#[test]
fn rejects_malformed_collections_and_values() -> Result<(), Refusal> {
    for raw in [r#"{"open_ports":null}"#, r#"{"open_ports":{}}"#, "null"] {
        let document = RawDocument::parse(raw.as_bytes()).map_err(|_| Refusal::SourceValue)?;
        assert!(matches!(read(document.root()), Err(Refusal::SourceValue)));
    }
    for raw in [
        r#"{"open_ports":[null]}"#,
        r#"{"open_ports":[{}]}"#,
        r#"{"open_ports":[{"port":-1}]}"#,
        r#"{"open_ports":[{"port":65536}]}"#,
        r#"{"open_ports":[{"port":1.5}]}"#,
        r#"{"open_ports":[{"port":"53"}]}"#,
        r#"{"open_ports":[{"port":53,"protocol_num":6.2}]}"#,
        r#"{"open_ports":[{"port":53,"protocol_name":null}]}"#,
    ] {
        let document = RawDocument::parse(raw.as_bytes()).map_err(|_| Refusal::SourceValue)?;
        let first = read(document.root())?.and_then(|mut items| items.next());
        assert!(matches!(first, Some(Err(Refusal::SourceValue))), "{raw}");
    }
    Ok(())
}
