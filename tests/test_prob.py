"""Python tests for desiderata.Prob."""

import math

import pytest
from desiderata import Prob


@pytest.mark.parametrize("value", [0.0, 1.0, 0.5])
def test_accepts_valid_values(value: float) -> None:
    prob = Prob(value)
    assert prob.value == value


@pytest.mark.parametrize(
    "value",
    [-0.1, 1.1, math.nan, math.inf, -math.inf],
)
def test_rejects_invalid_values(value: float) -> None:
    with pytest.raises(ValueError):
        Prob(value)


def test_complement() -> None:
    assert Prob(0.25).complement().value == 0.75


def test_repr_includes_value() -> None:
    assert "0.25" in repr(Prob(0.25))


def test_value_is_read_only() -> None:
    prob = Prob(0.5)
    with pytest.raises(AttributeError):
        prob.value = 0.1  # type: ignore[misc]
