//! Tests for total probability and posterior updating.

use desiderata::{Prob, ProbError, posterior, total_probability};
use proptest::prelude::*;

const TOLERANCE: f64 = 1e-12;

fn prob(value: f64) -> Prob {
    Prob::new(value).expect("test inputs are valid probabilities")
}

fn assert_close(actual: f64, expected: f64) {
    let delta = (actual - expected).abs();
    assert!(
        delta <= TOLERANCE,
        "expected {expected}, got {actual}, difference {delta} exceeds {TOLERANCE}"
    );
}

#[test]
fn table_total_probability_and_posterior() {
    let cases = [
        (0.5, 0.8, 0.2, 0.5, Ok(0.8)),
        (0.2, 0.9, 0.3, 0.42, Ok(3.0 / 7.0)),
        (0.0, 0.9, 0.3, 0.3, Ok(0.0)),
        (1.0, 0.9, 0.3, 0.9, Ok(1.0)),
        (0.5, 0.0, 0.0, 0.0, Err(ProbError::ZeroEvidence)),
    ];

    for (prior, if_true, if_false, expected_total, expected_posterior) in cases {
        let prior = prob(prior);
        let likelihood_if_true = prob(if_true);
        let likelihood_if_false = prob(if_false);

        let total = total_probability(prior, likelihood_if_true, likelihood_if_false);
        assert_close(total.value(), expected_total);

        let result = posterior(prior, likelihood_if_true, likelihood_if_false);
        match (result, expected_posterior) {
            (Ok(actual), Ok(expected)) => assert_close(actual.value(), expected),
            (Err(actual), Err(expected)) => assert_eq!(actual, expected),
            (actual, expected) => {
                panic!("posterior mismatch: got {actual:?}, expected {expected:?}")
            }
        }
    }
}

fn arb_prob() -> impl Strategy<Value = Prob> {
    (0.0f64..=1.0).prop_map(|value| Prob::new(value).unwrap())
}

proptest! {
    #[test]
    fn total_probability_lies_between_the_likelihoods(
        prior in arb_prob(),
        likelihood_if_true in arb_prob(),
        likelihood_if_false in arb_prob(),
    ) {
        let total = total_probability(prior, likelihood_if_true, likelihood_if_false);
        let low = likelihood_if_true.value().min(likelihood_if_false.value());
        let high = likelihood_if_true.value().max(likelihood_if_false.value());
        prop_assert!(total.value() + TOLERANCE >= low);
        prop_assert!(total.value() - TOLERANCE <= high);
    }

    #[test]
    fn posterior_is_not_lower_than_prior_when_evidence_favours_hypothesis(
        prior in arb_prob(),
        likelihood_if_true in arb_prob(),
        likelihood_if_false in arb_prob(),
    ) {
        if likelihood_if_true.value() > likelihood_if_false.value() {
            match posterior(prior, likelihood_if_true, likelihood_if_false) {
                Ok(updated) => {
                    prop_assert!(updated.value() + TOLERANCE >= prior.value());
                }
                Err(ProbError::ZeroEvidence) => {}
                Err(other) => {
                    panic!("unexpected posterior error: {other:?}");
                }
            }
        }
    }
}
