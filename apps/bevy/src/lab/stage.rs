//! What the table keeps from one frame to the next: where each island lies, what stands and moves
//! on it, and the models it is drawn with.
use std::collections::BTreeMap;

use bevy::prelude::*;
use strata_panels::lab::news::Sign;

use super::folk::Person;
use super::pieces::Piece;
use super::plots::Plots;
use super::table;
use crate::kit::{self, motion};
use crate::library::Cast;
use crate::life;
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;

/// The most islands whose towns get a word each.
const MOST_TOLD: usize = 4;

/// One model on the table: which island, and where its middle is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub island: usize,
    pub middle: Vec3,
}

/// How the table is laid now.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub frame: table::Frame,
    pub grid: (usize, usize),
    pub stands: Vec<Stand>,
    pub close: bool,
}

/// What one island shows between two looks.
#[derive(Default)]
pub(super) struct Scene {
    pub pieces: Vec<Piece>,
    pub smoke: Vec<Vec3>,
    pub people: Vec<Person>,
    /// The worst thing each town is going through.
    pub troubles: BTreeMap<usize, Sign>,
}

/// Everything the table keeps from one frame to the next.
#[derive(Resource, Default)]
pub struct Table {
    pub layout: Option<Layout>,
    pub(super) plots: Vec<Plots>,
    pub(super) scenes: BTreeMap<usize, Scene>,
    /// When each trouble was last told, by island, town and what it is.
    pub(super) told: BTreeMap<(usize, usize, Sign), f64>,
    pub(super) looked: f32,
    pub(super) paint: Option<Handle<ToonMaterial>>,
    pub(super) grounds: BTreeMap<String, Handle<Mesh>>,
    /// The ground each model shows.
    pub(super) shown: Vec<(Entity, String)>,
    pub(super) standing: Cast,
    pub(super) moving: Cast,
    /// The bench around the islands (`workshop`).
    pub(super) workshop: Cast,
}

impl Table {
    /// Towns that can be looked at up close.
    pub fn count(&self) -> usize {
        self.plots
            .iter()
            .map(|plots| plots.towns.len())
            .min()
            .unwrap_or(0)
    }

    /// A word for each town in trouble and where to hang it, while whole islands are looked at
    /// and are few enough to read.
    pub fn troubles(&self) -> Vec<(Vec3, Sign)> {
        let Some(layout) = self.layout.as_ref().filter(|layout| !layout.close) else {
            return Vec::new();
        };
        if layout.stands.len() > MOST_TOLD {
            return Vec::new();
        }
        let mut out = Vec::new();
        for stand in &layout.stands {
            let Some(scene) = self.scenes.get(&stand.island) else {
                continue;
            };
            for (&town, &sign) in &scene.troubles {
                if let Some(plot) = self.plots[stand.island].towns.get(town) {
                    out.push((layout.frame.on_table(stand.middle, plot.site), sign));
                }
            }
        }
        out
    }

    pub(super) fn clear(&mut self, commands: &mut Commands) {
        for (model, _) in self.shown.drain(..) {
            commands.entity(model).despawn();
        }
        self.standing.clear(commands);
        self.moving.clear(commands);
        self.grounds.clear();
        self.scenes.clear();
        self.told.clear();
        self.plots.clear();
        self.layout = None;
    }
}

/// The smoke of a hearth, which is no model of the kit.
pub(super) const WISP: &str = "wisp";

/// A model of the kit at one drawing of its loop, or at rest.
pub(super) fn made(model: &'static str, step: Option<u32>, palette: &Palette) -> ReliefMesh {
    if model == WISP {
        return life::wisp(palette, step.unwrap_or(0));
    }
    match (kit::find(model), step) {
        (Some(model), Some(step)) => motion::build_at(model, palette, step),
        (Some(model), None) => kit::build(model, palette).0,
        (None, _) => ReliefMesh::default(),
    }
}
