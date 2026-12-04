# Strata simulation in Rust

This crate ports the deterministic hash, named random streams, fixed
calendar and sticky grain quote from Strata. It runs the monthly native
demo world, including town markets and a command-log replay format. It
builds independently with Cargo and has no external dependencies.

```sh
cargo test --manifest-path packages/sim-rust/Cargo.toml
rustup target add wasm32-unknown-unknown
cargo check --manifest-path packages/sim-rust/Cargo.toml --target wasm32-unknown-unknown
```

Tests pin TypeScript reference outputs from `27271b3`, verify market
conservation and compare uninterrupted native runs with save-and-resume
runs. The native replay uses its own ruleset and cannot read original
TypeScript snapshots. See `docs/RUST_MIGRATION.md` for branch sources
and remaining differences.
