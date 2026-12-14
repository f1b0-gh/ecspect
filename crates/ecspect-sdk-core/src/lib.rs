//! Native selected validation and bounded publication primitives.
//! Structural validation does not certify producer semantics or publication.
#![forbid(unsafe_code)]
pub use ecspect_core::{
    Error, analytics, catalogue, compatibility, compilation, conversion, dataset, ecs, elastic,
    model, observables, packages, publication, raw_document, snapshot, validation,
};

pub mod descriptor_store;

#[cfg(feature = "analytics")]
pub mod parquet_native;

/// SQL metadata contract; no client or runtime is constructed.
pub mod observable_sql;

pub mod observation_history;
