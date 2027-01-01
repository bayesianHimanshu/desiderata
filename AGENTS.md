# Agent instructions

This repository is a learning project. The owner is practising Rust while
relearning probability from first principles. Clear code beats clever code.
Build the foundation and explain it. Do not finish the library in one pass.

## Ground rules

1. Functions marked as exercises belong to the owner. Leave their bodies as
   `todo!()`. Do not implement them, and do not reveal the formula or solution
   in code, comments, docs, tests, or summaries.
2. Never implement code marked as an exercise unless the owner explicitly asks
   in that session.
3. Build only what the current module describes. Do not add distributions,
   samplers, random numbers, or other future features unless asked.
4. Use one branch per module. Commit and push that branch. Do not raise pull
   requests, merge, publish, or change git settings. The owner opens the pull
   request to `main`.
5. Leave `README.md` unchanged unless the owner asks to edit it.
6. If a tool is missing or an instruction does not work, say so and propose a
   fix. Do not silently work around it.
7. Ask before installing anything system-wide.
8. Do not use em-dashes in any file.

## Crate layout

- `crates/desiderata` is the pure Rust core. Maths and types live here. It has
  no Python dependency.
- `crates/desiderata-py` is a thin PyO3 wrapper. It translates between Python
  and the core crate. It does not contain maths.
- `python/desiderata` is the public Python package. It re-exports the compiled
  `_core` module.

Keep that separation. Do not move probability logic into the bindings.

## Verification

Run all of these and fix any failures:

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
uv run ruff check .
uv run ruff format --check .
uv run pytest
```

The Module 0 inference tests live in `crates/desiderata/tests/exercises.rs`
and run with the rest of `cargo test --workspace`.
