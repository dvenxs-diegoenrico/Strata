//! Who each picture of the menu is about. Every time a picture comes round it shows another scene:
//! another life, another corner of the family, another town.
use std::collections::BTreeMap;

use bevy::platform::time::Instant;
use std::time::Duration;
use strata_panels::pictures::Picture;
use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;

use crate::seats::life::{self, Scene, Seen};
use crate::seats::line::{self, Kin};
use crate::seats::rule::{self, Reign};
use crate::seats::{Act, Seat};

/// The island of the menu: a few hundred people, long enough for families to have grown.
const SEED: u32 = 42;
const FOUNDERS: u32 = 300;
const GROWN: u32 = 40 * strata_sim::lab::DAYS_PER_YEAR;
/// How much of a frame it takes to grow.
const SLICE: Duration = Duration::from_millis(6);
/// Days that go by there between one life and the next: another season.
const SEASON: u32 = 90;
/// People looked at to find the scenes of an island.
const LOOKED: usize = 260;

pub struct Tale {
    world: World,
    grown: bool,
}

impl Default for Tale {
    fn default() -> Self {
        Self {
            world: World::new_seeded_campaign(
                SEED,
                FOUNDERS,
                Difficulty::Gentle,
                CampaignOptions::GAME,
            ),
            grown: false,
        }
    }
}

impl Tale {
    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn is_grown(&self) -> bool {
        self.grown
    }

    fn day(&self) -> u32 {
        self.world.campaign().map_or(GROWN, |c| c.day())
    }

    /// Grows for a slice of a frame. True once it is ready.
    pub fn grow(&mut self) -> bool {
        let start = Instant::now();
        while !self.grown && start.elapsed() < SLICE {
            self.world.advance_day();
            self.grown = self.day() >= GROWN;
        }
        self.grown
    }

    pub fn turn_the_year(&mut self) {
        for _ in 0..SEASON {
            self.world.advance_day();
        }
    }
}

/// Who `picture` is about the `turn`th time it is shown, and the scene.
pub fn pick(world: &World, picture: Picture, turn: usize) -> Option<(Seat, Act)> {
    match picture {
        Picture::Life => a_life(world, turn),
        Picture::Line => a_family(world, turn),
        Picture::Rule => a_town(world, turn),
        Picture::Island | Picture::Lab => None,
    }
}

/// The scenes of a life that the menu shows, in their order. Graves and sickbeds are for whoever
/// plays that life.
const WELCOME: [Scene; 19] = [
    Scene::Field,
    Scene::School,
    Scene::Workshop,
    Scene::Wedding,
    Scene::Market,
    Scene::Play,
    Scene::Service,
    Scene::Birth,
    Scene::Stall,
    Scene::Home,
    Scene::Study,
    Scene::Visit,
    Scene::Ward,
    Scene::Prayer,
    Scene::Stroll,
    Scene::Help,
    Scene::Chores,
    Scene::Quarrel,
    Scene::Rest,
];

/// The followed life, whatever it is at; or, with nobody followed, one of the island for each
/// scene there is, with the most company.
fn a_life(world: &World, turn: usize) -> Option<(Seat, Act)> {
    let welcome = |scene: &Scene| WELCOME.contains(scene);
    let followed = world.campaign()?.followed();
    if let Some(seen) = followed.and_then(|id| Seen::of(world, id)) {
        let mut reel = life::reel(&seen);
        reel.retain(welcome);
        if !reel.is_empty() {
            let scene = reel[turn % reel.len()];
            return Some((Seat::Life(seen.id), Act::Life(scene)));
        }
    }
    let mut found: BTreeMap<Scene, (usize, usize)> = BTreeMap::new();
    let step = (world.population() / LOOKED).max(1);
    let living = (0..world.people().len()).filter(|&id| world.person(id).died.is_none());
    for id in living.step_by(step) {
        let Some(seen) = Seen::of(world, id).filter(|seen| seen.age(id) >= 4) else {
            continue;
        };
        let Some(scene) = life::reel(&seen).into_iter().next().filter(welcome) else {
            continue;
        };
        let company = life::set(&seen, scene).actors.len();
        let best = found.entry(scene).or_insert((company, id));
        if company > best.0 {
            *best = (company, id);
        }
    }
    let scenes: Vec<Scene> = WELCOME
        .into_iter()
        .filter(|scene| found.contains_key(scene))
        .collect();
    let scene = *scenes.get(turn % scenes.len().max(1))?;
    Some((Seat::Life(found[&scene].1), Act::Life(scene)))
}

/// The family of the followed life once it is one, or the biggest of the island.
fn a_family(world: &World, turn: usize) -> Option<(Seat, Act)> {
    /// Generations and people that make a hill worth looking at.
    const ROWS: usize = 2;
    const KIN: usize = 4;
    let followed = world.campaign()?.followed();
    let own = followed.and_then(|id| Kin::of(world, id));
    let kin = own
        .filter(|kin| kin.rows.len() >= ROWS && kin.living.len() >= KIN)
        .or_else(|| {
            let root = strata_panels::lineage::root(world, None, false)?;
            Kin::of(world, root)
        })
        .filter(|kin| kin.rows.len() >= ROWS && !kin.living.is_empty())?;
    let mut reel = line::reel(&kin);
    reel.retain(|scene| {
        use line::Scene::{Homes, Portrait, Slope, Trades};
        matches!(scene, Slope | Portrait | Homes | Trades)
    });
    Some((Seat::Line(kin.root), Act::Line(reel[turn % reel.len()])))
}

/// A town with someone to rule it: first its hall, then whatever it is going through.
fn a_town(world: &World, turn: usize) -> Option<(Seat, Act)> {
    /// People that make a town worth a hall.
    const FOLK: usize = 12;
    let count = world.campaign()?.town_count();
    let reigns: Vec<Reign> = (0..count)
        .filter_map(|town| Reign::of(world, town))
        .filter(|reign| reign.ruler.is_some() && reign.living.len() >= FOLK)
        .collect();
    let reign = reigns.get(turn % reigns.len().max(1))?;
    let mut reel = rule::reel(reign);
    if let Some(hall) = reel.iter().position(|&scene| scene == rule::Scene::Hall) {
        reel.rotate_left(hall);
    }
    Some((Seat::Town(reign.town), Act::Rule(reel[turn % reel.len()])))
}
