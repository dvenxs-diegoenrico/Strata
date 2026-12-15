//! Deterministic simulation primitives ported from the TypeScript reference engine.

pub mod audit;
pub mod calendar;
pub mod chains;
pub mod demo_world;
pub use demo_world::campaign;
pub mod hash;
pub mod lab;
pub mod market;
#[cfg(test)]
mod reference_saves;
pub mod replay;
pub mod reports;
pub mod rng;
pub mod rulebook;
pub mod stories;
pub mod terrain;
pub mod wealth;
