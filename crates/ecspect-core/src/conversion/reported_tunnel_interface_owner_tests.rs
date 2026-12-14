use super::{Owner, bind};
use crate::{Error, conversion::Refusal, raw_document::RawDocument};

const INLINE: &[u8] = br#"{"event":{"ecspect":{"tunnel":{"interface":{"ip_ref":"/observer/ip"}}}},
    "observer":{"ip":"2001:db8::1"}}"#;
const LINKED: &[u8] = br#"{"event":{"ecspect":{"tunnel":{"interface_ref":"/entity/target/1"}}},
    "entity":{"target":[{"id":"tun0","ecspect":{"context":{"role":"network_interface"}}},
      {"id":"tun0","ecspect":{"context":{"role":"network_interface"},
       "network_interface":{"source":{"uid_ref":"/entity/target/1/id"}}}}]}}"#;

#[test]
fn binds_only_the_selected_inline_or_linked_interface() -> Result<(), Error> {
    let inline = RawDocument::parse(INLINE)?;
    let source = RawDocument::parse(br#"{"ip":"2001:0db8:0:0::1","open_ports":[{"port":443}]}"#)?;
    assert!(matches!(
        bind(source.root(), inline.root(), inline.root()),
        Ok(Owner::Inline)
    ));
    let linked = RawDocument::parse(LINKED)?;
    let source = RawDocument::parse(br#"{"uid":"tun0","open_ports":[{"port":443}]}"#)?;
    assert!(matches!(
        bind(source.root(), linked.root(), linked.root()),
        Ok(Owner::Linked("/entity/target/1"))
    ));
    Ok(())
}

#[test]
fn refuses_missing_mismatched_and_retargeted_witnesses() -> Result<(), Error> {
    let inline = RawDocument::parse(INLINE)?;
    for raw in [
        br#"{"open_ports":[{"port":443}]}"#.as_slice(),
        br#"{"ip":"2001:db8::2"}"#.as_slice(),
        br#"{"ip":"2001:db8::1","uid":"unknown"}"#.as_slice(),
    ] {
        let source = RawDocument::parse(raw)?;
        assert!(matches!(
            bind(source.root(), inline.root(), inline.root()),
            Err(Refusal::Association)
        ));
    }
    let prior = RawDocument::parse(LINKED)?;
    let changed = RawDocument::parse(
        br#"{"event":{"ecspect":{"tunnel":{"interface_ref":"/entity/target/0"}}},
      "entity":{"target":[{"id":"tun0","ecspect":{"context":{"role":"network_interface"},
       "network_interface":{"source":{"uid_ref":"/entity/target/0/id"}}}}]}}"#,
    )?;
    let source = RawDocument::parse(br#"{"uid":"tun0"}"#)?;
    assert!(matches!(
        bind(source.root(), prior.root(), changed.root()),
        Err(Refusal::Association)
    ));
    let redirected = RawDocument::parse(
        br#"{"event":{"ecspect":{"tunnel":{"interface":{"ip_ref":"/observer/ip/1"}}}},
        "observer":{"ip":["2001:db8::1","2001:db8::1"]}}"#,
    )?;
    let source = RawDocument::parse(br#"{"ip":"2001:db8::1"}"#)?;
    assert!(matches!(
        bind(source.root(), inline.root(), redirected.root()),
        Err(Refusal::Association)
    ));
    Ok(())
}
