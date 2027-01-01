//! Tests for [`desiderata::Prob`] that must pass in Module 0.

use desiderata::{Prob, ProbError};
use proptest::prelude::*;

#[test]
fn accepts_zero_one_and_half() {
    for value in [0.0, 1.0, 0.5] {
        let prob = Prob::new(value).expect("value in [0, 1] should be accepted");
        assert_eq!(prob.value(), value);
    }
}

#[test]
fn rejects_out_of_range_nan_and_infinities() {
    for value in [-0.1, 1.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        match Prob::new(value) {
            Err(ProbError::OutOfRange(rejected)) => {
                if value.is_nan() {
                    assert!(rejected.is_nan());
                } else {
                    assert_eq!(rejected, value);
                }
            }
            other => panic!("expected OutOfRange for {value:?}, got {other:?}"),
        }
    }
}

#[test]
fn out_of_range_message_names_probability_and_value() {
    let error = Prob::new(1.5).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("probability"));
    assert!(message.contains("1.5"));
}

#[test]
fn try_from_matches_new() {
    assert_eq!(Prob::try_from(0.5).unwrap().value(), 0.5);
    assert!(Prob::try_from(-0.1).is_err());
}

#[test]
fn from_prob_returns_inner_value() {
    let prob = Prob::new(0.5).unwrap();
    let value: f64 = prob.into();
    assert_eq!(value, 0.5);
}

proptest! {
    #[test]
    fn values_in_unit_interval_are_accepted_unchanged(value in 0.0f64..=1.0) {
        let prob = Prob::new(value).expect("value in [0, 1] should be accepted");
        prop_assert_eq!(prob.value(), value);
    }

    #[test]
    fn complement_is_always_valid(value in 0.0f64..=1.0) {
        let complement = Prob::new(value).unwrap().complement();
        prop_assert!((0.0..=1.0).contains(&complement.value()));
        prop_assert!(Prob::new(complement.value()).is_ok());
    }

    #[test]
    fn complement_twice_returns_original(value in 0.0f64..=1.0) {
        let original = Prob::new(value).unwrap();
        let round_trip = original.complement().complement();
        prop_assert!((round_trip.value() - original.value()).abs() <= 1e-15);
    }
}
