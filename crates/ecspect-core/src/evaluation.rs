//! Short-lived import reuse for related trusted metadata projections.
use crate::{Error, evaluate_in};
use nickel_lang::Context;
use serde_json::Value;

/// Shared admission bound for evaluated sources, not a Nickel interpreter budget.
/// Retained composed declarations currently reach 150,087 nodes.
pub(crate) const MAX_EVALUATED_SOURCE_NODES: usize = 200_000;

/// Recycles the interpreter after eight evaluations or any failure. This bounds
/// reuse, not interpreter memory; Nickel programs remain trusted. Never store a
/// session on a Catalogue or reuse it between compilation requests.
#[derive(Default)]
pub(crate) struct EvaluationSession {
    context: Context,
    used: u8,
}
impl EvaluationSession {
    pub(crate) fn evaluate(&mut self, source: &str) -> Result<Value, Error> {
        if self.used == 8 {
            *self = Self::default();
        }
        self.used += 1;
        let result = evaluate_in(&mut self.context, source);
        if result.is_err() {
            *self = Self::default();
        }
        result
    }
}
