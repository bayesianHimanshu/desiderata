//! Probability and Bayesian statistics from first principles.
//!
//! This crate is the pure Rust core. It has no Python dependency. Python
//! bindings live in the separate `desiderata-py` crate.

mod error;
mod inference;
mod prob;

pub use error::ProbError;
pub use inference::{posterior, total_probability};
pub use prob::Prob;
