//! What a capture waits for on the island (`--hasta incendio`, `volcan`, `guerra`,
//! `alzamiento` or `mudanza`): the days go by until the simulation itself brings it, and the view turns to
//! where it happens. Nothing is staged.
use bevy::prelude::*;
use strata_sim::campaign::Difficulty;

use crate::blows::{self, Kind};
use crate::crisis::{self, Crises};
use crate::havoc;
use crate::journeys;
use crate::march::Theatre;
use crate::scenery::{self, Aged};
use crate::sim::Sim;
use crate::Shown;

/// The longest wait: a game's whole length.
const YEARS: u32 = 100;
/// How many islands are tried.
const ISLANDS: u32 = 5;
/// The places a disaster destroys to be worth a picture.
const GREAT: u32 = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Until {
    Fire,
    Eruption,
    War,
    Rising,
    /// A family half way to another town.
    Moving,
}

impl Until {
    pub fn from_key(key: &str) -> Option<Self> {
        Some(match key {
            "incendio" => Self::Fire,
            "volcan" => Self::Eruption,
            "guerra" => Self::War,
            "alzamiento" => Self::Rising,
            "mudanza" => Self::Moving,
            _ => return None,
        })
    }

    /// Where it is happening today, if it is.
    pub fn place(self, sim: &Sim) -> Option<Vec3> {
        let campaign = sim.world().campaign()?;
        let terrain = campaign.terrain();
        let struck = |kind: Kind| {
            blows::struck(campaign, 0)
                .into_iter()
                .find(|s| s.kind == kind && s.homes >= GREAT)
        };
        match self {
            Self::Fire => {
                let town = struck(Kind::Fire)?.town;
                let shown = Shown::of(sim.world());
                let tiles = scenery::building_tiles(terrain, &shown.climate, town);
                scenery::buildings(terrain, &shown.climate, &shown.houses, town, &tiles)
                    .into_iter()
                    .find(|building| matches!(building.aged, Aged::Burning { .. }))
                    .map(|building| Vec3::from(building.at))
            }
            Self::Eruption => {
                let tile = havoc::mouth(terrain, struck(Kind::Eruption)?.town)?;
                Some(Vec3::from(scenery::tile_point(terrain, tile)))
            }
            Self::War => {
                let war = campaign.wars().first()?;
                let theatre = Theatre::between(terrain, war.attacker, war.defender)?;
                let built = havoc::built(terrain, &Shown::of(sim.world()));
                let field = theatre.field(war.momentum as i32, |at| havoc::room(&built, at));
                Some(Vec3::from(theatre.way.at(field).0))
            }
            Self::Moving => journeys::on_the_road(sim.world()).map(Vec3::from),
            Self::Rising => {
                let town = (0..campaign.town_count()).find(|&t| campaign.rebellion(t).is_some())?;
                let shown = Shown::of(sim.world());
                let signs = Crises::of(sim.world()).0[town];
                crisis::barricade(terrain, &shown.climate, &shown.houses, signs, town)
                    .map(Vec3::from)
            }
        }
    }

    /// Lives on until it happens, on the next islands if it never does on this one, and says where.
    pub fn seek(self, sim: &mut Sim) -> Option<Vec3> {
        let (seed, today) = (sim.world().seed(), sim.world().campaign()?.day());
        (0..ISLANDS).find_map(|island| {
            if island > 0 {
                sim.start(seed + island, Difficulty::Gentle);
                sim.skip_days(today);
            }
            self.wait(sim)
        })
    }

    /// Lives on until it happens here, and says where.
    pub fn wait(self, sim: &mut Sim) -> Option<Vec3> {
        for _ in 0..YEARS * 336 {
            if let Some(place) = self.place(sim) {
                return Some(place);
            }
            let before = sim.world().campaign().map(|campaign| campaign.day());
            sim.skip_days(1);
            if sim.world().campaign().map(|campaign| campaign.day()) == before {
                break;
            }
        }
        None
    }
}
