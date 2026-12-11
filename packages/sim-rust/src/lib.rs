//! Deterministic simulation primitives ported from the TypeScript reference engine.

pub mod calendar;
pub mod demo_world;
pub use demo_world::campaign;
pub mod audit;
pub mod hash;
pub mod lab;
pub mod market;
pub mod replay;
pub mod reports;
pub mod rng;
pub mod stories;
pub mod terrain;
pub mod wealth;
