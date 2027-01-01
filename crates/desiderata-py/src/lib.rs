//! Thin Python bindings for the desiderata core crate.
//!
//! This crate exposes types from `desiderata`. It does not contain maths.

use desiderata::Prob as CoreProb;
use desiderata::ProbError;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

/// A probability in the closed interval `[0, 1]`.
#[pyclass(frozen, name = "Prob")]
#[derive(Clone, Copy)]
struct Prob {
    inner: CoreProb,
}

#[pymethods]
impl Prob {
    /// Create a probability from a float.
    ///
    /// Raises `ValueError` if `value` is not in `[0, 1]`.
    #[new]
    fn new(value: f64) -> PyResult<Self> {
        match CoreProb::new(value) {
            Ok(inner) => Ok(Self { inner }),
            Err(error) => Err(PyValueError::new_err(error.to_string())),
        }
    }

    /// The stored probability as a float.
    #[getter]
    fn value(&self) -> f64 {
        self.inner.value()
    }

    /// Return the complementary probability.
    fn complement(&self) -> Self {
        Self {
            inner: self.inner.complement(),
        }
    }

    fn __repr__(&self) -> String {
        format!("Prob({})", self.inner.value())
    }
}

fn value_error(error: ProbError) -> PyErr {
    PyValueError::new_err(error.to_string())
}

/// The probability of evidence, given a hypothesis.
#[pyfunction]
fn total_probability(prior: &Prob, likelihood_if_true: &Prob, likelihood_if_false: &Prob) -> Prob {
    Prob {
        inner: desiderata::total_probability(
            prior.inner,
            likelihood_if_true.inner,
            likelihood_if_false.inner,
        ),
    }
}

/// The probability of a hypothesis after observing evidence.
///
/// Raises `ValueError` if the evidence has probability zero.
#[pyfunction]
fn posterior(
    prior: &Prob,
    likelihood_if_true: &Prob,
    likelihood_if_false: &Prob,
) -> PyResult<Prob> {
    match desiderata::posterior(
        prior.inner,
        likelihood_if_true.inner,
        likelihood_if_false.inner,
    ) {
        Ok(inner) => Ok(Prob { inner }),
        Err(error) => Err(value_error(error)),
    }
}

/// Native module imported as `desiderata._core`.
#[pymodule]
fn _core(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<Prob>()?;
    m.add_function(wrap_pyfunction!(total_probability, m)?)?;
    m.add_function(wrap_pyfunction!(posterior, m)?)?;
    Ok(())
}
