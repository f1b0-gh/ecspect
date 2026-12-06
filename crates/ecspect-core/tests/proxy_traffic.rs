//! Proxy traffic: exact values and distinct owners, without inferred physical peers.
#![forbid(unsafe_code)]
#[path = "proxy_traffic/matrix.rs"]
mod matrix;
#[path = "proxy_traffic/primitive.rs"]
mod primitive;
#[path = "proxy_traffic/reuse.rs"]
mod reuse;
