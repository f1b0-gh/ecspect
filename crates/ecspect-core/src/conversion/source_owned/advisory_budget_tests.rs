use super::*;

fn warning() -> Result<SourceAdvisory, Refusal> {
    SourceAdvisory::enum_label_difference(
        "packet",
        "encoding_id",
        "encoding",
        1,
        "/packet_list/2",
        &mut 65536,
    )
}
#[test]
fn enum_advisory_preserves_occurrence_provenance_and_requires_budget()
-> Result<(), Box<dyn std::error::Error>> {
    let advisory = warning().map_err(|e| format!("{e:?}"))?;
    assert_eq!(advisory.id, "enum_label_differs_from_caption");
    assert_eq!(advisory.source_pointer, "/packet_list/2/encoding");
    assert_eq!(
        advisory.source_reference,
        "/objects/packet/attributes/encoding_id/enum/1"
    );
    assert_eq!(advisory.related_fields, ["encoding_id", "encoding"]);
    assert!(matches!(
        SourceAdvisory::enum_label_difference(
            "packet",
            "encoding_id",
            "encoding",
            1,
            "/packet_list/2",
            &mut 1
        ),
        Err(Refusal::OutputLimit)
    ));
    Ok(())
}
#[test]
fn aggregate_advisory_overflow_refuses_without_changing_retained_warnings()
-> Result<(), Box<dyn std::error::Error>> {
    let mut retained = vec![warning().map_err(|e| format!("{e:?}"))?];
    SourceAdvisory::append_bounded(
        &mut retained,
        vec![warning().map_err(|e| format!("{e:?}"))?],
    )
    .map_err(|e| format!("{e:?}"))?;
    assert_eq!(retained.len(), 2);
    let before = serde_json::to_value(&retained)?;
    let mut large = warning().map_err(|e| format!("{e:?}"))?;
    large.meaning = "\u{0001}".repeat(200_000);
    assert!(matches!(
        SourceAdvisory::append_bounded(&mut retained, vec![large]),
        Err(Refusal::OutputLimit)
    ));
    assert_eq!(serde_json::to_value(&retained)?, before);
    let many = (0..4097)
        .map(|_| warning())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("{e:?}"))?;
    assert!(matches!(
        SourceAdvisory::append_bounded(&mut retained, many),
        Err(Refusal::OutputLimit)
    ));
    assert_eq!(serde_json::to_value(&retained)?, before);
    Ok(())
}
