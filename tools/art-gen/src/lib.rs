//! Procedural art for STRATA. Everything is drawn with palette *names*, so output is palette-locked by construction.
//!
//! This crate is a pixel-exact port of the original Python generator (revision 0.7.1): the same seeded random
//! streams (`rng`), the same canvas operations (`canvas`) and the same recipes (`data/art/recipes`). Parity tests compare
//! the output against the PNGs committed in `assets/raw_generated`.

pub mod animations;
pub mod assemble;
pub mod buildings;
pub mod canvas;
pub mod character;
pub mod chargen;
pub mod draw;
pub mod effects;
pub mod era;
pub mod foliage;
pub mod generate;
pub mod icons;
pub mod island;
pub mod kitgen;
pub mod layout;
pub mod lut;
pub mod normal;
pub mod pack;
pub mod palette;
pub mod palette_gen;
pub mod portrait;
pub mod props;
pub mod pyjson;
pub mod recipes;
pub mod rng;
pub mod scenes;
pub mod shading;
pub mod specs;
pub mod sprite;
pub mod surface;
pub mod tall;
pub mod tilegen;
pub mod tiles;
pub mod ui;
pub mod worldkit;
