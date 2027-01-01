//! Inference with the sum and product rules.

use crate::error::ProbError;
use crate::prob::Prob;

/// The probability of evidence `E`, given a hypothesis `H`.
///
/// `prior` is the probability of `H` before seeing `E`.
/// `likelihood_if_true` is the probability of `E` when `H` is true.
/// `likelihood_if_false` is the probability of `E` when `H` is false.
///
/// The result is the probability of `E` after taking both possibilities for
/// `H` into account:
///
/// `P(E) = P(H) P(E|H) + P(not H) P(E|not H)`.
///
/// # Examples
///
/// ```
/// use desiderata::{total_probability, Prob};
///
/// let prior = Prob::new(0.5).unwrap();
/// let if_true = Prob::new(0.8).unwrap();
/// let if_false = Prob::new(0.2).unwrap();
/// let evidence = total_probability(prior, if_true, if_false);
/// assert_eq!(evidence.value(), 0.5);
/// ```
pub fn total_probability(prior: Prob, likelihood_if_true: Prob, likelihood_if_false: Prob) -> Prob {
    // H and not H are mutually exclusive and exhaustive, so the two paths
    // that produce E can be added.
    let evidence = prior.value() * likelihood_if_true.value()
        + prior.complement().value() * likelihood_if_false.value();
    Prob::new(evidence).expect("a mixture of two probabilities is a probability")
}

/// The probability of hypothesis `H` after observing evidence `E`.
///
/// The inputs have the same meaning as in [`total_probability`]: `prior` is
/// the probability of `H` before seeing `E`, `likelihood_if_true` is the
/// probability of `E` when `H` is true, and `likelihood_if_false` is the
/// probability of `E` when `H` is false.
///
/// The result is the updated probability of `H` in light of `E`:
///
/// `P(H|E) = P(E|H) P(H) / P(E)`.
///
/// Returns [`ProbError::ZeroEvidence`] when the observed evidence has
/// probability zero, because there is then nothing valid to condition on.
///
/// # Examples
///
/// ```
/// use desiderata::{posterior, Prob};
///
/// let prior = Prob::new(0.5).unwrap();
/// let if_true = Prob::new(0.8).unwrap();
/// let if_false = Prob::new(0.2).unwrap();
/// let updated = posterior(prior, if_true, if_false).unwrap();
/// assert_eq!(updated.value(), 0.8);
/// ```
pub fn posterior(
    prior: Prob,
    likelihood_if_true: Prob,
    likelihood_if_false: Prob,
) -> Result<Prob, ProbError> {
    let evidence = total_probability(prior, likelihood_if_true, likelihood_if_false);
    if evidence.value() == 0.0 {
        return Err(ProbError::ZeroEvidence);
    }

    let updated = likelihood_if_true.value() * prior.value() / evidence.value();
    Ok(Prob::new(updated).expect("a posterior computed from probabilities is a probability"))
}
