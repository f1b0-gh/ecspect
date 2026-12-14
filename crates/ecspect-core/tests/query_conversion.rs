//! Regression coverage for query identity, local projection and native owners.
//! Synthetic association tests do not claim complete OCSF conversion.
use std::path::PathBuf;

fn catalogue_root() -> PathBuf {
    std::env::var_os("ECSPECT_NATIVE_CATALOGUE")
        .or_else(|| std::env::var_os("ECSPECT_QUERY_ROOT"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../.."))
}

#[path = "query/declaration.rs"]
mod declaration;
#[path = "query/native.rs"]
mod native;
#[path = "query/numeric.rs"]
mod numeric;
#[path = "query/owners.rs"]
mod owners;
#[path = "query/timestamp.rs"]
mod timestamp;
#[path = "query/uid.rs"]
mod uid;
