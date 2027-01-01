# desiderata

**Probability and Bayesian statistics from first principles. Written in Rust, usable from Python.**

> **Status: early and learning-first.** This library is being built one idea at a time, as a way to study probability and Rust together. The API will change, and it is not ready for real analysis.

## Why "desiderata"?

*Desiderata* is the plural of the Latin *desideratum*: "a thing that is wanted". It comes from *desiderare*, "to long for", the same root that gives English the word *desire*.

The name is borrowed from the opening of E. T. Jaynes's *Probability Theory: The Logic of Science*. Jaynes imagines designing a robot that has to reason sensibly when it cannot be certain. He does not begin with axioms about sets or long-run frequencies. He begins by asking what we would *want* from such a robot, and calls those wants the desiderata. In short:

1. **Plausibility is a number.** Degrees of belief are represented by real numbers.
2. **Reasoning agrees with common sense.** Evidence should move belief in the direction a sensible person would expect.
3. **Reasoning is consistent.** Different valid routes to a conclusion must agree, no relevant evidence may be quietly ignored, and equal states of knowledge must get equal plausibilities.

The remarkable part is what follows. Building on work by R. T. Cox, Jaynes argues that these modest requests leave essentially one choice: the sum and product rules of probability. Bayes' theorem is then a consequence, not an extra assumption. (The exact technical conditions behind Cox's theorem are still debated, which is part of the fun.)

## How the name shapes the library

The project works the same way: say what we want first, then build only what follows from it.

| Desideratum | What it means in this code |
|---|---|
| Plausibility is a number | A probability is its own type, not a loose `f64`, so an invalid one cannot be created |
| Agreement with common sense | Tests check that evidence moves beliefs in the right direction, not only that the decimals match |
| Consistency | Property tests check that different routes to the same answer agree, within floating-point tolerance |

It also sets the standard for everything added later. Each method should be traceable to the assumptions behind it, and those assumptions should be visible to the person using it.

## Inspirations

- E. T. Jaynes, *Probability Theory: The Logic of Science*
- Richard McElreath, *Statistical Rethinking*, and its companion R package `rethinking`
- Alan Garfinkel and Yina Guo, *Understanding Data*
- Andrew Gelman et al., *Bayesian Data Analysis*

This is an independent project. It is not affiliated with these authors or their publishers.

## Roadmap

- [ ] Probability as logic
- [ ] Distributions and random sampling
- [ ] Bootstrap, permutation tests and power by simulation
- [ ] Bayesian inference by grid and conjugacy
- [ ] Priors, entropy and predictive checks
- [ ] Metropolis, Gibbs and convergence diagnostics
- [ ] Regression and quadratic approximation
- [ ] Automatic differentiation
- [ ] Hamiltonian Monte Carlo and NUTS
- [ ] Generalized linear and multilevel models

## Development

You need a recent stable [Rust toolchain](https://rustup.rs) and [uv](https://docs.astral.sh/uv/).

```bash
cargo test --workspace   # Rust tests
uv run pytest            # build the extension and run the Python tests
```

## License

Licensed under either of the Apache License 2.0 or the MIT license, at your option.
