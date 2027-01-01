//! Errors that can arise when working with probabilities.

use std::fmt;

/// Something went wrong while constructing or using a [`crate::Prob`].
///
/// This enum is marked `#[non_exhaustive]` so that later modules can add
/// variants without breaking existing `match` expressions. Callers outside
/// this crate must include a wildcard arm.
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProbError {
    /// The value is not in `[0, 1]`, or is NaN.
    ///
    /// Infinities are also rejected, because they are outside that range.
    OutOfRange(f64),
    /// The observed evidence has probability zero, so there is nothing valid
    /// to condition on.
    ZeroEvidence,
}

impl fmt::Display for ProbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange(value) => {
                write!(f, "probability {value} is not in the closed range [0, 1]")
            }
            Self::ZeroEvidence => write!(
                f,
                "the observed evidence has probability zero, so there is nothing valid to condition on"
            ),
        }
    }
}

impl std::error::Error for ProbError {}
