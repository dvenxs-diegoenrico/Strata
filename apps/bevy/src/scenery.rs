//! What stands on the island: the towns' houses and civic hall, and the trees.
//!
//! Houses are counted from each town's population and the homes the simulation says are still in
//! ruins, so a town visibly grows, burns and rebuilds. They are small 3D models (walls, gable roof,
//! door) painted from the palette; the toon material draws their ink and light like the ground.
//! Trees grow where the biome is wooded and turn with the season. Everything is a pure function of
//! the terrain and the world, tested without a window (Biblia de arte v2: 3D is the only view).
use crate::seasons::MAX_HAMLETS;
use strata_sim::campaign::{Campaign, DwellingState, Fall};
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::{hex_distance, Freshwater, Terrain};

use crate::blows::{self, Blow};
use crate::kit;
use crate::kit::forms::{AGRARIAN, LOOKS};
use crate::palette::Palette;
use crate::relief::{self, is_field, scatter, ReliefMesh};
use crate::renewal::{self, Eras, Turn};
use crate::seasons::{Climate, Season};

/// People one house stands for. The founders' towns start with a few dozen houses each.
pub const PEOPLE_PER_HOUSE: u32 = 10;
/// Houses one tile can hold, around its centre.
pub const HOUSES_PER_TILE: usize = 3;
/// A town never draws more houses than this (the rest of its people live in the same blocks).
pub const MAX_HOUSES: usize = 48;

pub(crate) type Point = [f32; 3];

/// How many houses each town shows: standing and in ruins.
/// What stands on one house lot of a town, as the simulation's record of its houses says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Lot {
    #[default]
    Standing,
    /// Being built or rebuilt: the stage, from 1.
    Works(u8),
    /// Brought down by a disaster and not yet rebuilt.
    Ruin,
    /// Left empty when the town shrank.
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Houses {
    /// House lots in use in each town, whatever stands on them (see `lots`).
    pub standing: [usize; MAX_TOWNS],
    /// Ruins past the lots in use: only for worlds with no record of their houses.
    pub ruined: [usize; MAX_TOWNS],
    /// Towns that hold the masonry technique: only they can build a second storey.
    pub masonry: [bool; MAX_TOWNS],
    /// What stands on each lot in use, oldest first: the first lots are the old quarter.
    pub lots: [[Lot; MAX_HOUSES]; MAX_TOWNS],
    /// The hamlets the towns have founded, in order of founding.
    pub hamlets: [Option<Aldea>; MAX_HAMLETS],
    /// How weathered the house on each lot is (`stages::wear_of` its years standing), and each
    /// hamlet and each town's hall by the years since it was founded.
    pub wear: [[u8; MAX_HOUSES]; MAX_TOWNS],
    pub hamlet_wear: [u8; MAX_HAMLETS],
    pub hall_wear: [u8; MAX_TOWNS],
    /// How far gone the empty house on each lot is (`forsaken::decay_of` its years empty).
    pub decay: [[u8; MAX_HOUSES]; MAX_TOWNS],
    /// How the island builds in its era (`look_of`), from 0, timber and thatch, to 6. A town
    /// takes years to be rebuilt in it: how each building stands is in the turns below.
    pub look: u8,
    /// How each town's hall stands in the change of eras, and with it its plaza; each house, by
    /// its lot; each hamlet; and the look of what is out in each town's fields.
    pub halls: [Turn; MAX_TOWNS],
    pub turns: [[Turn; MAX_HOUSES]; MAX_TOWNS],
    pub hamlet_turns: [Turn; MAX_HAMLETS],
    pub land: [u8; MAX_TOWNS],
    /// What a fire or an eruption has made of the house on each lot, and how much of each town
    /// lies under ash, in percent (`blows`).
    pub blows: [[Blow; MAX_HOUSES]; MAX_TOWNS],
    pub ash: [u8; MAX_TOWNS],
}

/// A look to show whatever the island's era, for previews of the later eras from the command
/// line (`--era N`); `NO_PREVIEW` when the island's own era decides, as in play. It is set
/// once before the first frame and only ever read after.
static LOOK_PREVIEW: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(NO_PREVIEW);
const NO_PREVIEW: u8 = u8::MAX;

/// Shows every town and villager in this look from now on, whatever the era.
pub fn preview_look(look: u8) {
    LOOK_PREVIEW.store(look.min(LOOKS - 1), std::sync::atomic::Ordering::Relaxed);
}

/// The look asked for from the command line, if one was.
pub fn preview() -> Option<u8> {
    Some(LOOK_PREVIEW.load(std::sync::atomic::Ordering::Relaxed)).filter(|&look| look != NO_PREVIEW)
}

/// The look the island is drawn in: its era's, unless a preview asked for another.
pub fn look_shown(era: usize) -> u8 {
    preview().unwrap_or_else(|| look_of(era))
}

/// The look of an era of the simulation, by its index: each has its own.
pub fn look_of(era: usize) -> u8 {
    era.min(usize::from(LOOKS) - 1) as u8
}

/// A hamlet as the view draws it: a few houses on one tile out in its town's land.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Aldea {
    pub town: usize,
    pub tile: usize,
    /// How many of the tile's house lots are in use, and what stands on each.
    pub shown: usize,
    pub lots: [Lot; HOUSES_PER_TILE],
    /// For an empty house: the look it was left in and how far gone it is (`forsaken::decay_of`).
    pub left: [(u8, u8); HOUSES_PER_TILE],
    pub blows: [Blow; HOUSES_PER_TILE],
}

impl Aldea {
    /// The house a hamlet builds, lived in or not.
    pub fn form(town_lots: usize) -> Home {
        if town_lots <= HAMLET {
            Home::Hut
        } else {
            Home::House
        }
    }

    /// What is drawn on lot `n`: a hamlet builds as its town does, without second storeys.
    pub fn home(&self, n: usize, town_lots: usize) -> Option<Home> {
        (n < self.shown).then(|| match self.lots[n] {
            Lot::Standing => Self::form(town_lots),
            Lot::Works(stage) => Home::Works(stage),
            Lot::Ruin => Home::Ruin,
            Lot::Empty => Home::Empty,
        })
    }

    pub fn lived_in(&self, n: usize) -> bool {
        n < self.shown && self.lots[n] == Lot::Standing
    }
}

impl Default for Houses {
    fn default() -> Self {
        Self {
            standing: [0; MAX_TOWNS],
            ruined: [0; MAX_TOWNS],
            masonry: [false; MAX_TOWNS],
            lots: [[Lot::Standing; MAX_HOUSES]; MAX_TOWNS],
            hamlets: [None; MAX_HAMLETS],
            wear: [[0; MAX_HOUSES]; MAX_TOWNS],
            hamlet_wear: [0; MAX_HAMLETS],
            hall_wear: [0; MAX_TOWNS],
            decay: [[1; MAX_HOUSES]; MAX_TOWNS],
            look: AGRARIAN,
            halls: [Turn::default(); MAX_TOWNS],
            turns: [[Turn::default(); MAX_HOUSES]; MAX_TOWNS],
            hamlet_turns: [Turn::default(); MAX_HAMLETS],
            land: [AGRARIAN; MAX_TOWNS],
            blows: [[Blow::None; MAX_HOUSES]; MAX_TOWNS],
            ash: [0; MAX_TOWNS],
        }
    }
}

/// A town's house lots from the simulation's houses, oldest first. A town is drawn with
/// `wanted` lots (one for about ten people), so when it has more houses than that each lot
/// stands for several neighbours, shared out evenly, and shows the newest of them: the houses going up at the
/// edge of town, and the ones a disaster took last, are the ones seen.
pub fn lots_of(states: &[DwellingState], wanted: usize) -> (usize, [Lot; MAX_HOUSES]) {
    let mut lots = [Lot::Standing; MAX_HOUSES];
    if states.is_empty() {
        return (0, lots);
    }
    // The houses are shared out evenly over the lots, so a town keeps the size it is drawn at.
    let shown = states.len().min(wanted.clamp(1, MAX_HOUSES));
    for (n, lot) in lots.iter_mut().enumerate().take(shown) {
        let newest = ((n + 1) * states.len()).div_ceil(shown) - 1;
        *lot = lot_of(states[newest]);
    }
    (shown, lots)
}

fn lot_of(state: DwellingState) -> Lot {
    match state {
        DwellingState::Standing => Lot::Standing,
        DwellingState::Works { stage, .. } => Lot::Works(stage.min(255) as u8),
        DwellingState::Ruin => Lot::Ruin,
        DwellingState::Empty => Lot::Empty,
    }
}

/// How a house looks after what a fire or an eruption has made of it, over how it stands in the
/// simulation; nothing if it is as any other.
fn blackened(home: Home, blow: Blow, wear: u8) -> Option<Aged> {
    match (blow, home) {
        (Blow::None | Blow::Rising, _) | (_, Home::Empty) => None,
        (Blow::Burning, _) => Some(Aged::Burning { wear }),
        (Blow::Smoking, _) => Some(Aged::Charred { smokes: true }),
        (Blow::Charred, _) => Some(Aged::Charred { smokes: false }),
        (Blow::Sooty, Home::Ruin | Home::Works(_)) => None,
        (Blow::Sooty, _) => Some(Aged::Sooty { wear }),
    }
}

/// Which of the simulation's houses lot `n` of `shown` shows: the newest of those it stands for,
/// unless a fire or an eruption took one of them, which is then the one seen.
fn seen_on(n: usize, shown: usize, houses: usize, burnt: &[Blow]) -> usize {
    let last = |n: usize| (n * houses).div_ceil(shown);
    let newest = last(n + 1) - 1;
    (last(n)..=newest)
        .rev()
        .find(|&house| burnt.get(house).is_some_and(|&blow| blow != Blow::None))
        .unwrap_or(newest)
}

/// How weathered something is on `day` that has stood since `since`.
pub fn years_worn(day: u32, since: u32) -> u8 {
    kit::stages::wear_of(day.saturating_sub(since) / DAYS_PER_YEAR)
}

const DAYS_PER_YEAR: u32 = 336;

impl Houses {
    /// The same towns wholly built in one look, with no work going on.
    pub fn in_look(self, look: u8) -> Self {
        let whole = Turn::whole(look);
        Self {
            look,
            halls: [whole; MAX_TOWNS],
            turns: [[whole; MAX_HOUSES]; MAX_TOWNS],
            hamlet_turns: [whole; MAX_HAMLETS],
            land: [look; MAX_TOWNS],
            ..self
        }
    }

    /// How the house on lot `n` stands in the change of eras.
    pub fn turn(&self, town: usize, n: usize) -> Turn {
        self.turns[town][n.min(MAX_HOUSES - 1)]
    }

    /// Whether the house on lot `n` is lived in and not in scaffolding: then its hearth burns
    /// and its yard is kept.
    pub fn kept(&self, town: usize, n: usize) -> bool {
        self.lived_in(town, n) && self.turn(town, n).stands()
    }

    /// The house of lot `n`, lived in or not: a house left empty is still the house it was.
    pub fn form(&self, town: usize, n: usize) -> Home {
        home(n, self.standing[town], self.masonry[town]).in_look(self.turn(town, n).look)
    }

    /// What is on lot `n` of a town.
    pub fn home(&self, town: usize, n: usize) -> Home {
        let standing = self.standing[town];
        if n >= standing {
            return Home::Ruin;
        }
        match self.lots[town][n.min(MAX_HOUSES - 1)] {
            Lot::Standing => self.form(town, n),
            Lot::Works(stage) => Home::Works(stage),
            Lot::Ruin => Home::Ruin,
            Lot::Empty => Home::Empty,
        }
    }

    /// Whether somebody lives on lot `n`.
    pub fn lived_in(&self, town: usize, n: usize) -> bool {
        n < self.standing[town] && self.lots[town][n.min(MAX_HOUSES - 1)] == Lot::Standing
    }

    pub fn of(world: &World) -> Self {
        let mut houses = Self::default();
        let campaign = world.campaign();
        // A new era builds anew, each house in its turn: nothing is older than its look.
        let eras = campaign.map_or_else(|| Eras::still(AGRARIAN), Eras::of);
        let today = campaign.map_or(0, |game| game.day());
        // What the last disasters did to the houses.
        let blows: [Vec<Blow>; MAX_TOWNS] = campaign.map_or_else(Default::default, |game| {
            let struck = blows::struck(game, DAYS_PER_YEAR);
            std::array::from_fn(|town| {
                if town < game.town_count() {
                    blows::houses(world, game, town, &struck)
                } else {
                    Vec::new()
                }
            })
        });
        // The blow of each house at a place of its town (0 the town, then its hamlets).
        let blown = |game: &Campaign, town: usize, place: u8| -> Vec<Blow> {
            game.dwellings(town)
                .iter()
                .zip(&blows[town])
                .filter(|(house, _)| house.place == place)
                .map(|(_, blow)| *blow)
                .collect()
        };
        for town in 0..MAX_TOWNS {
            houses.halls[town] = eras.turn(today, renewal::hall(town), None);
            houses.land[town] = eras.turn(today, renewal::land(town), None).look;
            for (n, turn) in houses.turns[town].iter_mut().enumerate() {
                *turn = eras.turn(today, renewal::house(town, n), None);
            }
        }
        for (town, state) in world.towns().iter().enumerate() {
            if state.population == 0 {
                continue;
            }
            let total = (state.population.div_ceil(PEOPLE_PER_HOUSE) as usize).clamp(1, MAX_HOUSES);
            let missing = campaign.map_or(0, |game| game.town_damage(town).homes_missing);
            let ruined = (missing.div_ceil(PEOPLE_PER_HOUSE) as usize)
                .min(MAX_HOUSES - total.min(MAX_HOUSES));
            houses.standing[town] = total;
            houses.ruined[town] = ruined;
            // Where the simulation keeps a record of each house, the lots follow it: which
            // are going up, which a disaster brought down, which stand empty.
            if let Some(game) = campaign {
                let day = game.day();
                let states: Vec<DwellingState> = game
                    .dwellings(town)
                    .iter()
                    .filter(|house| house.place == 0)
                    .map(|house| house.state(day))
                    .collect();
                if !states.is_empty() {
                    let (shown, lots) = lots_of(&states, total);
                    houses.standing[town] = shown;
                    houses.ruined[town] = 0;
                    houses.lots[town] = lots;
                    // Each lot shows the years of the house it shows (`lots_of`).
                    let built: Vec<_> = game
                        .dwellings(town)
                        .iter()
                        .filter(|house| house.place == 0)
                        .collect();
                    let burnt = blown(game, town, 0);
                    houses.ash[town] = blows::ash(game, town);
                    for n in 0..shown {
                        let seen = seen_on(n, shown, built.len(), &burnt);
                        houses.lots[town][n] = lot_of(states[seen]);
                        houses.blows[town][n] = burnt.get(seen).copied().unwrap_or_default();
                        let house = built[seen];
                        let (delay, finished) = (renewal::house(town, n), house.finished);
                        let mut turn = eras.turn(day, delay, Some(finished));
                        // Nobody renews an empty house: it keeps the look it was left in, and
                        // comes down little by little.
                        if let Some(Fall::Abandoned(left)) = house.fallen {
                            turn = eras.turn(left, delay, Some(finished));
                            turn.part = kit::stages::PARTS;
                            let years = day.saturating_sub(left) / DAYS_PER_YEAR;
                            houses.decay[town][n] = kit::forsaken::decay_of(years);
                        }
                        houses.turns[town][n] = turn;
                        houses.wear[town][n] = years_worn(day, finished.max(turn.since));
                    }
                }
                // The hall has stood since the town was founded, or since the era rebuilt it.
                houses.hall_wear[town] = years_worn(day, houses.halls[town].since);
            }
            houses.masonry[town] =
                campaign.is_some_and(|game| game.techniques(town).contains(&MASONRY));
        }
        houses.look = campaign.map_or(AGRARIAN, |game| look_shown(game.era_index()));
        // The hamlets: the houses the simulation records at each, on the hamlet's own tile.
        if let Some(game) = campaign {
            let day = game.day();
            let mut nth = [0u8; MAX_TOWNS];
            let founded: Vec<u32> = game.hamlets().iter().map(|h| h.founded_day).collect();
            for (nth, since) in founded.into_iter().enumerate().take(MAX_HAMLETS) {
                let delay = renewal::outlying(game.hamlets()[nth].tile);
                let turn = eras.turn(day, delay, Some(since));
                houses.hamlet_turns[nth] = turn;
                houses.hamlet_wear[nth] = years_worn(day, since.max(turn.since));
            }
            for (slot, hamlet) in houses.hamlets.iter_mut().zip(game.hamlets()) {
                let Some(place) = nth.get_mut(hamlet.town) else {
                    continue;
                };
                *place += 1;
                let there: Vec<_> = game
                    .dwellings(hamlet.town)
                    .iter()
                    .filter(|house| house.place == *place)
                    .collect();
                let states: Vec<DwellingState> =
                    there.iter().map(|house| house.state(day)).collect();
                let (shown, all) = lots_of(&states, HOUSES_PER_TILE);
                let delay = renewal::outlying(hamlet.tile);
                let left = std::array::from_fn(|n| {
                    if n >= shown {
                        return (AGRARIAN, 0);
                    }
                    let house = there[((n + 1) * there.len()).div_ceil(shown) - 1];
                    match house.fallen {
                        Some(Fall::Abandoned(since)) => (
                            eras.turn(since, delay, Some(house.finished)).look,
                            kit::forsaken::decay_of(day.saturating_sub(since) / DAYS_PER_YEAR),
                        ),
                        _ => (AGRARIAN, 0),
                    }
                });
                let burnt = blown(game, hamlet.town, *place);
                let blows = std::array::from_fn(|n| {
                    if n >= shown {
                        return Blow::None;
                    }
                    let seen = seen_on(n, shown, there.len(), &burnt);
                    burnt.get(seen).copied().unwrap_or_default()
                });
                let mut lots = [Lot::Standing; HOUSES_PER_TILE];
                lots.copy_from_slice(&all[..HOUSES_PER_TILE]);
                for (n, lot) in lots.iter_mut().enumerate().take(shown) {
                    *lot = lot_of(states[seen_on(n, shown, there.len(), &burnt)]);
                }
                *slot = Some(Aldea {
                    town: hamlet.town,
                    tile: hamlet.tile,
                    shown,
                    lots,
                    left,
                    blows,
                });
            }
        }
        houses
    }
}

/// Land a town can build houses on: its own dry, open ground, nearest to its centre first.
/// Woods it has not cleared, marsh, peaks and fields are left to trees and farming, and nobody
/// builds where the volcano opens.
pub fn building_tiles(terrain: &Terrain, climate: &Climate, town: usize) -> Vec<usize> {
    let Some(site) = terrain.towns.get(town).map(|site| site.tile) else {
        return Vec::new();
    };
    let mouth = crate::havoc::mouth(terrain, town);
    let mut tiles: Vec<usize> = (0..terrain.tiles.len())
        .filter(|&index| {
            let tile = &terrain.tiles[index];
            usize::from(tile.town) == town + 1
                && Some(index) != mouth
                && index != site
                && tile.elevation > terrain.sea_level
                && tile.freshwater == Freshwater::None
                && !matches!(climate.biome(terrain, index), 1 | 2 | 6 | 7 | 8)
                && is_field(terrain, index, climate).is_none()
        })
        .collect();
    tiles.sort_by_key(|&index| (hex_distance(index, site, terrain.width), index));
    tiles
}

pub(crate) fn tile_point(terrain: &Terrain, index: usize) -> Point {
    let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
    [x, relief::height(terrain, index), z]
}

/// Where house `slot` of a tile stands, and which way it faces.
pub fn house_spot(terrain: &Terrain, index: usize, slot: usize) -> (Point, f32) {
    let [x, y, z] = tile_point(terrain, index);
    let turn = (scatter(index) % 6) as f32 * 60.0;
    let angle = (turn + 120.0 * slot as f32 + 90.0).to_radians();
    let yaw = ((scatter(index + slot * 7919) % 6) as f32 * 60.0).to_radians();
    ([x + 0.22 * angle.cos(), y, z + 0.22 * angle.sin()], yaw)
}

pub(crate) struct Builder<'a> {
    pub(crate) mesh: ReliefMesh,
    palette: &'a Palette,
    /// Color names that were asked for and are not in the palette (they fall back to ink). The
    /// model kit's tests keep this empty, so a typo never ships as a black face.
    pub(crate) missing: std::cell::RefCell<Vec<String>>,
    /// Which drawing of its loop a model of the kit is asked for (`kit::motion::STEPS` to a
    /// loop), or `None` for the model at rest. Models that move read it; the rest ignore it.
    pub(crate) step: Option<u32>,
    /// The doors of the model, as they were drawn: for whoever shuts them (`openings`).
    pub(crate) doors: Vec<Doorway>,
    /// Its windows, noted the same way.
    pub(crate) windows: Vec<Doorway>,
}

/// A door on a front wall that faces +z: the middle of its sill, its size and how far out the
/// wall stands, at the model's own scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Doorway {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub z: f32,
}

pub(crate) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn normalize(a: Point) -> Point {
    let length = dot(a, a).sqrt().max(1e-20);
    [a[0] / length, a[1] / length, a[2] / length]
}

impl<'a> Builder<'a> {
    pub(crate) fn new(palette: &'a Palette) -> Self {
        Self {
            mesh: ReliefMesh::default(),
            palette,
            missing: Default::default(),
            step: None,
            doors: Vec::new(),
            windows: Vec::new(),
        }
    }

    /// Notes that there is a window here (`x` its middle, `y` its sill).
    pub(crate) fn opening(&mut self, x: f32, y: f32, width: f32, height: f32, z: f32) {
        self.windows.push(Doorway {
            x,
            y,
            width,
            height,
            z,
        });
    }

    /// Notes that there is a door here (`at` the x and y of its sill).
    pub(crate) fn doorway(&mut self, x: f32, y: f32, width: f32, height: f32, z: f32) {
        self.doors.push(Doorway {
            x,
            y,
            width,
            height,
            z,
        });
    }

    /// A fresh builder with the same palette and at the same drawing of the loop: for a model
    /// drawn inside another.
    pub(crate) fn child(&self) -> Builder<'a> {
        let mut child = Builder::new(self.palette);
        child.step = self.step;
        child
    }

    /// How far into its loop the model is, 0 to 1 (0 at rest).
    pub(crate) fn phase(&self) -> f32 {
        self.step.map_or(0.0, |step| {
            ((step & !crate::kit::motion::WALKING) % crate::kit::motion::STEPS) as f32
                / crate::kit::motion::STEPS as f32
        })
    }

    /// Whether the model is asked for its walk (`motion::WALKING`) and not what it does standing.
    pub(crate) fn walks(&self) -> bool {
        self.step
            .is_some_and(|step| step & crate::kit::motion::WALKING != 0)
    }

    /// A wave that goes round once a loop: -1 to 1, 0 at rest. `offset` (in loops) keeps parts
    /// of one model, or neighbours, from moving in lock step.
    pub(crate) fn wave(&self, offset: f32) -> f32 {
        if self.step.is_none() {
            return 0.0;
        }
        ((self.phase() + offset) * std::f32::consts::TAU).sin()
    }

    pub(crate) fn color(&self, name: &str) -> [f32; 4] {
        match self.palette.get(name) {
            Some(swatch) => swatch.linear(),
            None => {
                self.missing.borrow_mut().push(name.to_string());
                self.palette.ink.linear()
            }
        }
    }

    fn name_of(&self, color: [f32; 4]) -> Option<&str> {
        self.palette.names().find(|name| {
            self.palette
                .get(name)
                .is_some_and(|swatch| swatch.linear() == color)
        })
    }

    /// The palette this builder paints from.
    pub(crate) fn palette(&self) -> &'a Palette {
        self.palette
    }

    /// The next darker tone of this color's material (`kit::RAMPS`), or the color itself.
    pub(crate) fn shade(&self, color: [f32; 4]) -> [f32; 4] {
        self.name_of(color)
            .and_then(|name| self.palette.get(&crate::kit::darker(name)))
            .map_or(color, |swatch| swatch.linear())
    }

    /// The next lighter tone of this color's material, or the color itself.
    pub(crate) fn tint(&self, color: [f32; 4]) -> [f32; 4] {
        self.name_of(color)
            .and_then(|name| self.palette.get(&crate::kit::lighter(name)))
            .map_or(color, |swatch| swatch.linear())
    }

    /// A box with its edges cut: the four upright corners and the rim of the top are chamfered by
    /// `cut`, so the light breaks on it in more than three faces. Heads, bodies, sacks, stones.
    /// `at` is the middle of its foot. It has a floor, since soft shapes get laid down and seen
    /// from below.
    pub(crate) fn soft(
        &mut self,
        at: Point,
        yaw: f32,
        size: Point,
        cut: f32,
        walls: [f32; 4],
        lid: [f32; 4],
    ) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let (w, h, d) = (size[0] / 2.0, size[1], size[2] / 2.0);
        let cut = cut.min(w * 0.45).min(d * 0.45).min(h * 0.45).max(0.0);
        // The footprint with its corners rounded, and which way each point of it looks.
        const ARC: usize = 3;
        let ring = |inset: f32, y: f32, up: f32| -> Vec<(Point, Point)> {
            let (w, d) = (w - inset, d - inset);
            let k = (cut - inset).max(cut * 0.35).min(w.min(d) * 0.9);
            let mut out = Vec::with_capacity(4 * (ARC + 1));
            for (corner, (sx, sz)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
                .into_iter()
                .enumerate()
            {
                for n in 0..=ARC {
                    let a = (corner as f32 + n as f32 / ARC as f32) * std::f32::consts::FRAC_PI_2;
                    let (sin, cos) = a.sin_cos();
                    let at = local(sx * (w - k) + k * cos, y, sz * (d - k) + k * sin);
                    let flat = (1.0 - up * up).max(0.0).sqrt();
                    let (nx, nz) = (cos * flat, sin * flat);
                    out.push((at, [nx * c - nz * s, up, nx * s + nz * c]));
                }
            }
            out
        };
        let inside = local(0.0, h / 2.0, 0.0);
        // The walls, then the shoulder in two bends up to the lid.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let rings = [
            ring(0.0, 0.0, 0.0),
            ring(0.0, h - cut, 0.0),
            ring(cut * (1.0 - half), h - cut * (1.0 - half), half),
            ring(cut, h, 1.0),
        ];
        let around = rings[0].len();
        for (n, pair) in rings.windows(2).enumerate() {
            let color = if n == 0 { walls } else { lid };
            for k in 0..around {
                let m = (k + 1) % around;
                self.curved(
                    &[pair[0][k], pair[0][m], pair[1][m], pair[1][k]],
                    color,
                    inside,
                );
            }
        }
        let flat = |ring: &[(Point, Point)]| -> Vec<Point> { ring.iter().map(|c| c.0).collect() };
        self.face(&flat(&rings[3]), lid, inside);
        self.face(&flat(&rings[0]), walls, inside);
    }

    /// A box between two points, `thick` wide, at any angle: handles, poles, beams, limbs.
    pub(crate) fn beam(&mut self, a: Point, b: Point, thick: f32, color: [f32; 4]) {
        let along = normalize(sub(b, a));
        let up = if along[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = normalize(cross(along, up)).map(|v| v * thick / 2.0);
        let v = normalize(cross(along, u)).map(|v| v * thick / 2.0);
        let corner = |p: Point, su: f32, sv: f32| -> Point {
            [
                p[0] + su * u[0] + sv * v[0],
                p[1] + su * u[1] + sv * v[1],
                p[2] + su * u[2] + sv * v[2],
            ]
        };
        let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let inside = [
            (a[0] + b[0]) / 2.0,
            (a[1] + b[1]) / 2.0,
            (a[2] + b[2]) / 2.0,
        ];
        for k in 0..4 {
            let (au, av) = signs[k];
            let (bu, bv) = signs[(k + 1) % 4];
            self.face(
                &[
                    corner(a, au, av),
                    corner(a, bu, bv),
                    corner(b, bu, bv),
                    corner(b, au, av),
                ],
                color,
                inside,
            );
        }
        for end in [a, b] {
            let cap: Vec<Point> = signs.iter().map(|&(su, sv)| corner(end, su, sv)).collect();
            self.face(&cap, color, inside);
        }
    }

    /// An upright prism with `sides` faces (a barrel, a well, a tower, a trunk) and a lid.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn prism(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        sides: usize,
        walls: [f32; 4],
        lid: [f32; 4],
        twist: f32,
    ) {
        let ring = |y: f32| -> Vec<Point> {
            (0..sides)
                .map(|k| {
                    let a = twist + k as f32 * std::f32::consts::TAU / sides as f32;
                    [
                        at[0] + radius * a.cos(),
                        at[1] + y,
                        at[2] + radius * a.sin(),
                    ]
                })
                .collect()
        };
        let (low, high) = (ring(0.0), ring(height));
        let inside = [at[0], at[1] + height / 2.0, at[2]];
        for k in 0..sides {
            let n = (k + 1) % sides;
            if sides >= 7 {
                // It stands for a round thing: the light goes round it.
                let out = |p: Point| (p, [p[0] - at[0], 0.0, p[2] - at[2]]);
                let quad = [out(low[k]), out(low[n]), out(high[n]), out(high[k])];
                self.curved(&quad, walls, inside);
            } else {
                self.face(&[low[k], low[n], high[n], high[k]], walls, inside);
            }
        }
        self.face(&high, lid, inside);
    }

    /// One flat-shaded convex polygon, wound to face away from `inside`.
    pub(crate) fn face(&mut self, points: &[Point], color: [f32; 4], inside: Point) {
        let mut points = points.to_vec();
        let mut normal = normalize(cross(sub(points[1], points[0]), sub(points[2], points[0])));
        let centre = points.iter().fold([0.0; 3], |acc, p| {
            [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
        });
        let centre = centre.map(|c| c / points.len() as f32);
        if dot(normal, sub(centre, inside)) < 0.0 {
            points.reverse();
            normal = normal.map(|c| -c);
        }
        let base = self.mesh.positions.len() as u32;
        for &p in &points {
            self.mesh.positions.push(p);
            self.mesh.normals.push(normal);
            self.mesh.colors.push(color);
        }
        for k in 1..points.len() as u32 - 1 {
            self.mesh.indices.extend([base, base + k, base + k + 1]);
        }
    }

    /// A face of a rounded form: each corner has the normal of the curve it lies on, so the light
    /// turns over it smoothly instead of stopping at an edge. Wound to face away from `inside`.
    pub(crate) fn curved(&mut self, corners: &[(Point, Point)], color: [f32; 4], inside: Point) {
        let mut corners = corners.to_vec();
        let flat = cross(
            sub(corners[1].0, corners[0].0),
            sub(corners[2].0, corners[0].0),
        );
        let centre = corners.iter().fold([0.0; 3], |acc, (p, _)| {
            [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
        });
        let centre = centre.map(|c| c / corners.len() as f32);
        if dot(flat, sub(centre, inside)) < 0.0 {
            corners.reverse();
        }
        let base = self.mesh.positions.len() as u32;
        for &(p, n) in &corners {
            self.mesh.positions.push(p);
            self.mesh.normals.push(normalize(n));
            self.mesh.colors.push(color);
        }
        for k in 1..corners.len() - 1 {
            // A sliver with no area (an edge that is not rounded at all) is not drawn.
            let side = cross(
                sub(corners[k].0, corners[0].0),
                sub(corners[k + 1].0, corners[0].0),
            );
            if dot(side, side) > 1e-18 {
                let k = k as u32;
                self.mesh.indices.extend([base, base + k, base + k + 1]);
            }
        }
    }

    /// A box on the ground: four walls and a lid (no floor, it is never seen).
    pub(crate) fn block(
        &mut self,
        at: Point,
        yaw: f32,
        size: Point,
        walls: [f32; 4],
        lid: Option<[f32; 4]>,
    ) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let [w, h, d] = size.map(|v| v / 2.0);
        let h = h * 2.0;
        let inside = local(0.0, h / 2.0, 0.0);
        // Nothing made has a knife edge: the upright corners and the rim are taken off by a
        // hair, and the light runs along them. Kept under an art pixel at a town's distance,
        // so the inker still finds the fold.
        let cut = 0.0026_f32.min(w.min(d).min(h) * 0.16);
        let ring = |inset: f32, y: f32, up: f32| -> [(Point, Point); 8] {
            let (w, d) = (w - inset, d - inset);
            [
                (w, d - cut, 1.0, 0.0),
                (w - cut, d, 0.0, 1.0),
                (-w + cut, d, 0.0, 1.0),
                (-w, d - cut, -1.0, 0.0),
                (-w, -d + cut, -1.0, 0.0),
                (-w + cut, -d, 0.0, -1.0),
                (w - cut, -d, 0.0, -1.0),
                (w, -d + cut, 1.0, 0.0),
            ]
            .map(|(x, z, nx, nz)| {
                let flat = 1.0 - up;
                let (nx, nz) = (nx * flat, nz * flat);
                (local(x, y, z), [nx * c - nz * s, up, nx * s + nz * c])
            })
        };
        let rim = if lid.is_some() { h - cut } else { h };
        let (foot, shoulder) = (ring(0.0, 0.0, 0.0), ring(0.0, rim, 0.0));
        for k in 0..8 {
            let n = (k + 1) % 8;
            self.curved(&[foot[k], foot[n], shoulder[n], shoulder[k]], walls, inside);
        }
        if let Some(lid) = lid {
            let top = ring(cut, h, 1.0);
            for k in 0..8 {
                let n = (k + 1) % 8;
                self.curved(&[shoulder[k], shoulder[n], top[n], top[k]], lid, inside);
            }
            self.face(&top.map(|corner| corner.0), lid, inside);
        }
    }

    /// A gable roof over a `size` block: two slopes with a little thickness at the eaves and the
    /// verges, a ridge cap, two courses of tiles or thatch across each slope, and the two
    /// triangular ends. The trim is the roof color's next darker tone.
    pub(crate) fn gable(
        &mut self,
        at: Point,
        yaw: f32,
        size: Point,
        rise: f32,
        roof: [f32; 4],
        ends: [f32; 4],
    ) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let (w, h, d) = (size[0] / 2.0 + 0.02, size[1], size[2] / 2.0 + 0.02);
        let inside = local(0.0, h + rise / 3.0, 0.0);
        let ridge = |z: f32| local(0.0, h + rise, z);
        let trim = self.shade(roof);
        // How thick the roof reads at its edges, kept small on small roofs.
        let thick = 0.014_f32.min(rise * 0.2);
        let slope = (w * w + rise * rise).sqrt().max(1e-6);
        for side in [-1.0, 1.0] {
            self.face(
                &[
                    local(side * w, h, -d),
                    local(side * w, h, d),
                    ridge(d),
                    ridge(-d),
                ],
                roof,
                inside,
            );
            // The eave: the edge of the roof seen from the side.
            self.face(
                &[
                    local(side * w, h, -d),
                    local(side * w, h, d),
                    local(side * w, h - thick, d),
                    local(side * w, h - thick, -d),
                ],
                trim,
                inside,
            );
            // Courses across the slope, a hair above it.
            let (nx, ny) = (side * rise / slope * 0.002, w / slope * 0.002);
            if rise > 0.04 {
                for from in [0.3, 0.62] {
                    let to = from + 0.07;
                    let on =
                        |f: f32, z: f32| local(side * w * (1.0 - f) + nx, h + rise * f + ny, z);
                    self.face(
                        &[on(from, -d), on(from, d), on(to, d), on(to, -d)],
                        trim,
                        inside,
                    );
                }
            }
            // The verges: the edge of the roof seen from each gable end.
            for end in [-1.0, 1.0] {
                let z = end * d;
                self.face(
                    &[
                        local(side * w, h, z),
                        ridge(z),
                        local(0.0, h + rise - thick, z),
                        local(side * w, h - thick, z),
                    ],
                    trim,
                    local(side * w / 2.0, h + rise / 2.0, 0.0),
                );
            }
        }
        // The ridge cap.
        self.beam(ridge(-d - 0.004), ridge(d + 0.004), thick * 1.3, trim);
        for end in [-1.0, 1.0] {
            let z = end * (d - 0.02);
            self.face(
                &[local(-w + 0.02, h, z), local(w - 0.02, h, z), ridge(z)],
                ends,
                inside,
            );
        }
    }

    /// A pyramid or cone with `sides` faces around a vertical axis, plus its base.
    pub(crate) fn cone(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        sides: usize,
        color: [f32; 4],
        twist: f32,
    ) {
        let apex = [at[0], at[1] + height, at[2]];
        let inside = [at[0], at[1] + height / 3.0, at[2]];
        // From seven sides up it stands for a round thing: twice as fine, and smooth to the light.
        let round = sides >= 7;
        let sides = if round { sides * 2 } else { sides };
        let ring: Vec<(Point, Point)> = (0..sides)
            .map(|k| {
                let a = twist + k as f32 * std::f32::consts::TAU / sides as f32;
                let (sin, cos) = a.sin_cos();
                (
                    [at[0] + radius * cos, at[1], at[2] + radius * sin],
                    [cos * height, radius, sin * height],
                )
            })
            .collect();
        for k in 0..sides {
            let (p, q) = (ring[k], ring[(k + 1) % sides]);
            if round {
                let tip = [p.1[0] + q.1[0], p.1[1] + q.1[1], p.1[2] + q.1[2]];
                self.curved(&[p, q, (apex, tip)], color, inside);
            } else {
                self.face(&[p.0, q.0, apex], color, inside);
            }
        }
        let base: Vec<Point> = ring.iter().map(|corner| corner.0).collect();
        self.face(&base, color, inside);
    }

    /// A canopy of leaves, rounded in five rings: dark underneath where it never sees the sun,
    /// the leaf color around its belly and a lighter cap on top. The tones do not depend on
    /// which way the tree is turned, so the real light can do the rest.
    pub(crate) fn crown(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        color: [f32; 4],
        twist: f32,
    ) {
        let (under, cap) = (self.shade(color), self.tint(color));
        let inside = [at[0], at[1] + height * 0.45, at[2]];
        let ring = |y: f32, r: f32, turn: f32| -> Vec<Point> {
            (0..6)
                .map(|k| {
                    let a = twist + turn + k as f32 * std::f32::consts::TAU / 6.0;
                    [
                        at[0] + radius * r * a.cos(),
                        at[1] + height * y,
                        at[2] + radius * r * a.sin(),
                    ]
                })
                .collect()
        };
        // Foot, underside, belly, shoulder, cap, tip: (height, radius) of each ring.
        let rings = [
            ring(0.2, 0.78, 0.0),
            ring(0.42, 1.0, 0.0),
            ring(0.64, 0.86, 0.0),
            ring(0.84, 0.5, 0.0),
        ];
        let foot = [at[0], at[1], at[2]];
        let tip = [at[0], at[1] + height, at[2]];
        for k in 0..6 {
            let n = (k + 1) % 6;
            self.face(&[rings[0][n], rings[0][k], foot], under, inside);
            self.face(
                &[rings[0][k], rings[0][n], rings[1][n], rings[1][k]],
                under,
                inside,
            );
            self.face(
                &[rings[1][k], rings[1][n], rings[2][n], rings[2][k]],
                color,
                inside,
            );
            self.face(
                &[rings[2][k], rings[2][n], rings[3][n], rings[3][k]],
                color,
                inside,
            );
            self.face(&[rings[3][k], rings[3][n], tip], cap, inside);
        }
    }
}

/// Wall, roof and roof-end colors of each town's way of building (coastal, highland, riverine,
/// ashland, as the four house sprites of the atlas).
const STYLES: [(&str, &str, &str); 4] = [
    ("bone", "terracotta", "wood_mid"),
    ("rock_light", "roof_dark", "rock_mid"),
    ("wood_light", "thatch_mid", "thatch_dark"),
    ("parchment", "roof_light", "plaster_shadow"),
];

/// The technique of the discovery layer that lets a town build in stone, two storeys high.
pub const MASONRY: &str = "craft.masonry";

/// A town with this many houses or fewer is a hamlet: it builds huts.
pub const HAMLET: usize = 5;
/// A town with at least this many houses has two-storey houses at its core.
pub const TOWN: usize = 18;

/// What stands on a house spot (ART_BIBLE §09: hut, house and townhouse are one family that a
/// settlement grows through).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Home {
    Hut,
    House,
    Townhouse,
    Ruin,
    /// The homes of the other eras, the house and the tall house of each: logs under thatch,
    /// brick, concrete, glass, white modules, and the solar houses of the last.
    Cabin,
    Longhouse,
    Brick,
    Tenement,
    Modern,
    Block,
    Glass,
    GlassBlock,
    Module,
    ModuleStack,
    Eco,
    Tower,
    /// Going up: the stage of the works, from 1.
    Works(u8),
    /// Standing but left empty.
    Empty,
}

impl Home {
    /// The same home as an era builds it: the house and the tall house of the old quarter
    /// each have a form in every look, and nobody builds huts once there is brick.
    /// Ruins, works and empty houses are the same in all of them.
    pub fn in_look(self, look: u8) -> Home {
        let [low, tall] = match look {
            0 => [Home::Cabin, Home::Longhouse],
            1 => [Home::House, Home::Townhouse],
            2 => [Home::Brick, Home::Tenement],
            3 => [Home::Modern, Home::Block],
            4 => [Home::Glass, Home::GlassBlock],
            5 => [Home::Module, Home::ModuleStack],
            _ => [Home::Eco, Home::Tower],
        };
        match self {
            Home::Hut if look < 2 => Home::Hut,
            Home::Hut | Home::House => low,
            Home::Townhouse => tall,
            other => other,
        }
    }

    /// The kit model of this home.
    pub fn model(self) -> &'static str {
        match self {
            Home::Hut => "building_hut",
            Home::House => "building_house",
            Home::Townhouse => "building_townhouse",
            Home::Ruin => "building_ruin",
            Home::Cabin => "building_cabin",
            Home::Longhouse => "building_longhouse",
            Home::Glass => "building_house_glass",
            Home::GlassBlock => "building_block_glass",
            Home::Module => "building_house_module",
            Home::ModuleStack => "building_module_stack",
            Home::Brick => "building_house_brick",
            Home::Tenement => "building_tenement",
            Home::Modern => "building_house_modern",
            Home::Block => "building_block",
            Home::Eco => "building_house_eco",
            Home::Tower => "building_tower",
            Home::Works(0 | 1) => "building_foundations",
            Home::Works(2) => "building_frame",
            Home::Works(_) => "building_construction",
            // An empty house is drawn as the house it was (`Houses::form`).
            Home::Empty => "building_house",
        }
    }
}

impl Home {
    /// Where the smoke of this home's hearth comes out, in the model's own frame: the top of
    /// the chimney, or the smoke hole at the peak of a hut. A ruin has no hearth.
    pub fn hearth(self) -> Option<Point> {
        match self {
            Home::Hut => Some([0.0, 0.2, 0.0]),
            Home::House => Some([0.065, 0.262, -0.045]),
            Home::Townhouse => Some([-0.06, 0.342, -0.03]),
            // Brick still burns coal in its grate; what came after is heated otherwise.
            Home::Brick => Some([0.06, 0.292, -0.035]),
            Home::Tenement => Some([-0.06, 0.322, -0.03]),
            // The smoke leaves by the ridge, under the crossed poles.
            Home::Cabin => Some([0.0, 0.205, 0.0]),
            Home::Longhouse => Some([0.0, 0.27, 0.0]),
            Home::Modern | Home::Block | Home::Eco | Home::Tower => None,
            Home::Glass | Home::GlassBlock | Home::Module | Home::ModuleStack => None,
            Home::Ruin | Home::Works(_) | Home::Empty => None,
        }
    }
}

/// The hearth of every standing home of every settled town: where its smoke rises from, and a
/// number that tells the homes apart so they do not all puff together.
pub fn hearths(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
) -> Vec<(Point, usize)> {
    let mut out = Vec::new();
    // A model is centred on its footprint when it is set down: the hearth moves with it.
    // It also stands on the same floor as its house (`ground::floor`), whatever the slope.
    let centre = |kind: Home| -> ([f32; 2], (Point, Point)) {
        let mesh = kit::find(kind.model())
            .map(|model| kit::build(model, palette).0)
            .unwrap_or_default();
        if mesh.positions.is_empty() {
            return Default::default();
        }
        let (low, high) = kit::bounds(&mesh);
        let [x, z] = [(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0];
        let span = (
            [low[0] - x, low[1], low[2] - z],
            [high[0] - x, high[1], high[2] - z],
        );
        ([x, z], span)
    };
    let centres = [
        Home::Hut,
        Home::House,
        Home::Townhouse,
        Home::Cabin,
        Home::Longhouse,
        Home::Brick,
        Home::Tenement,
    ]
    .map(|kind| (kind, centre(kind)));
    for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let standing = houses.standing[town];
        let spots = building_tiles(terrain, climate, town)
            .into_iter()
            .flat_map(|index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)));
        for (n, (index, slot)) in spots.take(standing).enumerate() {
            let kind = houses.home(town, n);
            // The fire is out while the house is in scaffolding.
            let Some(hearth) = kind.hearth().filter(|_| houses.turn(town, n).stands()) else {
                continue;
            };
            let (shift, span) = centres
                .iter()
                .find(|(k, _)| *k == kind)
                .map_or_else(Default::default, |(_, c)| *c);
            let (at, yaw) = house_spot(terrain, index, slot);
            let size = home_size(index, slot);
            let (s, c) = yaw.sin_cos();
            let (x, z) = ((hearth[0] - shift[0]) * size, (hearth[2] - shift[1]) * size);
            out.push((
                [
                    at[0] + x * c - z * s,
                    crate::ground::floor(terrain, span, at, yaw, size) + hearth[1] * size,
                    at[2] + x * s + z * c,
                ],
                index * HOUSES_PER_TILE + slot,
            ));
        }
        // The hearths of the town's hamlets.
        for (aldea, turn) in houses.hamlets.iter().zip(&houses.hamlet_turns) {
            let Some(aldea) = aldea.filter(|a| a.town == town && turn.stands()) else {
                continue;
            };
            if aldea.tile >= terrain.tiles.len() {
                continue;
            }
            for slot in 0..aldea.shown {
                let Some(kind) = aldea
                    .home(slot, standing)
                    .map(|kind| kind.in_look(turn.look))
                else {
                    continue;
                };
                let Some(hearth) = kind.hearth() else {
                    continue;
                };
                let (shift, span) = centres
                    .iter()
                    .find(|(k, _)| *k == kind)
                    .map_or_else(Default::default, |(_, c)| *c);
                let (at, yaw) = house_spot(terrain, aldea.tile, slot);
                let size = home_size(aldea.tile, slot);
                let (s, c) = yaw.sin_cos();
                let (x, z) = ((hearth[0] - shift[0]) * size, (hearth[2] - shift[1]) * size);
                out.push((
                    [
                        at[0] + x * c - z * s,
                        crate::ground::floor(terrain, span, at, yaw, size) + hearth[1] * size,
                        at[2] + x * s + z * c,
                    ],
                    aldea.tile * HOUSES_PER_TILE + slot,
                ));
            }
        }
    }
    out
}

/// What house `n` of a town is (0 is nearest the hall), from how many stand, how many lie in
/// ruins and whether the town knows masonry. A town shows its size and its craft: a hamlet is
/// huts, a village is houses, and a town that has learnt to build in stone has grown a second
/// storey on its oldest quarter, the quarter of its houses around the hall. Ruins are the newest
/// houses, at the edge.
pub fn home(n: usize, standing: usize, masonry: bool) -> Home {
    if n >= standing {
        Home::Ruin
    } else if standing <= HAMLET {
        Home::Hut
    } else if masonry && standing >= TOWN && n < standing / 4 {
        Home::Townhouse
    } else {
        Home::House
    }
}

/// How big a home is against its model: households differ, so houses do too, a little
/// (88 % to 100 %). It is fixed by where the house stands, so a house never changes size.
pub fn home_size(index: usize, slot: usize) -> f32 {
    0.88 + (scatter(index * 13 + slot * 101 + 7) % 7) as f32 * 0.02
}

/// How big the hall is: a hamlet's is a modest one.
pub fn hall_size(standing: usize) -> f32 {
    if standing <= HAMLET {
        0.75
    } else if standing >= TOWN {
        1.0
    } else {
        0.88
    }
}

/// The kit's models built once each, to be set down many times.
pub(crate) struct Stock<'a> {
    palette: &'a Palette,
    built: std::collections::BTreeMap<String, ReliefMesh>,
}

impl<'a> Stock<'a> {
    pub(crate) fn new(palette: &'a Palette) -> Self {
        Self {
            palette,
            built: Default::default(),
        }
    }

    /// The model `id`, repainted with `pairs`; `key` tells apart the repaints of one model.
    pub(crate) fn get(&mut self, id: &str, key: &str, pairs: &[(&str, &str)]) -> &ReliefMesh {
        self.get_at(id, key, pairs, None)
    }

    /// The model at a time of its life: `part` of `stages::PARTS` of the way up while it is
    /// being built, and `wear` years of weather on it once it stands.
    pub(crate) fn get_life(
        &mut self,
        id: &str,
        key: &str,
        pairs: &[(&str, &str)],
        step: Option<u32>,
        (part, wear): (u8, u8),
    ) -> &ReliefMesh {
        use kit::stages;
        let (part, wear) = stages::shown((part, wear));
        if part >= stages::PARTS && wear == 0 {
            return self.get_at(id, key, pairs, step);
        }
        let palette = self.palette;
        // What is going up does not turn its sails yet.
        let step = step.filter(|_| part >= stages::PARTS);
        let name = format!("{id}/{key}/{step:?}/life{part}.{wear}");
        if !self.built.contains_key(&name) {
            let whole = self.get_at(id, key, pairs, step).clone();
            let aged = if part < stages::PARTS {
                stages::raised(&whole, part, palette)
            } else {
                stages::weathered(&whole, wear, palette)
            };
            self.built.insert(name.clone(), aged);
        }
        &self.built[&name]
    }

    /// The model after standing empty (`kit::forsaken`), over the years it already had.
    pub(crate) fn get_empty(
        &mut self,
        id: &str,
        key: &str,
        pairs: &[(&str, &str)],
        decay: u8,
        wear: u8,
    ) -> &ReliefMesh {
        let palette = self.palette;
        let name = format!("{id}/{key}/empty{decay}.{wear}");
        if !self.built.contains_key(&name) {
            let whole = self.get_at(id, key, pairs, None).clone();
            let empty = kit::forsaken::forsaken(&whole, decay, wear, palette);
            self.built.insert(name.clone(), empty);
        }
        &self.built[&name]
    }

    /// The model as time has left it. What fire has done to it comes on top (`get_blown`).
    fn get_aged(&mut self, id: &str, key: &str, pairs: &[(&str, &str)], aged: Aged) -> &ReliefMesh {
        match aged {
            Aged::Kept { part, wear } => self.get_life(id, key, pairs, None, (part, wear)),
            Aged::Left { decay, wear } => self.get_empty(id, key, pairs, decay, wear),
            Aged::Burning { wear } | Aged::Sooty { wear } => {
                self.get_life(id, key, pairs, None, (kit::stages::PARTS, wear))
            }
            Aged::Charred { .. } => self.get(id, key, pairs),
        }
    }

    /// A building that burns, has burnt or lies under ash (`kit::scorched`).
    fn get_blown(&mut self, building: &Building, key: &str, pairs: &[(&str, &str)]) -> &ReliefMesh {
        let palette = self.palette;
        let name = building.name();
        if !self.built.contains_key(&name) {
            let mut mesh = self
                .get_aged(building.model, key, pairs, building.aged)
                .clone();
            mesh = match building.aged {
                Aged::Burning { .. } => kit::scorched::burning(&mesh, palette),
                Aged::Sooty { .. } => kit::scorched::sooty(&mesh, palette),
                Aged::Charred { .. } => kit::scorched::charred(&mesh, palette),
                _ => mesh,
            };
            if building.ash {
                mesh = kit::scorched::ashen(&mesh, palette);
            }
            self.built.insert(name.clone(), mesh);
        }
        &self.built[&name]
    }

    /// The same at one drawing of the model's loop. It keeps the place it has at rest, so a
    /// windmill does not shuffle on its tile as its sails turn.
    pub(crate) fn get_at(
        &mut self,
        id: &str,
        key: &str,
        pairs: &[(&str, &str)],
        step: Option<u32>,
    ) -> &ReliefMesh {
        let palette = self.palette;
        let name = match step {
            Some(step) => format!("{id}/{key}/{step}"),
            None => format!("{id}/{key}"),
        };
        self.built.entry(name).or_insert_with(|| {
            let Some(model) = kit::find(id) else {
                return ReliefMesh::default();
            };
            let rest = kit::build(model, palette).0;
            let mut mesh = match step {
                Some(step) => kit::motion::build_at(model, palette, step),
                None => rest.clone(),
            };
            kit::repaint(&mut mesh, palette, pairs);
            if !rest.positions.is_empty() {
                let (low, high) = kit::bounds(&rest);
                let (cx, cz) = ((low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0);
                for p in &mut mesh.positions {
                    p[0] -= cx;
                    p[2] -= cz;
                }
            }
            mesh
        })
    }
}

/// What time has done to a building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aged {
    /// Going up or standing: how far up it is and how weathered (`Stock::get_life`).
    Kept {
        part: u8,
        wear: u8,
    },
    /// Left empty: how far gone it is, over the wear it had (`Stock::get_empty`).
    Left {
        decay: u8,
        wear: u8,
    },
    /// On fire, over the wear it had, and what the fire left of it (`kit::scorched`).
    Burning {
        wear: u8,
    },
    Sooty {
        wear: u8,
    },
    Charred {
        smokes: bool,
    },
}

/// One building of a town: what is drawn, and the spot it is set down on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Building {
    pub model: &'static str,
    /// The town's materials (`STYLES`) for the homes that are painted in them.
    pub style: Option<usize>,
    pub aged: Aged,
    pub at: Point,
    pub yaw: f32,
    pub size: f32,
    /// Whether it stands on a footing cut to its slope. The hall has the plaza, which is level.
    pub founded: bool,
    /// Whether the trodden yard of the first era lies round it.
    pub yard: bool,
    /// Whether an eruption's ash lies on it.
    pub ash: bool,
}

impl Building {
    /// Everything its drawing depends on, and nothing of where it stands: homes that are the
    /// same share one.
    pub fn name(&self) -> String {
        let style = self.style.map_or(String::new(), |style| style.to_string());
        let ash = if self.ash { "/ash" } else { "" };
        match self.aged {
            Aged::Kept { part, wear } => {
                let (part, wear) = kit::stages::shown((part, wear));
                format!("town/{}/{style}/{part}.{wear}{ash}", self.model)
            }
            Aged::Left { decay, wear } => {
                format!("town/{}/{style}/empty{decay}.{wear}{ash}", self.model)
            }
            Aged::Burning { wear } => format!("town/{}/{style}/burning.{wear}{ash}", self.model),
            Aged::Sooty { wear } => format!("town/{}/{style}/sooty.{wear}{ash}", self.model),
            Aged::Charred { .. } => format!("town/{}/{style}/charred{ash}", self.model),
        }
    }

    /// Its drawing, centred on the origin at full size. Each town builds in its own materials:
    /// the kit's house and townhouse are repainted, and the trim of each roof and wall follows
    /// in the next darker tone of the same material.
    pub(crate) fn drawn<'s>(&self, stock: &'s mut Stock) -> &'s ReliefMesh {
        let (key, paints) = match self.style {
            Some(style) => {
                let (wall, roof, ends) = STYLES[style];
                let [wall_from, wall_trim, roof_from, roof_trim] =
                    if self.model == Home::Townhouse.model() {
                        ["parchment", "aged_paper", "roof_dark", "warm_charcoal"]
                    } else {
                        ["bone", "plaster_shadow", "terracotta", "roof_dark"]
                    };
                let paints = vec![
                    (wall_from, wall.to_string()),
                    (wall_trim, kit::darker(wall)),
                    (roof_from, roof.to_string()),
                    (roof_trim, kit::darker(roof)),
                    ("wood_mid", ends.to_string()),
                ];
                (style.to_string(), paints)
            }
            None => Default::default(),
        };
        let paints: Vec<(&str, &str)> = paints.iter().map(|(from, to)| (*from, &**to)).collect();
        let burnt = !matches!(self.aged, Aged::Kept { .. } | Aged::Left { .. });
        if self.ash || burnt {
            return stock.get_blown(self, &key, &paints);
        }
        stock.get_aged(self.model, &key, &paints, self.aged)
    }

    /// Where its floor is, and whether it needs a footing under it (`lay`).
    pub(crate) fn floor(&self, terrain: &Terrain, stock: &mut Stock) -> (Point, bool) {
        if !self.founded {
            return (self.at, false);
        }
        let mut footing = ReliefMesh::default();
        let span = kit::bounds(stock.get(self.model, "", &[]));
        let (at, yaw, size) = (self.at, self.yaw, self.size);
        let floor = crate::ground::bed(&mut footing, terrain, span, at, yaw, size, [0.0; 4]);
        (floor, !footing.positions.is_empty())
    }

    /// Lays what lies between it and the ground of its spot, the footing and the yard, and says
    /// where its floor is. The footing is that of the finished house, whatever stands of it.
    pub(crate) fn lay(
        &self,
        into: &mut ReliefMesh,
        terrain: &Terrain,
        stock: &mut Stock,
        earth: [f32; 4],
    ) -> Point {
        let mut at = self.at;
        if self.founded {
            let span = kit::bounds(stock.get(self.model, "", &[]));
            at = crate::ground::bed(into, terrain, span, at, self.yaw, self.size, earth);
        }
        if self.yard {
            let yard = stock.get("era0_yard", "", &[]);
            crate::ground::drape(into, terrain, yard, self.at, self.yaw);
        }
        at
    }
}

/// The hall, houses and ruins of a settled town and of its hamlets. `tiles` are its
/// `building_tiles`.
pub fn buildings(
    terrain: &Terrain,
    climate: &Climate,
    houses: &Houses,
    town: usize,
    tiles: &[usize],
) -> Vec<Building> {
    let mut out = Vec::new();
    if climate.settled.get(town) != Some(&true) || town >= terrain.towns.len() {
        return out;
    }
    let styled =
        |kind| matches!(kind, Home::House | Home::Townhouse).then_some(town % STYLES.len());
    let whole = Aged::Kept {
        part: kit::stages::PARTS,
        wear: 0,
    };
    let standing = houses.standing[town];
    // The hall on the town's own tile, built as the era builds.
    let turn = houses.halls[town];
    out.push(Building {
        model: kit::forms::in_look("building_civic", turn.look),
        style: None,
        aged: Aged::Kept {
            part: turn.part,
            wear: houses.hall_wear[town],
        },
        at: tile_point(terrain, terrain.towns[town].tile),
        yaw: 0.0,
        size: hall_size(standing),
        founded: false,
        yard: false,
        ash: houses.ash[town] >= 50,
    });
    // The ash is thinner each year: fewer roofs keep it, always the same ones to the last.
    let dusted = |index: usize, slot: usize| {
        scatter(index * 23 + slot * 7 + 3) % 100 < u32::from(houses.ash[town])
    };
    let home = |kind: Home, aged, index, slot, yard| {
        let (at, yaw) = house_spot(terrain, index, slot);
        Building {
            model: kind.model(),
            style: styled(kind),
            aged,
            at,
            yaw,
            size: home_size(index, slot),
            founded: true,
            yard,
            ash: dusted(index, slot),
        }
    };
    let spots = tiles
        .iter()
        .flat_map(|&index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)));
    let wanted = standing + houses.ruined[town];
    for (n, (index, slot)) in spots.take(wanted).enumerate() {
        let lot = n.min(MAX_HOUSES - 1);
        let (turn, wear) = (houses.turn(town, n), houses.wear[town][lot]);
        // A house that stands shows its years; works, ruins and empty lots are their own
        // drawings already.
        let lived_in = houses.lived_in(town, n);
        let (kind, aged) = match houses.home(town, n) {
            home if blackened(home, houses.blows[town][lot], wear).is_some() => {
                let aged = blackened(home, houses.blows[town][lot], wear);
                (
                    houses.form(town, n),
                    aged.unwrap_or(Aged::Charred { smokes: false }),
                )
            }
            Home::Empty => {
                let decay = houses.decay[town][lot];
                (houses.form(town, n), Aged::Left { decay, wear })
            }
            kind if lived_in => {
                let part = turn.part;
                (kind, Aged::Kept { part, wear })
            }
            kind => (kind, whole),
        };
        out.push(home(kind, aged, index, slot, turn.look == 0 && lived_in));
    }
    // The town's hamlets, out in its land: the same houses in the town's own materials.
    for (nth, aldea) in houses.hamlets.iter().enumerate() {
        let Some(aldea) = aldea.filter(|a| a.town == town && a.tile < terrain.tiles.len()) else {
            continue;
        };
        let (turn, wear) = (houses.hamlet_turns[nth], houses.hamlet_wear[nth]);
        for slot in 0..aldea.shown {
            let (left, decay) = aldea.left[slot];
            let lived_in = aldea.lived_in(slot);
            let built = Aldea::form(standing).in_look(turn.look);
            let (kind, aged) = match aldea.home(slot, standing) {
                Some(home) if blackened(home, aldea.blows[slot], wear).is_some() => {
                    let aged = blackened(home, aldea.blows[slot], wear);
                    (built, aged.unwrap_or(Aged::Charred { smokes: false }))
                }
                Some(Home::Empty) => (
                    Aldea::form(standing).in_look(left),
                    Aged::Left { decay, wear },
                ),
                Some(kind) if lived_in => {
                    let part = turn.part;
                    (kind.in_look(turn.look), Aged::Kept { part, wear })
                }
                Some(kind) => (kind.in_look(turn.look), whole),
                None => continue,
            };
            out.push(home(
                kind,
                aged,
                aldea.tile,
                slot,
                turn.look == 0 && lived_in,
            ));
        }
    }
    out
}

/// Every town as one mesh, for the tests: the game shows each building on its own (`streets`).
#[cfg(test)]
pub(crate) fn towns(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
) -> ReliefMesh {
    let mut stock = Stock::new(palette);
    let mut out = ReliefMesh::default();
    let earth = palette.town.side.linear();
    for town in 0..MAX_TOWNS {
        let tiles = building_tiles(terrain, climate, town);
        for building in buildings(terrain, climate, houses, town, &tiles) {
            let at = building.lay(&mut out, terrain, &mut stock, earth);
            let drawn = building.drawn(&mut stock);
            kit::place_scaled(&mut out, drawn, at, building.yaw, building.size);
        }
    }
    out
}

pub fn leaves(season: Season) -> &'static str {
    match season {
        Season::Spring => "leaf_light",
        Season::Summer => "leaf_mid",
        Season::Harvest => "terracotta",
        Season::Winter => "wood_mid",
    }
}

/// How the leaves of a broadleaf tree are repainted in a season, tone for tone, so the crown
/// keeps its light and dark sides: fresh in spring, turned in autumn, bare brown in winter.
pub fn foliage(season: Season) -> &'static [(&'static str, &'static str)] {
    match season {
        Season::Spring => &[
            ("deep_forest", "leaf_dark"),
            ("leaf_dark", "leaf_mid"),
            ("leaf_mid", "leaf_light"),
            ("leaf_light", "grass_light"),
        ],
        Season::Summer => &[],
        Season::Harvest => &[
            ("deep_forest", "soil_mid"),
            ("leaf_dark", "hair_auburn"),
            ("leaf_mid", "cloth_ochre_dark"),
            ("leaf_light", "cloth_ochre"),
        ],
        Season::Winter => &[
            ("deep_forest", "wood_dark"),
            ("leaf_dark", "wood_dark"),
            ("leaf_mid", "wood_mid"),
            ("leaf_light", "wood_light"),
        ],
    }
}

/// What a garden or a bed of flowers looks like in winter: last summer's stalks and seed heads,
/// dry vines on their poles and bare soil where the pumpkins were. Cabbages stand the cold.
pub fn garden(season: Season) -> &'static [(&'static str, &'static str)] {
    match season {
        Season::Winter => &[
            ("grass_dark", "thatch_dark"),
            ("grass_mid", "wood_mid"),
            ("grass_light", "thatch_dark"),
            ("leaf_mid", "wood_mid"),
            ("terracotta", "soil_light"),
            ("cloth_berry", "wood_mid"),
            ("cloth_ochre", "thatch_dark"),
            ("bone", "thatch_mid"),
            ("muted_blue", "wood_light"),
            ("pale_gold", "wood_dark"),
        ],
        _ => &[],
    }
}

/// A kind of plant of the kit as it grows on the island: its model, how tall a grown one stands
/// against the model, and whether its leaves turn with the seasons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plant {
    pub model: &'static str,
    /// Size of a grown plant against its model.
    pub grown: f32,
    pub turns: bool,
}

/// Ground this far above the shore keeps snow on its pines in winter.
const SNOW_LINE: f32 = relief::SHORE + 4.0 * relief::TERRACE;

/// Whether a plant is a tree a town fells for firewood and timber: bushes, reeds and scrub are
/// left where they grow.
pub fn is_tree(model: &str) -> bool {
    ["pine", "oak", "tree", "palm"]
        .iter()
        .any(|word| model.contains(word))
}

/// The fewest trees on a tile of forest or jungle: enough for them to close into a wood seen
/// from afar.
pub const WOOD: usize = 4;

/// What grows on a tile of this biome, and how many: `hash` scatters the tile's luck. Forests
/// are thick with pines, the jungle with tall broad trees, marshes hold reeds and a few oaks,
/// plains and steppe a lone oak or bush, and the desert a cactus now and then.
pub fn plants(biome: u8, hash: usize, high: bool, winter: bool) -> (Plant, usize) {
    let plant = |model, grown, turns| Plant {
        model,
        grown,
        turns,
    };
    match biome {
        // Forest pines stand well over the roofs: about 8 m grown, to the house's 6.
        8 => {
            let model = if winter && high {
                "nature_snow_pine"
            } else {
                "nature_pine"
            };
            (plant(model, 1.6, false), WOOD + hash % 2)
        }
        // The jungle keeps its leaves all year.
        6 => (plant("nature_jungle_tree", 1.2, false), WOOD + hash % 2),
        7 if hash.is_multiple_of(3) => (plant("nature_oak", 1.2, true), 1),
        7 if hash % 3 == 1 => (plant("nature_reeds", 1.0, false), 1),
        9 if hash.is_multiple_of(8) => (plant("nature_oak", 1.3, true), 1),
        9 if hash % 8 == 3 => (plant("nature_bush", 1.0, true), 1),
        5 if hash.is_multiple_of(8) => (plant("nature_oak", 1.1, true), 1),
        5 if hash % 8 == 3 => (plant("nature_scrub", 1.0, false), 1),
        4 if hash.is_multiple_of(6) => (plant("nature_cactus", 1.0, false), 1),
        _ => (plant("nature_pine", 1.0, false), 0),
    }
}

/// How near a settled town's hall no grove grows: its houses, its yards and its fields are there.
const OPEN: i32 = 5;

/// What grows where the trees of the open land gather. The simulation gives plains, steppe and
/// marsh a good part of the island's wood (`yields`): it stands in groves, thick in the middle and
/// thin at the edge, not one tree here and another there. A town fells and regrows them as it does
/// any wood. Nothing where the land is open.
pub fn grove(terrain: &Terrain, index: usize) -> Option<(Plant, usize)> {
    let biome = terrain.tiles[index].biome;
    // How much of the land they cover, by its wood: marsh, then plains, then steppe.
    let least = match biome {
        7 => 0.30,
        9 => 0.38,
        5 => 0.55,
        _ => return None,
    };
    let [x, y, z] = tile_point(terrain, index);
    let noise = crate::ground::noise;
    let thick = noise(x * 0.27, z * 0.27, 71) + 0.35 * noise(x * 0.9, z * 0.9, 72);
    if thick < least {
        return None;
    }
    let plant = |model, grown, turns| Plant {
        model,
        grown,
        turns,
    };
    let count = if thick < least + 0.1 { 2 } else { WOOD };
    // Pines on the high ground and in a stand of their own here and there; oaks elsewhere.
    let pines = y > SNOW_LINE || noise(x * 0.13, z * 0.13, 73) > 0.45;
    Some(if pines {
        (plant("nature_pine", 1.5, false), count)
    } else {
        (plant("nature_oak", 1.3, true), count)
    })
}

/// How big one plant is against a grown one of its kind: woods hold saplings, grown trees and a
/// few old giants (70 % to 130 %).
pub fn growth(hash: usize) -> f32 {
    [0.7, 0.85, 1.0, 1.0, 1.15, 1.3][hash % 6]
}

/// Years a plant takes to reach its full size.
pub const GROWING_YEARS: u32 = 12;

/// How far along its growth a plant is this year, from a sapling (0.4) to full size (1). Every
/// plant has its own span of life, 40 to 88 years, and its own year of birth; when it dies of
/// age a sapling takes its place, so a wood is never all one age and changes over a century.
pub fn youth(hash: usize, year: u32) -> f32 {
    let span = 40 + (hash % 5) as u32 * 12;
    let born = (hash as u32).wrapping_mul(7) % span;
    let age = (year + born) % span;
    if age >= GROWING_YEARS {
        1.0
    } else {
        0.4 + 0.6 * age as f32 / GROWING_YEARS as f32
    }
}

/// The leaves' repaint of a plant that turns, under the name its drawings are kept by.
pub(crate) fn coat(turns: bool, season: Season) -> &'static [(&'static str, &'static str)] {
    if turns {
        foliage(season)
    } else {
        &[]
    }
}

/// The model a plant is drawn from in a season: what turns drops its leaves in winter.
pub(crate) fn drawn_from(model: &'static str, turns: bool, season: Season) -> &'static str {
    if turns && season == Season::Winter {
        kit::nature::wintered(model)
    } else {
        model
    }
}

/// How far the wind can push the top of a plant sideways, against the plant's height.
pub const SWAY: f32 = 0.05;

/// One plant of the island: which model it is, where it stands and how big it is this year.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Planted {
    pub model: &'static str,
    /// Whether its leaves turn with the seasons.
    pub turns: bool,
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
}

/// The island's plants: woods, lone trees, reeds, bushes and cactus, each in its biome and away
/// from settled towns, their fields and their roads. `shape` is the lie of this same land.
pub fn planted(
    terrain: &Terrain,
    shape: &crate::ground::Shape,
    climate: &Climate,
    roads: &crate::roads::Roads,
) -> Vec<Planted> {
    let mut out = Vec::new();
    let winter = climate.season == Season::Winter;
    for (index, tile) in terrain.tiles.iter().enumerate() {
        if tile.elevation <= terrain.sea_level || tile.freshwater != Freshwater::None {
            continue;
        }
        let near_town = terrain.towns.iter().enumerate().any(|(town, site)| {
            climate.settled.get(town) == Some(&true)
                && hex_distance(index, site.tile, terrain.width) <= 1
        });
        if near_town || climate.is_cleared(index) || is_field(terrain, index, climate).is_some() {
            continue;
        }
        let ground = relief::height(terrain, index);
        let biome = climate.biome(terrain, index);
        if matches!(biome, 5 | 9) && ground <= relief::SHORE {
            continue;
        }
        let by_town = || {
            terrain.towns.iter().enumerate().any(|(town, site)| {
                climate.settled.get(town) == Some(&true)
                    && hex_distance(index, site.tile, terrain.width) <= OPEN
            })
        };
        let high = ground > SNOW_LINE;
        let (plant, count) = grove(terrain, index)
            .filter(|_| !by_town())
            .unwrap_or_else(|| plants(biome, scatter(index) as usize, high, winter));
        let [x, y, z] = tile_point(terrain, index);
        for k in 0..count {
            let h = scatter(index * 31 + k + 1);
            // Alone, anywhere about the middle of the tile; in a wood, spread over all of it, so
            // that the wood closes from one tile to the next.
            let (angle, reach) = if count > 2 {
                let turn = (scatter(index) % 360) as f32 / 360.0 + k as f32 / count as f32;
                let stray = (h % 41) as f32 / 40.0 - 0.5;
                let angle = (turn + stray * 0.6 / count as f32) * std::f32::consts::TAU;
                (angle, 0.2 + (h / 41 % 17) as f32 * 0.015)
            } else {
                let angle = (h % 360) as f32 * std::f32::consts::TAU / 360.0;
                (angle, 0.12 + (h % 17) as f32 * 0.01)
            };
            let (px, pz) = (x + reach * angle.cos(), z + reach * angle.sin());
            if !roads.is_clear(terrain, px, pz) {
                continue;
            }
            // Where a town has cut or burnt its woods, a stump stands for each tree gone: the
            // same trees go first every time, so the woods thin and thicken without flickering.
            let felled = is_tree(plant.model)
                && usize::from(tile.town)
                    .checked_sub(1)
                    .and_then(|town| climate.woods.get(town))
                    .is_some_and(|&woods| {
                        (h / 13) % u32::from(crate::seasons::WOODS) >= u32::from(woods)
                    });
            // What the last fire took stands black for a year.
            let singed = is_tree(plant.model)
                && usize::from(tile.town)
                    .checked_sub(1)
                    .and_then(|town| climate.singed.get(town))
                    .is_some_and(|&share| (h / 101) % 100 < u32::from(share));
            out.push(Planted {
                model: match (singed, felled) {
                    (true, _) => "nature_burnt_tree",
                    (_, true) => "nature_stump",
                    _ => plant.model,
                },
                turns: plant.turns && !felled && !singed,
                at: shape.settle(terrain, [px, y, pz]),
                yaw: (h % 60) as f32 * 0.105,
                scale: plant.grown
                    * growth((h / 7) as usize)
                    * youth((h / 7) as usize, climate.year),
            });
        }
    }
    out
}

/// The island's plants as one mesh, for the tests: the game shows each on its own (`woods`).
#[cfg(test)]
pub(crate) fn trees(terrain: &Terrain, palette: &Palette, climate: &Climate) -> ReliefMesh {
    let mut stock = Stock::new(palette);
    let mut out = ReliefMesh::default();
    let roads = crate::roads::Roads::of(terrain, climate);
    for plant in planted(terrain, &crate::ground::Shape::of(terrain), climate, &roads) {
        let key = if plant.turns { "season" } else { "" };
        let mesh = stock.get(plant.model, key, coat(plant.turns, climate.season));
        kit::place_scaled(&mut out, mesh, plant.at, plant.yaw, plant.scale);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn island() -> (Terrain, Palette) {
        (Terrain::generate(42), Palette::load().unwrap())
    }

    fn faces_out(mesh: &ReliefMesh) {
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        for tri in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize]);
            let facing = cross(sub(b, a), sub(c, a));
            let normal = mesh.normals[tri[0] as usize];
            assert!(dot(facing, normal) > 0.0, "{a:?} {b:?} {c:?} {normal:?}");
        }
        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn what_drops_its_leaves_stands_bare_in_winter_and_no_smaller() {
        let palette = Palette::load().unwrap();
        let mut stock = Stock::new(&palette);
        let leaves: Vec<[f32; 4]> = foliage(Season::Winter)
            .iter()
            .map(|(leaf, _)| palette.get(leaf).unwrap().linear())
            .collect();
        for id in ["nature_oak", "nature_bush"] {
            assert_eq!(drawn_from(id, true, Season::Summer), id);
            assert_eq!(drawn_from(id, false, Season::Winter), id);
            let bare = drawn_from(id, true, Season::Winter);
            assert_ne!(bare, id);
            let (_, tall) = kit::bounds(stock.get(id, "", &[]));
            let mesh = stock.get(bare, "", coat(true, Season::Winter));
            assert!(!mesh.colors.iter().any(|color| leaves.contains(color)));
            let (_, high) = kit::bounds(mesh);
            for axis in 0..3 {
                let part = high[axis] / tall[axis];
                assert!((0.75..1.25).contains(&part), "{bare} axis {axis}: {part}");
            }
        }
        // The pine keeps its needles all year.
        assert_eq!(
            drawn_from("nature_pine", false, Season::Winter),
            "nature_pine"
        );
    }

    #[test]
    fn houses_follow_population_and_ruins_follow_lost_homes() {
        let world =
            World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let houses = Houses::of(&world);
        for (town, state) in world.towns().iter().enumerate() {
            if state.population == 0 {
                assert_eq!(houses.standing[town], 0);
            } else {
                let expected =
                    (state.population.div_ceil(PEOPLE_PER_HOUSE) as usize).min(MAX_HOUSES);
                assert_eq!(houses.standing[town], expected);
            }
            assert_eq!(houses.ruined[town], 0, "a new world has no ruins");
        }
        assert!(houses.standing.iter().sum::<usize>() > 20);
    }

    /// The island of the tests has open land everywhere; a player picks any seed.
    #[test]
    fn a_town_founded_in_the_woods_clears_room_to_live_on_any_island() {
        let (mut hewn, mut sown) = (0, 0);
        for seed in 0..300 {
            let terrain = Terrain::watersheds(seed);
            let climate = Climate {
                hewn: crate::seasons::hewn(&terrain),
                ..Climate::calm()
            };
            for town in 0..terrain.towns.len() {
                let homes = building_tiles(&terrain, &climate, town).len() * HOUSES_PER_TILE;
                assert!(homes >= 36, "seed {seed}, town {town}: {homes} houses");
                hewn += usize::from(climate.hewn[town]);
                let farmed = |tile| is_field(&terrain, tile, &climate) == Some(town);
                let sows = climate.hewn[town] && (0..terrain.tiles.len()).any(farmed);
                sown += usize::from(sows);
            }
            // No tree is left where they build and sow.
            if seed == 5 {
                let shape = crate::ground::Shape::of(&terrain);
                assert!(climate.hewn[2]);
                let roads = crate::roads::Roads::of(&terrain, &climate);
                let cleared = |at: Point| {
                    building_tiles(&terrain, &climate, 2).into_iter().any(|t| {
                        let [x, _, z] = tile_point(&terrain, t);
                        (x - at[0]).hypot(z - at[2]) < 0.3
                    })
                };
                let trees = planted(&terrain, &shape, &climate, &roads);
                let wood = trees.iter().filter(|tree| cleared(tree.at)).count();
                assert!(wood < 12, "{wood} trees on the cleared land");
            }
        }
        assert!(hewn > 50, "{hewn}");
        // Fields fall by chance: a very small town can be left without one.
        assert!(sown * 10 >= hewn * 9, "{sown} of {hewn} towns sow");
    }

    #[test]
    fn houses_stand_on_their_own_town_at_ground_height() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        for town in 0..terrain.towns.len() {
            let tiles = building_tiles(&terrain, &climate, town);
            assert!(
                tiles.len() * HOUSES_PER_TILE >= 12,
                "town {town} has room for a dozen houses"
            );
            for &index in &tiles {
                assert_eq!(usize::from(terrain.tiles[index].town), town + 1);
                let (at, _) = house_spot(&terrain, index, 0);
                assert_eq!(at[1], relief::height(&terrain, index));
            }
        }
        let houses = Houses {
            standing: [10; MAX_TOWNS],
            ..Houses::default()
        };
        let mesh = towns(&terrain, &palette, &climate, &houses);
        faces_out(&mesh);
        assert!(mesh.triangles() > 0);
    }

    #[test]
    fn more_people_more_houses_and_ruins_lose_their_roofs() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        let mut few = Houses::default();
        few.standing[1] = 4;
        let mut many = few;
        many.standing[1] = 20;
        let small = towns(&terrain, &palette, &climate, &few).triangles();
        let large = towns(&terrain, &palette, &climate, &many).triangles();
        assert!(large > small);
        // A ruin stands lower than the house it was, and a town with ruins is not the town
        // it was.
        let mut burnt = few;
        burnt.standing[1] = 2;
        burnt.ruined[1] = 2;
        assert_ne!(
            towns(&terrain, &palette, &climate, &burnt),
            towns(&terrain, &palette, &climate, &few)
        );
        let tall = |id: &str| kit::metres(&kit::build(kit::find(id).unwrap(), &palette).0);
        assert!(tall("building_ruin") < tall("building_hut"));
        assert!(tall("building_ruin") < tall("building_house"));
    }

    #[test]
    fn a_settlement_grows_from_huts_to_houses_to_a_two_storey_core() {
        // A hamlet is all huts, with or without masonry.
        for masonry in [false, true] {
            assert!((0..HAMLET).all(|n| home(n, HAMLET, masonry) == Home::Hut));
            // A village is all houses.
            assert!((0..12).all(|n| home(n, 12, masonry) == Home::House));
            // Whatever the size, what lies beyond the standing houses is ruins.
            for standing in [0, 3, 12, 30] {
                assert_eq!(home(standing, standing, masonry), Home::Ruin);
                assert_eq!(home(standing + 3, standing, masonry), Home::Ruin);
            }
        }
        // A big town without masonry is still all houses: size alone raises no second storey.
        assert!((0..24).all(|n| home(n, 24, false) == Home::House));
        // With masonry it has townhouses at its core, a quarter of its houses, and houses around.
        let town: Vec<Home> = (0..24).map(|n| home(n, 24, true)).collect();
        assert_eq!(town.iter().filter(|&&h| h == Home::Townhouse).count(), 6);
        assert!(town[..6].iter().all(|&h| h == Home::Townhouse));
        assert!(town[6..].iter().all(|&h| h == Home::House));
        // The technique named here is one the simulation has.
        assert!(strata_sim::campaign::technique_ids().contains(&MASONRY));
        let palette = Palette::load().unwrap();
        for kind in [Home::Hut, Home::House, Home::Townhouse, Home::Ruin] {
            assert!(kit::find(kind.model()).is_some());
        }
        // The family is ordered by height: ruin, hut, house, townhouse, and the hall over all.
        let tall = |id: &str| kit::metres(&kit::build(kit::find(id).unwrap(), &palette).0);
        let ladder = [Home::Ruin, Home::Hut, Home::House, Home::Townhouse].map(|k| tall(k.model()));
        assert!(
            ladder.windows(2).all(|pair| pair[0] < pair[1]),
            "{ladder:?}"
        );
        assert!(tall("building_civic") * hall_size(HAMLET) > ladder[1]);
        assert!(tall("building_civic") * hall_size(TOWN) > ladder[3]);
        assert!(hall_size(HAMLET) < hall_size(10) && hall_size(10) < hall_size(TOWN));
    }

    #[test]
    fn homes_keep_their_size_fit_their_spot_and_wear_their_towns_colors() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        // Sizes vary a little between households and never change for one house.
        let mut sizes = std::collections::BTreeSet::new();
        for index in 0..200 {
            for slot in 0..HOUSES_PER_TILE {
                let size = home_size(index, slot);
                assert!((0.88..=1.0).contains(&size));
                assert_eq!(size, home_size(index, slot));
                sizes.insert((size * 100.0).round() as u32);
            }
        }
        assert!(sizes.len() >= 5, "{sizes:?}");
        // The widest home, at full size, fits between two spots of one tile without touching.
        let between = 2.0 * 0.22 * (60.0_f32).to_radians().sin();
        for kind in [Home::Hut, Home::House, Home::Townhouse, Home::Ruin] {
            // As `towns` sets it down: centred on its own footprint.
            let mut mesh = kit::build(kit::find(kind.model()).unwrap(), &palette).0;
            kit::centre(&mut mesh);
            let (low, high) = kit::bounds(&mesh);
            let reach = low[0].abs().max(high[0]).hypot(low[2].abs().max(high[2]));
            assert!(2.0 * reach <= between + 0.01, "{kind:?} reaches {reach}");
        }
        // Two towns of different styles do not share their wall color.
        let houses = Houses {
            standing: [10; MAX_TOWNS],
            ..Houses::default()
        };
        let mesh = towns(&terrain, &palette, &climate, &houses);
        faces_out(&mesh);
        for (wall, roof, _) in STYLES {
            for name in [wall, roof] {
                let color = palette.get(name).unwrap().linear();
                assert!(mesh.colors.contains(&color), "no {name} in the towns");
            }
        }
        // A person (0.075) is shorter than the lowest standing home's walls and a door admits them.
        let (_, top) = kit::bounds(&mesh);
        assert!(top[1] > kit::PERSON * 2.0);
    }

    #[test]
    fn a_town_that_spends_its_woods_is_left_with_stumps() {
        let (terrain, palette) = island();
        let whole = Climate::calm();
        let stump = kit::build(kit::find("nature_stump").unwrap(), &palette).0;
        // How much there is to see of the woods: a stump is finely drawn, but it is small.
        let surface = |mesh: &ReliefMesh| -> f32 {
            let area = |tri: &[u32]| {
                let [a, b, c] = [0, 1, 2].map(|k| mesh.positions[tri[k] as usize]);
                let n = cross(sub(b, a), sub(c, a));
                dot(n, n).sqrt() / 2.0
            };
            mesh.indices.chunks(3).map(area).sum()
        };
        let seen_of = |climate: &Climate| surface(&trees(&terrain, &palette, climate));
        assert!(is_tree("nature_pine") && is_tree("nature_oak") && is_tree("nature_palm"));
        assert!(!is_tree("nature_bush") && !is_tree("nature_reeds") && !is_tree("nature_scrub"));
        // The fewer woods stand, the less there is to see of them: a stump is a small thing.
        let mut seen = vec![seen_of(&whole)];
        for woods in (0..crate::seasons::WOODS).rev() {
            let mut thin = whole;
            thin.woods = [woods; MAX_TOWNS];
            seen.push(seen_of(&thin));
        }
        assert!(seen.windows(2).all(|pair| pair[0] >= pair[1]), "{seen:?}");
        assert!(
            seen[0] > *seen.last().unwrap(),
            "bare slopes have fewer trees: {seen:?}"
        );
        // Nothing vanishes: every tree gone has left its stump, in the same place.
        let mut bare = whole;
        bare.woods = [0; MAX_TOWNS];
        let (full, cut) = (
            trees(&terrain, &palette, &whole),
            trees(&terrain, &palette, &bare),
        );
        let felled = surface(&full) - surface(&cut);
        assert!(felled > 0.0 && !stump.positions.is_empty());
        // Only one town's woods: the others are untouched, and land no town owns keeps its trees.
        let mut one = whole;
        one.woods[0] = 0;
        let some = seen_of(&one);
        assert!(some < seen[0] && some > *seen.last().unwrap());
        // The same trees fall first every time.
        let mut half = whole;
        half.woods = [4; MAX_TOWNS];
        assert_eq!(
            trees(&terrain, &palette, &half),
            trees(&terrain, &palette, &half)
        );
    }

    #[test]
    fn plants_keep_their_biome_their_proportions_and_their_ages() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        let tall = |id: &str| kit::metres(&kit::build(kit::find(id).unwrap(), &palette).0);
        let house = tall("building_house");
        // Every plant the island grows is in the kit, and a grown forest pine and a grown
        // jungle tree stand over the roofs, while bushes, scrub and reeds stay under the eaves.
        for biome in 1..=9u8 {
            for hash in 0..48 {
                for (high, winter) in [(false, false), (true, true)] {
                    let (plant, count) = plants(biome, hash, high, winter);
                    assert!(kit::find(plant.model).is_some(), "{}", plant.model);
                    // A wood is thick enough to look like one from far away, and nothing else is.
                    let wood = matches!(biome, 6 | 8);
                    assert!(count <= WOOD + 1 && (count >= WOOD) == wood);
                    let grown = tall(plant.model) * plant.grown;
                    // The oldest giant of any kind stays under the tallest thing a group allows.
                    assert!(
                        grown * growth(5) <= 16.0,
                        "{} grows to {grown}",
                        plant.model
                    );
                }
            }
        }
        // On open land they gather in groves, over a part of it and never all of it.
        let open: Vec<usize> = (0..terrain.tiles.len())
            .filter(|&i| terrain.tiles[i].biome == 9 && !terrain.tiles[i].is_sea())
            .collect();
        let groves = open.iter().filter(|&&i| grove(&terrain, i).is_some());
        let share = groves.count() * 100 / open.len();
        assert!((8..=35).contains(&share), "{share} % of the plains");
        let (pine, pines) = plants(8, 0, false, false);
        assert!(pines >= 1 && tall(pine.model) * pine.grown > house);
        let (jungle, _) = plants(6, 0, false, false);
        assert!(tall(jungle.model) * jungle.grown > house);
        for id in ["nature_bush", "nature_scrub", "nature_reeds"] {
            assert!(tall(id) < house * 0.6, "{id}");
        }
        // Snow sits on the pines only in winter and only on high ground.
        assert_eq!(plants(8, 0, true, true).0.model, "nature_snow_pine");
        assert_eq!(plants(8, 0, false, true).0.model, "nature_pine");
        assert_eq!(plants(8, 0, true, false).0.model, "nature_pine");
        // Mountains, glaciers and tundra grow nothing.
        for biome in [1, 2, 3] {
            assert!((0..48).all(|hash| plants(biome, hash, false, false).1 == 0));
        }
        // Ages: saplings to giants, the same for the same tree.
        let ages: Vec<f32> = (0..6).map(growth).collect();
        assert_eq!(ages, [0.7, 0.85, 1.0, 1.0, 1.15, 1.3]);
        assert_eq!(growth(13), growth(1));
        // A plant grows from a sapling to its full size, stays there, and is replaced in time.
        for hash in 0..60 {
            let sizes: Vec<f32> = (0..200).map(|year| youth(hash, year)).collect();
            assert!(sizes.iter().all(|size| (0.4..=1.0).contains(size)));
            assert!(sizes.contains(&0.4) && sizes.contains(&1.0), "plant {hash}");
            for pair in sizes.windows(2) {
                // Year on year it only grows, except the year a sapling takes its place.
                assert!(pair[1] >= pair[0] || pair[1] == 0.4, "{pair:?}");
            }
            let grown = sizes.iter().filter(|size| **size == 1.0).count();
            assert!(
                grown * 2 > sizes.len(),
                "most of a plant's life it is grown"
            );
        }
        assert_ne!(
            (0..40).map(|hash| youth(hash, 3)).collect::<Vec<_>>(),
            (0..40).map(|hash| youth(hash, 30)).collect::<Vec<_>>()
        );
        // On the island itself: a wood has trees of more than one size.
        let mesh = trees(&terrain, &palette, &climate);
        let (_, top) = kit::bounds(&mesh);
        assert!(top[1] > 0.0);
        // Winter turns the oaks brown and leaves the pines green.
        let mut winter = climate;
        winter.season = Season::Winter;
        let cold = trees(&terrain, &palette, &winter);
        let green = palette.get("leaf_dark").unwrap().linear();
        assert!(cold.colors.contains(&green), "pines keep their needles");
        assert_ne!(cold.colors, mesh.colors);
    }

    #[test]
    fn trees_grow_in_the_woods_and_keep_clear_of_towns() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        let mesh = trees(&terrain, &palette, &climate);
        faces_out(&mesh);
        assert!(mesh.triangles() > 1_000, "the woods are dense");
        assert_eq!(mesh, trees(&terrain, &palette, &climate));
        let mut autumn = climate;
        autumn.season = Season::Harvest;
        let turned = trees(&terrain, &palette, &autumn);
        assert_eq!(turned.positions, mesh.positions);
        assert_ne!(turned.colors, mesh.colors);
        for (town, site) in terrain.towns.iter().enumerate() {
            let [cx, _, cz] = tile_point(&terrain, site.tile);
            let close = mesh
                .positions
                .iter()
                .any(|p| (p[0] - cx).hypot(p[2] - cz) < 0.5);
            assert!(!close, "no tree on the plaza of town {town}");
        }
    }

    #[test]
    fn the_lots_of_a_town_follow_the_record_of_its_houses() {
        use DwellingState::{Empty, Ruin, Standing, Works};
        // One lot a house while there is room.
        let states = [Standing, Standing, Ruin, Works { stage: 2, of: 3 }, Empty];
        let (shown, lots) = lots_of(&states, 8);
        assert_eq!(shown, 5);
        assert_eq!(
            lots[..5],
            [
                Lot::Standing,
                Lot::Standing,
                Lot::Ruin,
                Lot::Works(2),
                Lot::Empty
            ]
        );
        // More houses than lots: each lot stands for several and shows the newest of them.
        let mut many = vec![Standing; 20];
        many[19] = Works { stage: 1, of: 3 };
        many[9] = Ruin;
        let (shown, lots) = lots_of(&many, 10);
        assert_eq!(shown, 10);
        assert_eq!(lots[9], Lot::Works(1));
        assert_eq!(lots[4], Lot::Ruin);
        assert!(lots[..4].iter().all(|lot| *lot == Lot::Standing));
        // A lot shows the house a fire took among those it stands for.
        let mut burnt = vec![Blow::None; 40];
        assert_eq!(seen_on(9, 10, 40, &burnt), 39);
        assert_eq!(seen_on(0, 10, 40, &[]), 3);
        burnt[37] = Blow::Burning;
        assert_eq!(seen_on(9, 10, 40, &burnt), 37);
        assert_eq!(seen_on(8, 10, 40, &burnt), 35);
        assert_eq!(lots_of(&[], 5).0, 0);
        assert!(lots_of(&vec![Standing; 500], 60).0 <= MAX_HOUSES);
        // Each state has its own model, and only a lived-in house has a hearth.
        let mut houses = Houses::default();
        houses.standing[0] = 5;
        houses.lots[0][..5].copy_from_slice(&lots_of(&states, 8).1[..5]);
        let kinds: Vec<Home> = (0..6).map(|n| houses.home(0, n)).collect();
        assert_eq!(kinds[2], Home::Ruin);
        assert_eq!(kinds[3], Home::Works(2));
        assert_eq!(kinds[4], Home::Empty);
        assert_eq!(kinds[5], Home::Ruin, "past the lots in use");
        assert!(houses.lived_in(0, 0) && !houses.lived_in(0, 2) && !houses.lived_in(0, 3));
        assert!(!houses.lived_in(0, 4) && !houses.lived_in(0, 5));
        for stage in 0..5 {
            let model = Home::Works(stage).model();
            assert!(kit::find(model).is_some(), "{model}");
            assert_eq!(Home::Works(stage).hearth(), None);
        }
        assert_ne!(Home::Works(1).model(), Home::Works(2).model());
        assert_ne!(Home::Works(2).model(), Home::Works(3).model());
        assert!(kit::find(Home::Empty.model()).is_some());
        assert_eq!(Home::Empty.hearth(), None);
        // A new world's houses all stand, as many lots as the town is drawn with.
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let game = world.campaign().unwrap();
        let read = Houses::of(world);
        for town in 0..world.town_count() {
            let homes = game.dwellings(town).iter().filter(|h| h.place == 0).count();
            assert!(read.standing[town] <= homes.max(1) && read.standing[town] <= MAX_HOUSES);
            assert_eq!(read.ruined[town], 0);
            if world.towns()[town].population > 0 {
                assert!(read.standing[town] > 0);
                assert!((0..read.standing[town]).all(|n| read.lived_in(town, n)));
            }
        }
        // The towns draw what the lots say: a ruin and a house in works change the mesh.
        let palette = Palette::load().unwrap();
        let terrain = game.terrain();
        let climate = Climate::of(world);
        let whole = towns(terrain, &palette, &climate, &read);
        let town = (0..MAX_TOWNS)
            .find(|&town| read.standing[town] > 2)
            .unwrap();
        let mut struck = read;
        struck.lots[town][read.standing[town] - 1] = Lot::Ruin;
        struck.lots[town][read.standing[town] - 2] = Lot::Works(1);
        assert_ne!(whole, towns(terrain, &palette, &climate, &struck));
        let smoking = hearths(terrain, &palette, &climate, &read).len();
        assert_eq!(
            hearths(terrain, &palette, &climate, &struck).len(),
            smoking - 2
        );
    }

    #[test]
    fn a_hamlet_is_drawn_on_its_own_tile_with_the_houses_it_has() {
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let palette = Palette::load().unwrap();
        let mut climate = Climate::of(world);
        let houses = Houses::of(world);
        // A new world has no hamlets and nothing cleared.
        assert!(houses.hamlets.iter().all(Option::is_none));
        assert!(climate.cleared.iter().all(|tile| *tile == 0));
        // The last settled town: its hamlet is the last thing the towns draw.
        let town = (0..MAX_TOWNS)
            .rev()
            .find(|&town| climate.settled[town])
            .unwrap();
        // A wooded tile of the island, away from every town, to found one on.
        let bare = trees(terrain, &palette, &climate);
        let tile = (0..terrain.tiles.len())
            .find(|&index| {
                terrain.tiles[index].biome == 8
                    && terrain.tiles[index].freshwater == Freshwater::None
                    && terrain
                        .towns
                        .iter()
                        .all(|site| hex_distance(index, site.tile, terrain.width) > 3)
            })
            .expect("the island has a forest");
        let mut founded = houses;
        founded.hamlets[0] = Some(Aldea {
            town,
            tile,
            shown: 3,
            lots: [Lot::Standing, Lot::Works(2), Lot::Ruin],
            left: [(AGRARIAN, 0); HOUSES_PER_TILE],
            blows: [Blow::None; HOUSES_PER_TILE],
        });
        climate.cleared[0] = tile as u32 + 1;
        assert!(climate.is_cleared(tile) && !climate.is_cleared(tile + 1));
        // Its houses are drawn, on its tile, and only the lived-in one smokes.
        let before = towns(terrain, &palette, &climate, &houses);
        let after = towns(terrain, &palette, &climate, &founded);
        assert!(after.positions.len() > before.positions.len());
        let centre = tile_point(terrain, tile);
        let lowest = (0..33 * 33)
            .map(|k| {
                let (dx, dz) = ((k % 33) as f32 * 0.05 - 0.8, (k / 33) as f32 * 0.05 - 0.8);
                crate::ground::level(terrain, centre[0] + dx, centre[2] + dz)
            })
            .fold(f32::MAX, f32::min);
        for p in &after.positions[before.positions.len()..] {
            assert!(
                (p[0] - centre[0]).hypot(p[2] - centre[2]) < 0.8,
                "a hamlet house off its tile"
            );
            // The land slopes now: a house stands level on a footing that reaches down into the
            // low side. Nothing of either goes deeper than the lowest ground of its lot.
            assert!(
                p[1] >= lowest - 0.012,
                "{} below the lowest ground of the lot",
                lowest - p[1]
            );
        }
        let smoke = hearths(terrain, &palette, &climate, &houses).len();
        assert_eq!(
            hearths(terrain, &palette, &climate, &founded).len(),
            smoke + 1
        );
        // The wood is felled where the hamlet stands, and the tile is nobody's field.
        let felled = trees(terrain, &palette, &climate);
        assert!(felled.positions.len() < bare.positions.len());
        assert_eq!(is_field(terrain, tile, &climate), None);
        // Each state of a hamlet house has its drawing; a hamlet never has a second storey.
        let aldea = founded.hamlets[0].unwrap();
        assert_eq!(aldea.home(0, 30), Some(Home::House));
        assert_eq!(aldea.home(0, HAMLET), Some(Home::Hut));
        assert_eq!(aldea.home(1, 30), Some(Home::Works(2)));
        assert_eq!(aldea.home(2, 30), Some(Home::Ruin));
        assert_eq!(aldea.home(3, 30), None);
        // A house left empty is drawn as it was left, and worse with the years; its fire is out.
        let mut left = founded;
        let with = |look, decay| Aldea {
            lots: [Lot::Standing, Lot::Works(2), Lot::Empty],
            left: [(AGRARIAN, 0), (AGRARIAN, 0), (look, decay)],
            ..aldea
        };
        let mut drawn = Vec::new();
        for (look, decay) in [(0, 1), (0, 4), (AGRARIAN, 1), (AGRARIAN, 4)] {
            left.hamlets[0] = Some(with(look, decay));
            drawn.push(towns(terrain, &palette, &climate, &left));
            assert_eq!(hearths(terrain, &palette, &climate, &left).len(), smoke + 1);
        }
        assert!((0..4).all(|a| (0..a).all(|b| drawn[a] != drawn[b])));
        assert!(aldea.lived_in(0) && !aldea.lived_in(1) && !aldea.lived_in(2));
        // A hamlet whose tile is off the map draws nothing rather than fail.
        let mut lost = houses;
        lost.hamlets[0] = Some(Aldea {
            tile: usize::MAX / 8,
            ..aldea
        });
        assert_eq!(towns(terrain, &palette, &climate, &lost), before);
        assert_eq!(hearths(terrain, &palette, &climate, &lost).len(), smoke);
    }

    #[test]
    fn homes_change_with_the_era() {
        // Seven eras, a look for each.
        let looks: Vec<u8> = (0..7).map(look_of).collect();
        assert_eq!(looks, [0, 1, 2, 3, 4, 5, 6]);
        assert_eq!(look_of(40), LOOKS - 1);
        assert_eq!(strata_sim::campaign::era_ids().len(), 7);
        let palette = Palette::load().unwrap();
        let mut seen = std::collections::BTreeSet::new();
        for look in 0..LOOKS {
            for kind in [Home::Hut, Home::House, Home::Townhouse] {
                let home = kind.in_look(look);
                let model = kit::find(home.model()).unwrap_or_else(|| panic!("{home:?}"));
                seen.insert(home.model());
                // Whatever the era, a home fits its lot: no wider than the first house.
                let mut mesh = kit::build(model, &palette).0;
                kit::centre(&mut mesh);
                let (low, high) = kit::bounds(&mesh);
                assert!(
                    high[0] - low[0] <= 0.3 && high[2] - low[2] <= 0.3,
                    "{home:?} is too big"
                );
                // A hearth, where there is one, is at the top of the home.
                if let Some(hearth) = home.hearth() {
                    assert!(
                        hearth[1] > high[1] * 0.8 && hearth[1] <= high[1] + 0.02,
                        "{home:?}"
                    );
                }
            }
            // The tall house of the old quarter stays taller than the house beside it.
            let tall = |kind: Home| {
                let mesh = kit::build(kit::find(kind.in_look(look).model()).unwrap(), &palette).0;
                kit::bounds(&mesh).1[1]
            };
            assert!(tall(Home::Townhouse) > tall(Home::House), "look {look}");
            // What is not a home keeps its drawing in every era.
            for kind in [Home::Ruin, Home::Empty, Home::Works(2)] {
                assert_eq!(kind.in_look(look), kind);
            }
        }
        assert_eq!(seen.len(), 15, "{seen:?}");
        assert_eq!(Home::Hut.in_look(0), Home::Hut);
        assert_eq!(Home::Hut.in_look(AGRARIAN), Home::Hut);
        assert_ne!(
            Home::Hut.in_look(2),
            Home::Hut,
            "nobody builds huts once there is brick"
        );
        // Coal smoke goes with brick and stops with what follows.
        assert!(Home::Brick.hearth().is_some() && Home::Tenement.hearth().is_some());
        for kind in [
            Home::Modern,
            Home::Block,
            Home::Glass,
            Home::GlassBlock,
            Home::Module,
            Home::ModuleStack,
            Home::Eco,
            Home::Tower,
        ] {
            assert_eq!(kind.hearth(), None);
        }
        // The towns draw the era they are in, and a new island is in the first.
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let climate = Climate::of(world);
        let old = Houses::of(world);
        assert_eq!(old.look, 0);
        let mut meshes = Vec::new();
        for look in 0..LOOKS {
            let houses = old.in_look(look);
            meshes.push(towns(terrain, &palette, &climate, &houses));
            let smoking = hearths(terrain, &palette, &climate, &houses).len();
            assert_eq!(smoking > 0, look < 3, "look {look}: {smoking} hearths");
        }
        assert!(meshes.windows(2).all(|pair| pair[0] != pair[1]));
    }
}
