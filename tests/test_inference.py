"""Python tests for total probability and posterior updating."""

import pytest
from desiderata import Prob, posterior, total_probability

TOLERANCE = 1e-12


@pytest.mark.parametrize(
    ("prior", "if_true", "if_false", "expected_total", "expected_posterior"),
    [
        (0.5, 0.8, 0.2, 0.5, 0.8),
        (0.2, 0.9, 0.3, 0.42, 3.0 / 7.0),
        (0.0, 0.9, 0.3, 0.3, 0.0),
        (1.0, 0.9, 0.3, 0.9, 1.0),
    ],
)
def test_table_cases(
    prior: float,
    if_true: float,
    if_false: float,
    expected_total: float,
    expected_posterior: float,
) -> None:
    prior_prob = Prob(prior)
    likelihood_if_true = Prob(if_true)
    likelihood_if_false = Prob(if_false)

    total = total_probability(prior_prob, likelihood_if_true, likelihood_if_false)
    updated = posterior(prior_prob, likelihood_if_true, likelihood_if_false)

    assert total.value == pytest.approx(expected_total, abs=TOLERANCE)
    assert updated.value == pytest.approx(expected_posterior, abs=TOLERANCE)


def test_zero_evidence_raises_value_error() -> None:
    with pytest.raises(ValueError, match="probability zero"):
        posterior(Prob(0.5), Prob(0.0), Prob(0.0))
