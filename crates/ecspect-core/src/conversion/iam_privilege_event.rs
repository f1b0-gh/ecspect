//! Traverse the reported IAM results before emitting any candidate bytes.
use super::{
    Refusal, iam_analysis_identity,
    iam_capability_privileges::{Batch, Receipt},
    iam_privilege_values,
};
use crate::raw_document::{Kind, RawNode};
use std::collections::BTreeSet;

pub(super) struct Conversion<'a> {
    pub(super) candidate: Option<String>,
    pub(super) capabilities: Vec<([usize; 3], Receipt<'a>)>,
    pub(super) present: bool,
}

/// Both native records must have passed the selected IAM validation plan.
pub(super) fn project<'a>(
    prepared: &iam_privilege_values::Prepared,
    source: RawNode<'a>,
    original: RawNode<'_>,
    staged: RawNode<'_>,
) -> Result<Conversion<'a>, Refusal> {
    let Some(analyses) = list(source, "permission_analysis_results")? else {
        return Ok(Conversion {
            candidate: None,
            capabilities: Vec::new(),
            present: false,
        });
    };
    let mut batch = Batch::new(original, staged)?;
    let mut capabilities = Vec::new();
    let mut selected = BTreeSet::new();
    for (analysis_index, analysis) in analyses.enumerate() {
        let Some(services) = list(analysis, "service_privilege_analysis_list")? else {
            continue;
        };
        let mut owner = None;
        for (service_index, service) in services.enumerate() {
            let Some(reports) = list(service, "privilege_attack_info_list")? else {
                continue;
            };
            for (capability_index, capability) in reports.enumerate() {
                let analysis_target = match owner {
                    Some(index) => index,
                    None => {
                        let index = iam_analysis_identity::select(analysis, original, staged)?;
                        if !selected.insert(index) {
                            return Err(Refusal::SourceContextIdentity);
                        }
                        owner = Some(index);
                        index
                    }
                };
                let receipt = batch.add(prepared, (service, capability), analysis_target)?;
                capabilities.push(([analysis_index, service_index, capability_index], receipt));
            }
        }
    }
    Ok(Conversion {
        candidate: batch.finish()?,
        capabilities,
        present: true,
    })
}

fn list<'a>(
    node: RawNode<'a>,
    field: &str,
) -> Result<Option<impl ExactSizeIterator<Item = RawNode<'a>>>, Refusal> {
    if node.kind() != Kind::Object {
        return Err(Refusal::SourceValue);
    }
    node.get(field)
        .map(|value| value.items().ok_or(Refusal::SourceValue))
        .transpose()
}
