//! A probability: a real number in the closed interval `[0, 1]`.

use crate::error::ProbError;

/// A probability, stored as a finite number in `[0, 1]`.
///
/// Construction goes through [`Prob::new`] or [`TryFrom`]. Once a [`Prob`]
/// exists, its value is known to be valid. Methods such as [`Prob::complement`]
/// can therefore return a [`Prob`] without checking again.
///
/// This type does not implement [`std::ops::Add`], [`std::ops::Mul`], or
/// [`std::ops::Deref`]. Adding two probabilities is valid only when the events
/// are mutually exclusive. Multiplying them is valid only when the events are
/// independent, or when one factor is a conditional probability. [`Deref`]
/// would let a [`Prob`] silently act as an `f64` and skip those checks. The
/// type cannot see whether the conditions hold, so it does not offer the
/// operations.
///
/// [`Deref`]: std::ops::Deref
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Prob(f64);

impl Prob {
    /// Create a probability from `value`.
    ///
    /// Accepts `0` and `1`. Rejects NaN, infinities, and anything outside
    /// `[0, 1]`. The value is stored unchanged: this constructor never clamps
    /// or rounds.
    ///
    /// # Examples
    ///
    /// ```
    /// use desiderata::Prob;
    ///
    /// let p = Prob::new(0.25).unwrap();
    /// assert_eq!(p.value(), 0.25);
    /// assert!(Prob::new(1.5).is_err());
    /// ```
    pub fn new(value: f64) -> Result<Prob, ProbError> {
        if (0.0..=1.0).contains(&value) {
            Ok(Self(value))
        } else {
            Err(ProbError::OutOfRange(value))
        }
    }

    /// Return the stored number.
    ///
    /// # Examples
    ///
    /// ```
    /// use desiderata::Prob;
    ///
    /// let p = Prob::new(1.0).unwrap();
    /// assert_eq!(p.value(), 1.0);
    /// ```
    pub fn value(self) -> f64 {
        self.0
    }

    /// Return the probability that the complementary event occurs.
    ///
    /// If this value is the probability of an event, the complement is the
    /// probability that the event does not occur.
    ///
    /// # Examples
    ///
    /// ```
    /// use desiderata::Prob;
    ///
    /// let p = Prob::new(0.25).unwrap();
    /// assert_eq!(p.complement().value(), 0.75);
    /// ```
    pub fn complement(self) -> Prob {
        // `self.0` is already in `[0, 1]`, so `1.0 - self.0` is too.
        Self(1.0 - self.0)
    }
}

impl TryFrom<f64> for Prob {
    type Error = ProbError;

    /// Convert an `f64` into a [`Prob`], using the same checks as [`Prob::new`].
    ///
    /// # Examples
    ///
    /// ```
    /// use desiderata::Prob;
    ///
    /// let p = Prob::try_from(0.0).unwrap();
    /// assert_eq!(p.value(), 0.0);
    /// assert!(Prob::try_from(f64::NAN).is_err());
    /// ```
    fn try_from(value: f64) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<Prob> for f64 {
    /// Convert a [`Prob`] back into the `f64` it stores.
    ///
    /// # Examples
    ///
    /// ```
    /// use desiderata::Prob;
    ///
    /// let p = Prob::new(0.5).unwrap();
    /// let value: f64 = p.into();
    /// assert_eq!(value, 0.5);
    /// ```
    fn from(prob: Prob) -> Self {
        prob.value()
    }
}
