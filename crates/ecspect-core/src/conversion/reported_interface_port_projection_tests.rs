use super::{Output, Slots};
use crate::{Error, conversion::Refusal, raw_document::RawDocument};
use serde_json::{Value, json};

fn rule() -> Result<Value, Error> {
    Ok(serde_json::from_str(include_str!(env!(
        "ECSPECT_TEST_PORT_RULE"
    )))?)
}

fn render(slots: &Slots, raw: &[u8], budget: &mut usize) -> Result<Option<Output>, Refusal> {
    let doc = RawDocument::parse(raw).map_err(|_| Refusal::SourceValue)?;
    slots.render(doc.root(), "/interface", "/native", budget)
}

#[test]
fn renders_nickel_slots_and_indexes_each_occurrence() -> Result<(), Error> {
    let rule = rule()?;
    for (mode, prefix) in [("observed", ""), ("requested", "desired_")] {
        let slots = Slots::compile(rule[mode].clone())?;
        let result = render(
            &slots,
            br#"{"open_ports":[{"port":53,"protocol_name":"udp",
                "protocol_num":18446744073709551616,"a/b~":false},
                {"port":53,"protocol_num":17}]}"#,
            &mut 8192,
        )
        .ok()
        .flatten()
        .ok_or_else(|| Error::Invalid("Port projection was refused".into()))?;
        let port = format!("{prefix}port");
        let name = format!("{prefix}protocol_name");
        let num = format!("{prefix}protocol_num");
        let exact = format!("{prefix}protocol_num_decimal");
        assert_eq!(
            json!(result.values),
            json!([
                {(port.clone()):53,(name.clone()):"udp",(exact.clone()):"18446744073709551616"},
                {(port.clone()):53,(num.clone()):17},
            ])
        );
        assert_eq!(
            result.fields,
            [
                ("/interface/open_ports".into(), "/native/open_ports".into()),
                (
                    "/interface/open_ports/0".into(),
                    "/native/open_ports/0".into()
                ),
                (
                    "/interface/open_ports/0/port".into(),
                    format!("/native/open_ports/0/{port}")
                ),
                (
                    "/interface/open_ports/0/protocol_name".into(),
                    format!("/native/open_ports/0/{name}")
                ),
                (
                    "/interface/open_ports/0/protocol_num".into(),
                    format!("/native/open_ports/0/{exact}")
                ),
                (
                    "/interface/open_ports/1".into(),
                    "/native/open_ports/1".into()
                ),
                (
                    "/interface/open_ports/1/port".into(),
                    format!("/native/open_ports/1/{port}")
                ),
                (
                    "/interface/open_ports/1/protocol_num".into(),
                    format!("/native/open_ports/1/{num}")
                ),
            ]
        );
        assert_eq!(result.unconverted, ["/interface/open_ports/0/a~1b~0"]);
    }
    Ok(())
}

#[test]
fn refuses_bounded_work_without_consuming_the_budget() -> Result<(), Error> {
    let slots = Slots::compile(rule()?["observed"].clone())?;
    for (input, expected) in [
        (
            br#"{"open_ports":[{"port":8,"protocol_num":1e1000000000}]}"#.as_slice(),
            Refusal::OutputLimit,
        ),
        (
            br#"{"open_ports":[{"port":8},{"port":65536}]}"#.as_slice(),
            Refusal::SourceValue,
        ),
    ] {
        let mut budget = 8192;
        let error = render(&slots, input, &mut budget).err();
        assert_eq!(
            error.map(|value| format!("{value:?}")),
            Some(format!("{expected:?}"))
        );
        assert_eq!(budget, 8192);
    }
    assert!(matches!(render(&slots, br"{}", &mut 0), Ok(None)));
    let empty = render(&slots, br#"{"open_ports":[]}"#, &mut 8192)
        .ok()
        .flatten()
        .ok_or_else(|| Error::Invalid("Missing empty projection".into()))?;
    assert!(empty.values.is_empty());
    assert_eq!(
        empty.fields,
        [("/interface/open_ports".into(), "/native/open_ports".into())]
    );
    Ok(())
}

#[test]
fn rejects_conflicting_or_unsafe_target_slots() -> Result<(), Error> {
    let mut conflicting = rule()?["observed"].clone();
    conflicting["protocol_name"]["target"] = json!("port");
    assert!(Slots::compile(conflicting).is_err());
    let mut unsafe_slot = rule()?["observed"].clone();
    unsafe_slot["protocol_num"]["exact_decimal"] = json!("protocol/decimal");
    assert!(Slots::compile(unsafe_slot).is_err());
    Ok(())
}
