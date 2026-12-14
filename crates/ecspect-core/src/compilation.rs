//! Optional cold-preparation observations; no event data or admission verdicts.
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompilationPhase {
    /// Snapshot, pinned references, release and configurations; items = 1 + dataset count.
    Inputs,
    /// Naming metadata and selected-name resolution; items = indexed declarations.
    Names,
    /// Object evaluation and schema-compiler admission; items = object declarations.
    Objects,
    /// Selected definition evaluation and native compilation; items = selected plans.
    Selections,
    /// Final snapshot and source identity; items = fingerprinted selected plans.
    SourceCheck,
}

/// Emitted only after successful phase completion. Callback time is excluded from
/// the next phase. Timings are diagnostic, never part of a source fingerprint.
#[derive(Debug, Clone, Copy)]
pub struct CompilationProgress {
    pub phase: CompilationPhase,
    pub elapsed: Duration,
    pub items: usize,
}
