# Strata simulation in Rust

The daily campaign runs in this library without windowing or filesystem
access. It reads the original terrain, life-stage, mind, and medicine
tables. The monthly engine remains available to replay earlier Rust saves.

```sh
cargo test --manifest-path packages/sim-rust/Cargo.toml
rustup target add wasm32-unknown-unknown
cargo check --manifest-path packages/sim-rust/Cargo.toml --target wasm32-unknown-unknown
cargo run --release -p strata-sim --bin strata-report -- --years 100 --houses
```

Tests pin the terrain, hash, calendar and random streams from `27271b3`,
verify market conservation and compare uninterrupted runs with
save-and-resume runs. See the [migration guide](../../docs/RUST_MIGRATION.md)
for the ruleset and expansion points.
