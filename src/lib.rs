//! Amai's pure, in-memory Graph Core library surface.
//!
//! The original MVP baseline remains in `graph_core.rs` for exact-hash review
//! history. The active successor is explicitly selected here.

#[path = "graph_core_mvp_r1.rs"]
pub mod graph_core;

/// Immutable successor candidate under construction; R1 remains the active API
/// until R2 clears independent review and executable qualification.
#[path = "graph_core_mvp_r2.rs"]
pub mod graph_core_mvp_r2_candidate;

/// R3 is an internal correction candidate under review; it is deliberately not
/// exposed as a public module or selected as the active Graph Core API.
#[path = "graph_core_mvp_r3.rs"]
mod graph_core_mvp_r3_candidate;
