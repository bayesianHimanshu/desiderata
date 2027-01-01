# Design decisions

## Separate core and bindings crates

**Decision.** Probability types and maths live in `crates/desiderata`. Python
bindings live in `crates/desiderata-py`.

**Reason.** The core can be tested, documented, and used without Python. The
bindings stay a thin translation layer.

**Trade-off.** There are two crates, two `Cargo.toml` files, and a workspace
to keep in sync.

The Python package re-exports `Prob`, `total_probability`, and `posterior`
from the compiled `_core` module. The bindings convert types and errors. They
do not reimplement the maths.

## Private field in `Prob`

**Decision.** `Prob` wraps a private `f64`. Callers construct it through
`Prob::new` or `TryFrom<f64>`.

**Reason.** After construction, every `Prob` is known to be in `[0, 1]`. Other
code can rely on that without checking again.

**Trade-off.** Callers cannot read or write the inner float except through
`value()` and the `From<Prob> for f64` conversion.

## No arithmetic operators on `Prob`

**Decision.** `Prob` does not implement `Add`, `Mul`, or `Deref`.

**Reason.** Adding probabilities is valid only for mutually exclusive events.
Multiplying them is valid only under independence or when one factor is a
conditional probability. `Deref` would let a `Prob` act as an `f64` and skip
those conditions. The type cannot check them.

**Trade-off.** Callers write named methods instead of `+` and `*`, even in
cases where the operations would have been valid.

## Hand-written error type

**Decision.** `ProbError` implements `Display` and `std::error::Error` by hand,
without a helper crate.

**Reason.** The owner can see how those traits work. The error messages stay
under the crate's control.

**Trade-off.** Adding a variant means updating the `Display` match by hand.
A helper crate would generate that code.
