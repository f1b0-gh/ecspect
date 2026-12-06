use super::*;
use crate::conversion::reference_text::ReferenceChainVerification;

fn complete() -> ReferenceChainVerification {
    ReferenceChainVerification {
        source: "/s".into(),
        anchor: "/a".into(),
        references: vec!["/r".into(), "/q".into()],
        target: Some("/t".into()),
    }
}

#[test]
fn includes_complete_and_absent_chains_in_the_existing_budget() {
    assert_eq!(retain_reference_chains(7, &[complete()], 17), Some(17));
    assert_eq!(retain_reference_chains(7, &[complete()], 16), None);
    let absent = ReferenceChainVerification {
        source: "/s".into(),
        anchor: "/a".into(),
        references: vec![],
        target: None,
    };
    assert_eq!(retain_reference_chains(3, &[absent], 7), Some(7));
}

#[test]
fn refuses_aggregate_excess_and_integer_overflow() {
    assert_eq!(
        retain_reference_chains(3, &[complete(), complete()], 22),
        None
    );
    assert_eq!(
        retain_reference_chains(3, &[complete(), complete()], 23),
        Some(23)
    );
    assert_eq!(
        retain_reference_chains(usize::MAX - 1, &[complete()], usize::MAX),
        None
    );
}

#[test]
fn empty_chains_preserve_the_existing_budget() {
    assert_eq!(retain_reference_chains(10, &[], 10), Some(10));
    assert_eq!(retain_reference_chains(11, &[], 10), None);
}

#[test]
fn wrapper_presence_scope_and_pairs_share_the_aggregate_evidence_budget() {
    use crate::conversion::{
        OccurrencePair, SourceFieldPresenceVerification, TargetScopeVerification, TargetTextScope,
    };
    let presence = SourceFieldPresenceVerification {
        field: "values".into(),
        excluded: vec!["/items/0".into()],
    };
    let scope = TargetScopeVerification {
        scope: TargetTextScope {
            field: "binding".into(),
            value: "display".into(),
        },
        excluded: vec!["/process/1/parent".into()],
    };
    let wrappers = [OccurrencePair {
        source: "/items/1".into(),
        target: "/process/0".into(),
    }];
    let limit = Limits::default().max_bytes;
    assert_eq!(
        retain_wrapper_evidence(limit - 63, Some(&presence), Some(&scope), &wrappers, limit),
        Some(limit)
    );
    assert_eq!(
        retain_wrapper_evidence(limit - 62, Some(&presence), Some(&scope), &wrappers, limit),
        None
    );
    assert_eq!(
        retain_wrapper_evidence(usize::MAX - 1, Some(&presence), None, &[], usize::MAX),
        None
    );
    assert_eq!(
        retain_wrapper_evidence(limit, None, None, &[], limit),
        Some(limit)
    );
    assert_eq!(
        retain_wrapper_evidence(limit + 1, None, None, &[], limit),
        None
    );
}
