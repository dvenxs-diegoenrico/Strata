//! Deterministic simulation primitives ported from the TypeScript reference engine.

// Loops over town and person ids index several parallel arrays at once (names, markets, treasuries,
// unrest...) and must run in ascending id order (CLAUDE.md rule 8). `for town in 0..TOWN_COUNT`
// says both; iterator chains over one of the arrays would hide them.
#![allow(clippy::needless_range_loop)]

pub mod audit;
pub mod calendar;
pub mod chains;
pub mod demo_world;
pub use demo_world::campaign;
pub mod hash;
pub mod lab;
pub mod lives;
pub mod market;
pub mod minds;
pub mod replay;
pub mod reports;
pub mod rng;
pub mod routine;
pub mod rule_files;
pub mod stories;
pub mod terrain;
pub mod wealth;
