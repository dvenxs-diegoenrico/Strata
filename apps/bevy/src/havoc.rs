//! Fire, lava and war on the island, as they happen: the flames over the houses a fire takes
//! and the smoke of what is left, the mouth that opens on the mountain, the levies that march
//! out, stand in line, close at each month's end when the simulation fights its round, and walk
//! home when it is over, and those who rise in a town against its watch. Everything is read
//! from the simulation (`blows`, its wars and its rebellions); only where on the land each
//! thing stands is worked out here. The houses themselves are drawn in `streets`, the ash and
//! the burnt fields in `relief`.
use std::collections::BTreeMap;

use bevy::prelude::*;
use strata_sim::campaign::{Campaign, War};
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::{hex_distance, Terrain};

use crate::blows::{self, Blow, Kind};
use crate::crisis::{self, Crises};
use crate::dressing::troupe::{Form, Pose, Stage, Stand, Troupe};
use crate::dressing::Coat;
use crate::kit::figures::Side;
use crate::kit::{self, forms, levies, motion, stages};
use crate::look::ToonMaterial;
use crate::march::{facing, Theatre};
use crate::palette::Palette;
use crate::scenery::{self, Aged, Point, Stock};
use crate::sim::{Sim, SimClock};
use crate::{wind, Shown};

/// How many days the lava runs after an eruption.
pub const RUNS: u32 = 28;
/// How many days a levy takes to reach the field, and to come home from it.
pub const MARCH: f32 = 12.0;
/// The simulation fights a round at each month's end: the lines close this many days into the
/// month, and fight until it is over.
const MONTH: f32 = 28.0;
const CLOSES: f32 = 22.0;
/// How far apart two lines stand while they wait, and when they fight.
const APART: f32 = 0.5;
const HAND_TO_HAND: f32 = 0.1;
/// The most fighters drawn on each side: a levy larger than this is this many.
const RANKS: usize = 14;

fn still(model: &'static str, moves: bool) -> Form {
    Form {
        model,
        coat: Coat::Grown,
        life: (stages::PARTS, 0),
        moves,
        // Drawn round the spot it marks.
        centred: false,
    }
}

/// How far over its floor the smoke of a burning house begins.
const PALL: f32 = 0.2;

fn stand(model: &'static str, at: Point, yaw: f32, scale: f32, beat: u32) -> Stand {
    Stand {
        form: still(model, true),
        at,
        yaw,
        scale,
        beat,
    }
}

/// The flames over every house that burns, and the smoke of every one that has just burnt.
pub fn fires(terrain: &Terrain, palette: &Palette, shown: &Shown) -> Vec<Stand> {
    let mut out = Vec::new();
    let houses = &shown.houses;
    let hamlets = houses.hamlets.iter().flatten().flat_map(|h| &h.blows);
    let mut blows = houses.blows.iter().flatten().chain(hamlets);
    if blows.all(|&blow| blow == Blow::None) {
        return out;
    }
    let mut stock = Stock::new(palette);
    for town in 0..MAX_TOWNS {
        let tiles = scenery::building_tiles(terrain, &shown.climate, town);
        for building in scenery::buildings(terrain, &shown.climate, &shown.houses, town, &tiles) {
            let model = match building.aged {
                Aged::Burning { .. } => "disaster_flames",
                Aged::Charred { smokes: true } => "disaster_smoulder",
                _ => continue,
            };
            let (floor, _) = building.floor(terrain, &mut stock);
            let (low, high) = kit::bounds(stock.get(building.model, "", &[]));
            // The flames are drawn for the first house: a taller one burns higher.
            let tall = if model == "disaster_flames" {
                ((high[1] - low[1]) / 0.25).clamp(0.8, 1.8)
            } else {
                1.0
            };
            let beat = out.len() as u32 * 5;
            if model == "disaster_flames" {
                // The flames stand as the house does, and their smoke goes with the wind.
                let [x, y, z] = floor;
                let size = building.size * tall;
                let top = [x, y + PALL * size, z];
                out.push(stand("disaster_pall", top, wind::plume(0), size, beat));
            }
            out.push(stand(
                model,
                floor,
                if model == "disaster_flames" {
                    building.yaw
                } else {
                    wind::plume(out.len())
                },
                building.size * tall,
                beat,
            ));
        }
    }
    out
}

/// What the volcano over a town is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mountain {
    /// The simulation has warned that it may wake, or that it will in a few days.
    Restless {
        urgent: bool,
    },
    Erupting,
    /// It has gone cold; its ash is still on the land.
    Cold,
}

/// The towns under a volcano that is awake, or that was not long ago.
pub fn mountains(campaign: &Campaign) -> Vec<(usize, Mountain)> {
    let struck = blows::struck(campaign, blows::TRACED);
    (0..campaign.town_count())
        .filter_map(|town| {
            let last = struck
                .iter()
                .find(|s| s.town == town && s.kind == Kind::Eruption);
            let state = match (last, campaign.volcano_watch(town)) {
                (Some(s), _) if campaign.day() < s.day + RUNS => Mountain::Erupting,
                (_, Some(watch)) => Mountain::Restless {
                    urgent: watch.urgent,
                },
                (Some(_), None) if blows::ash(campaign, town) > 0 => Mountain::Cold,
                _ => return None,
            };
            Some((town, state))
        })
        .collect()
}

/// Where a town's volcano opens: the highest ground of its land, away from any town.
pub fn mouth(terrain: &Terrain, town: usize) -> Option<usize> {
    let site = terrain.towns.get(town)?.tile;
    let wild = |tile: usize| {
        terrain.tiles[tile].elevation > terrain.sea_level
            && terrain
                .towns
                .iter()
                .all(|other| hex_distance(tile, other.tile, terrain.width) >= 3)
    };
    let highest = |own: bool| {
        (0..terrain.tiles.len())
            .filter(|&tile| !own || usize::from(terrain.tiles[tile].town) == town + 1)
            .filter(|&tile| hex_distance(tile, site, terrain.width) <= 9 && wild(tile))
            .max_by_key(|&tile| (terrain.tiles[tile].elevation, tile))
    };
    highest(true).or_else(|| highest(false))
}

/// The mouths of the volcanoes: smoke before, lava while they run, black rock after.
pub fn vents(terrain: &Terrain, mountains: &[(usize, Mountain)]) -> Vec<Stand> {
    let mut out = Vec::new();
    for &(town, state) in mountains {
        let Some(tile) = mouth(terrain, town) else {
            continue;
        };
        let at = crate::ground::settle(terrain, scenery::tile_point(terrain, tile));
        let home = scenery::tile_point(terrain, terrain.towns[town].tile);
        // Its lava runs down on the side of the town.
        let yaw = facing(at, home);
        let (rocks, rock) = match state {
            Mountain::Restless { urgent } => {
                let size = if urgent { 2.6 } else { 1.7 };
                out.push(stand("disaster_smoulder", at, wind::plume(0), size, 0));
                continue;
            }
            Mountain::Erupting => {
                out.push(stand("disaster_lava_vent", at, yaw, 2.5, 0));
                let top = [at[0], at[1] + 0.26, at[2]];
                out.push(stand("disaster_smoke", top, wind::plume(0), 2.6, 4));
                (7, "nature_lava_rock")
            }
            Mountain::Cold => {
                out.push(stand("disaster_cold_vent", at, yaw, 2.5, 0));
                (5, "nature_boulders")
            }
        };
        for n in 0..rocks {
            let turn = yaw + n as f32 * 2.4;
            let away = 0.46 + 0.09 * (n % 3) as f32;
            let spot = [at[0] + away * turn.cos(), 0.0, at[2] + away * turn.sin()];
            let spot = crate::ground::stand(terrain, spot);
            out.push(stand(rock, spot, turn, 1.3, n * 3));
        }
    }
    out
}

/// What a fighter is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Walks,
    Waits,
    Fights,
}

/// One of a levy, or of those who rise, at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fighter {
    pub side: Side,
    pub other: bool,
    pub at: Point,
    pub yaw: f32,
    pub doing: Doing,
    /// Whether they carry the town's banner.
    pub banner: bool,
}

/// A war as the view follows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Campaigning {
    pub since: f32,
    /// How many each side has sent, and how the era of each dresses them.
    pub strength: [usize; 2],
    pub looks: [u8; 2],
    /// How far along the way the lines meet.
    pub field: f32,
    /// The day it ended, if they are on their way home.
    pub over: Option<f32>,
}

/// A town's trades and stores stand on this many of its free tiles at most, the nearest ones.
const TRADES: usize = 12;

/// Every building of the island, and the ground its trades use, for the levies to keep clear of.
pub fn built(terrain: &Terrain, shown: &Shown) -> Vec<Point> {
    let mut out = Vec::new();
    for town in 0..terrain.towns.len() {
        let tiles = scenery::building_tiles(terrain, &shown.climate, town);
        let homes = scenery::buildings(terrain, &shown.climate, &shown.houses, town, &tiles);
        out.extend(homes.into_iter().map(|building| building.at));
        let trades = crate::yard::grounds(terrain, &shown.climate, &shown.houses, town);
        out.extend(
            trades
                .into_iter()
                .take(TRADES)
                .map(|t| scenery::tile_point(terrain, t)),
        );
    }
    out
}

/// How far the nearest building is from a place.
pub fn room(built: &[Point], at: Point) -> f32 {
    built
        .iter()
        .map(|house| (house[0] - at[0]).hypot(house[2] - at[2]))
        .fold(f32::MAX, f32::min)
}

/// How many a town sends: those the simulation calls up, four in a hundred of its adults.
pub fn levy(population: u32) -> usize {
    ((population as usize * 6 / 10) * 40 / 1_000).clamp(3, RANKS)
}

/// How far apart the lines are, and whether they fight, `age` days into the war.
fn closing(age: f32) -> (f32, bool, bool) {
    let day = age.max(0.0) % MONTH;
    let between = |t: f32| APART + (HAND_TO_HAND - APART) * t.clamp(0.0, 1.0);
    if age < MARCH {
        (APART, false, false)
    } else if day >= CLOSES {
        (
            between(day - CLOSES),
            day >= CLOSES + 1.0,
            day < CLOSES + 1.0,
        )
    } else if day < 1.0 && age >= MONTH {
        (between(1.0 - day), false, true)
    } else {
        (APART, false, false)
    }
}

/// Everyone in the field at `now`, a day and its hours.
pub fn fighters(theatre: &Theatre, war: &Campaigning, now: f32) -> Vec<Fighter> {
    let way = &theatre.way;
    let long = way.length();
    let mut out = Vec::new();
    let (gap, fights, shifts) = closing(war.over.unwrap_or(now).min(now) - war.since);
    // How much of the way out each side has done: all of it while they are in the field.
    let done = |side: usize| {
        // Over the sea, half of the time goes in the crossing.
        let ashore = |t: f32| {
            if side == 0 && theatre.sea.is_some() {
                2.0 * t - 1.0
            } else {
                t
            }
        };
        let went = (war.over.unwrap_or(now) - war.since) / MARCH;
        let back = war.over.map_or(1.0, |day| 1.0 - (now - day) / MARCH);
        ashore(went.min(back).clamp(0.0, 1.0)).max(0.0)
    };
    let (_, ahead) = way.at(war.field);
    for (side, count) in war.strength.into_iter().enumerate() {
        let done = done(side);
        if done <= 0.0 {
            continue;
        }
        // The attackers come from the start of the way, the defenders from its end.
        let sign = if side == 0 { 1.0 } else { -1.0 };
        let line = war.field - sign * gap / 2.0;
        let start = if side == 0 { 0.0 } else { long };
        let front = start + (line - start) * done;
        let formed = ((done - 0.88) / 0.12).clamp(0.0, 1.0);
        let files = count.div_ceil(2);
        for n in 0..count {
            // Two by two on the road, and two deep across it in the line.
            let (pair, second) = (n / 2, n % 2 == 1);
            let march = front - sign * pair as f32 * 0.115;
            // Nobody is seen inside the hall they leave; from the beach they are seen at once.
            let door = if side == 0 && theatre.sea.is_some() {
                0.0
            } else {
                0.32
            };
            let left_home = (march - start) * sign > door;
            if !left_home {
                continue;
            }
            let stand = front - if second { sign * 0.1 } else { 0.0 };
            let across = [
                if second { 0.042 } else { -0.042 },
                (pair as f32 - (files as f32 - 1.0) / 2.0) * 0.1 + if second { 0.045 } else { 0.0 },
            ];
            let far = march + (stand - march) * formed;
            let aside = across[0] + (across[1] - across[0]) * formed;
            let (on, along) = way.at(far);
            // In the line everyone faces the same way.
            let yaw = if formed >= 1.0 { ahead } else { along };
            let (s, c) = yaw.sin_cos();
            let at = [on[0] + aside * c, on[1], on[2] + aside * s];
            let home = war.over.is_some();
            let turned = (side == 1) != home;
            out.push(Fighter {
                side: if side == 0 {
                    Side::Marching
                } else {
                    Side::Defending
                },
                other: (pair + n) % 2 == 1,
                at,
                yaw: if turned {
                    yaw + std::f32::consts::PI
                } else {
                    yaw
                },
                doing: if home || done < 1.0 || shifts {
                    Doing::Walks
                } else if fights {
                    Doing::Fights
                } else {
                    Doing::Waits
                },
                banner: n == 0,
            });
        }
    }
    out
}

/// The boats of a levy that goes over the sea: where they are, which way they point, how many.
pub fn boats(theatre: &Theatre, war: &Campaigning, now: f32) -> Vec<(Point, f32)> {
    let Some((from, to)) = theatre.sea else {
        return Vec::new();
    };
    let went = (war.over.unwrap_or(now) - war.since) / MARCH;
    let back = war.over.map_or(1.0, |day| 1.0 - (now - day) / MARCH);
    let done = went.min(back).clamp(0.0, 1.0);
    if war.over.is_some() && done <= 0.0 {
        return Vec::new();
    }
    let (at, yaw) = crate::life::ship_at(from, to, done * 2.0);
    let yaw = if war.over.is_some() {
        yaw + std::f32::consts::PI
    } else {
        yaw
    };
    let (s, c) = yaw.sin_cos();
    (0..war.strength[0].div_ceil(5))
        .map(|n| {
            let (behind, aside) = (0.34 * (n / 2) as f32, if n % 2 == 0 { 0.0 } else { 0.24 });
            let spot = [
                at[0] - behind * c - aside * s,
                at[1] - 0.01,
                at[2] - behind * s + aside * c,
            ];
            (spot, yaw)
        })
        .collect()
}

/// Those who have risen, before their barricade, and the town's watch across from them. The
/// better of it, each month, is the simulation's: that side has more on the street.
pub fn rising(barricade: Point, hall: Point, momentum: i32, age: f32) -> Vec<Fighter> {
    let (_, fights, shifts) = closing(age.max(MARCH));
    let yaw = facing(barricade, hall);
    let (s, c) = yaw.sin_cos();
    // From the barricade: this far toward the hall, and this far aside.
    let place = |toward: f32, aside: f32| {
        [
            barricade[0] - s * toward + aside * c,
            barricade[1],
            barricade[2] + c * toward + aside * s,
        ]
    };
    let lean = (momentum / 60).clamp(-3, 3);
    let counts = [(7 + lean) as usize, (6 - lean) as usize];
    let watch = if fights {
        0.24
    } else if shifts {
        0.32
    } else {
        0.4
    };
    let mut out = Vec::new();
    for (side, count) in counts.into_iter().enumerate() {
        let files = count.div_ceil(2);
        for n in 0..count {
            let (pair, second) = (n / 2, n % 2 == 1);
            let aside = (pair as f32 - (files as f32 - 1.0) / 2.0) * 0.095
                + if second { 0.045 } else { 0.0 };
            let deep = if second { 0.09 } else { 0.0 };
            let (toward, yaw) = if side == 0 {
                (0.155 - deep * 0.6, yaw)
            } else {
                (watch + deep, yaw + std::f32::consts::PI)
            };
            out.push(Fighter {
                side: if side == 0 {
                    Side::Risen
                } else {
                    Side::Defending
                },
                other: (pair + n) % 2 == 1,
                at: place(toward, aside),
                yaw,
                doing: if fights { Doing::Fights } else { Doing::Waits },
                banner: false,
            });
        }
    }
    out
}

/// What the player sees of a fighter: the figure, and the banner beside whoever carries it.
fn set_down(terrain: &Terrain, fighter: &Fighter, look: u8, n: usize) -> Vec<Stand> {
    let at = crate::ground::stand(terrain, fighter.at);
    let model = levies::id(look, fighter.side, fighter.other);
    // Nobody strikes on the same beat; on the road they keep step.
    let beat = match fighter.doing {
        Doing::Walks => motion::WALKING,
        Doing::Waits => WAITS,
        Doing::Fights => (n as u32 * 5) % motion::STEPS,
    };
    let mut out = vec![stand(model, at, fighter.yaw, 1.0, beat)];
    if fighter.banner {
        let (s, c) = fighter.yaw.sin_cos();
        let beside = [at[0] - 0.034 * c, at[1], at[2] - 0.034 * s];
        out.push(stand("tool_banner", beside, fighter.yaw, 1.15, 0));
    }
    out
}

/// A beat past the end of the loop: a thing that waits keeps its first drawing.
const WAITS: u32 = 1 << 20;

/// The drawing of its loop a thing shows.
fn drawing(step: u32, beat: u32) -> u32 {
    if beat == WAITS {
        0
    } else {
        ((step + (beat & !motion::WALKING)) % motion::STEPS) | (beat & motion::WALKING)
    }
}

/// Marks everything this module shows.
#[derive(Component, Clone)]
pub struct Havoc;

pub struct HavocPlugin;

impl Plugin for HavocPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_havoc);
    }
}

type Pair = (usize, usize);

#[derive(Default)]
struct Kept {
    moment: Option<(u32, u32, u32)>,
    island: Option<u32>,
    day: Option<u32>,
    /// What the fires and the vents on show were set down from.
    key: Option<(Shown, Vec<(usize, Mountain)>)>,
    burning: Troupe,
    fighting: Troupe,
    /// Where the houses stand, with the month they were looked up in.
    built: Option<(u32, Vec<Point>)>,
    /// The way between two towns at war, worked out once.
    theatres: BTreeMap<Pair, Option<Theatre>>,
    /// The wars as last seen, with those whose levies are on their way home.
    wars: BTreeMap<Pair, Campaigning>,
}

/// Follows the wars of the simulation: new ones begin, the lines move with the better of it,
/// and those that are over send their levies home.
fn follow(kept: &mut Kept, world: &World, campaign: &Campaign, shown: &Shown, now: f32) {
    let terrain = campaign.terrain();
    let live: BTreeMap<Pair, &War> = campaign
        .wars()
        .iter()
        .map(|war| ((war.attacker, war.defender), war))
        .collect();
    // Towns grow slowly: where the houses stand is looked up again each month of a war.
    let month = campaign.day() / 28;
    if live.is_empty() {
        kept.built = None;
    } else if kept.built.as_ref().is_none_or(|(of, _)| *of != month) {
        kept.built = Some((month, built(terrain, shown)));
    }
    let built = kept.built.take();
    let houses = built.as_ref().map_or(&[][..], |(_, houses)| houses);
    for (pair, war) in &live {
        let theatre = kept
            .theatres
            .entry(*pair)
            .or_insert_with(|| Theatre::between(terrain, pair.0, pair.1));
        let Some(theatre) = theatre else {
            continue;
        };
        let field = theatre.field(war.momentum as i32, |at| room(houses, at));
        let since = war.since_day as f32;
        let seen = kept.wars.get(pair).filter(|seen| seen.since == since);
        // The lines give ground little by little, not in a jump at the month's end.
        let field = seen.map_or(field, |seen| {
            seen.field + (field - seen.field).clamp(-0.03, 0.03)
        });
        let people = [pair.0, pair.1].map(|town| world.towns()[town].population);
        kept.wars.insert(
            *pair,
            Campaigning {
                since,
                strength: people.map(levy),
                looks: [pair.0, pair.1].map(|town| shown.houses.land[town]),
                field,
                over: None,
            },
        );
    }
    kept.built = built;
    kept.wars.retain(|pair, war| {
        if !live.contains_key(pair) {
            let over = *war.over.get_or_insert(now);
            return (0.0..MARCH).contains(&(now - over));
        }
        true
    });
}

fn show_havoc(
    mut stage: Stage,
    sim: Res<Sim>,
    clock: Option<Res<SimClock>>,
    shown: Option<Res<Shown>>,
    mut kept: Local<Kept>,
) {
    let world = sim.world();
    let (Some(campaign), Some(shown), true) = (world.campaign(), shown, stage.paints.is_some())
    else {
        return;
    };
    let kept = &mut *kept;
    kept.burning.work(&mut stage);
    kept.fighting.work(&mut stage);
    let step = motion::step_at(stage.time.elapsed_secs());
    let moment = (sim.generation(), campaign.day(), step);
    if kept.moment.replace(moment) == Some(moment) {
        return;
    }
    if kept.island.replace(sim.generation()) != Some(sim.generation()) {
        kept.theatres.clear();
        kept.wars.clear();
        kept.key = None;
    }
    let terrain = campaign.terrain();
    let season = shown.climate.season;
    let lit = |palette: &Palette| {
        let cool = palette.get("muted_blue").unwrap_or(palette.ink);
        ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow()
    };

    // The mountains are looked at once a day.
    let awake = match &kept.key {
        Some((_, awake)) if kept.day == Some(campaign.day()) => awake.clone(),
        _ => mountains(campaign),
    };
    kept.day = Some(campaign.day());
    let key = (*shown, awake);
    if kept.key.as_ref() != Some(&key) {
        let mut stands = stage
            .paints
            .as_ref()
            .map_or_else(Vec::new, |paints| fires(terrain, &paints.0, &shown));
        stands.extend(vents(terrain, &key.1));
        kept.burning.dye(&mut stage, season, lit);
        if !(stands.is_empty() && kept.burning.is_empty()) {
            kept.burning.set(&mut stage, stands);
        }
        kept.key = Some(key);
    }
    let pose = |_: usize, stand: &Stand| Pose {
        step: drawing(step, stand.beat),
        at: stand.at,
        yaw: stand.yaw,
    };
    kept.burning.draw(&mut stage, &Havoc, pose);

    // (The same part of the day the travellers on the roads go by.)
    let hours = crate::journeys::moment(0, clock.as_deref());
    let now = campaign.day() as f32 + hours;
    follow(kept, world, campaign, &shown, now);
    let mut stands = Vec::new();
    for (pair, war) in &kept.wars {
        let Some(Some(theatre)) = kept.theatres.get(pair) else {
            continue;
        };
        for (n, fighter) in fighters(theatre, war, now).iter().enumerate() {
            let look = war.looks[usize::from(fighter.side == Side::Defending)];
            stands.extend(set_down(terrain, fighter, look, n));
        }
        let boat = forms::in_look("prop_fishing_boat", war.looks[0]);
        for (at, yaw) in boats(theatre, war, now) {
            stands.push(Stand {
                form: Form {
                    centred: true,
                    ..still(boat, true)
                },
                ..stand(boat, at, yaw, crate::life::SHIP, 0)
            });
        }
    }
    let risen = (0..campaign.town_count())
        .filter_map(|town| campaign.rebellion(town).map(|rising| (town, rising)));
    for (town, war) in risen {
        let signs = Crises::of(world).0[town];
        let place = crisis::barricade(terrain, &shown.climate, &shown.houses, signs, town);
        let Some(barricade) = place else {
            continue;
        };
        let hall = scenery::tile_point(terrain, terrain.towns[town].tile);
        let look = shown.houses.land[town];
        let crowd = rising(
            barricade,
            hall,
            war.momentum as i32,
            now - war.since_day as f32,
        );
        for (n, fighter) in crowd.iter().enumerate() {
            stands.extend(set_down(terrain, fighter, look, n));
        }
    }
    if stands.is_empty() && kept.fighting.is_empty() {
        return;
    }
    kept.fighting.dye(&mut stage, season, lit);
    kept.fighting.set(&mut stage, stands);
    kept.fighting.draw(&mut stage, &Havoc, pose);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::until::Until;

    fn terrain() -> Terrain {
        Terrain::watersheds(42)
    }

    fn war(over: Option<f32>) -> Campaigning {
        Campaigning {
            since: 100.0,
            strength: [10, 7],
            looks: [1, 1],
            field: 2.0,
            over,
        }
    }

    fn theatre(terrain: &Terrain) -> Theatre {
        Theatre::between(terrain, 0, 1).expect("the first two towns reach each other")
    }

    fn count(crowd: &[Fighter], side: Side) -> usize {
        crowd.iter().filter(|f| f.side == side).count()
    }

    #[test]
    fn a_calm_island_shows_no_fire_no_lava_and_no_levies() {
        let sim = Sim::new(42);
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        assert!(mountains(campaign).is_empty());
        assert!(vents(campaign.terrain(), &[]).is_empty());
        let shown = Shown::of(world);
        let palette = Palette::load().unwrap();
        assert!(fires(campaign.terrain(), &palette, &shown).is_empty());
    }

    #[test]
    fn levies_march_out_close_at_the_months_end_and_walk_home() {
        let terrain = terrain();
        let theatre = theatre(&terrain);
        let mut war = war(None);
        war.field = theatre.field(0, |_| f32::MAX);
        assert!(
            fighters(&theatre, &war, 100.0).is_empty(),
            "nobody has left"
        );
        let on_the_way = fighters(&theatre, &war, 106.0);
        assert!(!on_the_way.is_empty());
        assert!(on_the_way.iter().all(|f| f.doing == Doing::Walks));
        // In the field, everyone the war called up, waiting; then fighting, much closer.
        let waits = fighters(&theatre, &war, 115.0);
        assert_eq!(count(&waits, Side::Marching), 10);
        assert_eq!(count(&waits, Side::Defending), 7);
        assert!(waits.iter().all(|f| f.doing == Doing::Waits));
        let fights = fighters(&theatre, &war, 125.0);
        assert!(fights.iter().all(|f| f.doing == Doing::Fights));
        let gap = |crowd: &[Fighter]| {
            let of = |side| crowd.iter().filter(move |f| f.side == side);
            of(Side::Marching)
                .flat_map(|a| {
                    of(Side::Defending).map(move |b| (a.at[0] - b.at[0]).hypot(a.at[2] - b.at[2]))
                })
                .fold(f32::MAX, f32::min)
        };
        assert!(gap(&fights) < 0.5 * gap(&waits));
        assert!(gap(&fights) > 0.05, "they stand in one another");
        // One banner on each side.
        assert_eq!(fights.iter().filter(|f| f.banner).count(), 2);
        war.over = Some(140.0);
        let back = fighters(&theatre, &war, 146.0);
        assert!(!back.is_empty() && back.iter().all(|f| f.doing == Doing::Walks));
        assert!(fighters(&theatre, &war, 140.0 + MARCH).is_empty());
    }

    #[test]
    fn nobody_leaps_from_one_moment_to_the_next() {
        let terrain = terrain();
        let theatre = theatre(&terrain);
        let mut war = war(None);
        war.field = theatre.field(0, |_| f32::MAX);
        // An hour of the island at a time, through the march and two rounds; a day of marching
        // is at most a twelfth of the way.
        let stride = theatre.way.length() / MARCH / 24.0 + 0.05;
        let mut last = fighters(&theatre, &war, 100.0);
        for hour in 1..(60 * 24) {
            let now = fighters(&theatre, &war, 100.0 + hour as f32 / 24.0);
            if now.len() == last.len() {
                for (a, b) in last.iter().zip(&now) {
                    let step = (a.at[0] - b.at[0]).hypot(a.at[2] - b.at[2]);
                    assert!(step < stride, "{step} in an hour, at hour {hour}");
                }
            }
            last = now;
        }
    }

    #[test]
    fn those_who_rise_face_the_watch_and_the_better_side_has_more() {
        let (barricade, hall) = ([0.0, 0.2, 0.0], [0.0, 0.2, 2.0]);
        let crowd = |momentum| rising(barricade, hall, momentum, 3.0);
        let sides = |crowd: &[Fighter]| {
            (
                count(crowd, Side::Risen) as i32,
                count(crowd, Side::Defending) as i32,
            )
        };
        assert_eq!(sides(&crowd(0)), (7, 6));
        assert_eq!(sides(&crowd(250)), (10, 3));
        assert_eq!(sides(&crowd(-250)), (4, 9));
        for fighter in crowd(0) {
            // The risen stand before the barricade looking to the hall, the watch across.
            let ahead = fighter.yaw.cos();
            match fighter.side {
                Side::Risen => assert!(ahead > 0.9 && fighter.at[2] < 0.2),
                _ => assert!(ahead < -0.9 && fighter.at[2] > 0.2),
            }
        }
        let fights = rising(barricade, hall, 0, 26.0);
        assert!(fights.iter().all(|f| f.doing == Doing::Fights));
    }

    #[test]
    fn a_levy_is_as_large_as_the_town_can_send() {
        assert_eq!(levy(0), 3);
        assert_eq!(levy(250), 6);
        assert_eq!(levy(100_000), RANKS);
    }

    #[test]
    fn a_volcano_opens_on_the_heights_away_from_every_town() {
        for seed in [7, 42] {
            let terrain = Terrain::watersheds(seed);
            for town in 0..terrain.towns.len() {
                let tile = mouth(&terrain, town).expect("some height near every town");
                for other in &terrain.towns {
                    assert!(hex_distance(tile, other.tile, terrain.width) >= 3);
                }
                let count = |state| vents(&terrain, &[(town, state)]).len();
                assert_eq!(count(Mountain::Restless { urgent: true }), 1);
                assert!(count(Mountain::Erupting) > count(Mountain::Cold));
            }
        }
    }

    #[test]
    fn nobody_builds_where_the_volcano_opens() {
        for seed in 0..12 {
            let sim = Sim::new(seed);
            let terrain = sim.world().campaign().unwrap().terrain();
            let climate = crate::seasons::Climate::of(sim.world());
            for town in 0..terrain.towns.len() {
                let ground = scenery::building_tiles(terrain, &climate, town);
                let tile = mouth(terrain, town).unwrap();
                assert!(!ground.contains(&tile), "seed {seed}, town {town}");
            }
        }
    }

    #[test]
    fn a_house_on_fire_has_flames_and_then_smoke() {
        let mut sim = Sim::new(42);
        let palette = Palette::load().unwrap();
        let seen = |sim: &Sim| {
            let campaign = sim.world().campaign().unwrap();
            let stands = fires(campaign.terrain(), &palette, &Shown::of(sim.world()));
            let of = |id| {
                let burnt = stands.iter().filter(|s| s.form.model == id);
                burnt.map(|s| s.at).collect::<Vec<_>>()
            };
            (of("disaster_flames"), of("disaster_smoulder"))
        };
        assert!(
            Until::Fire.wait(&mut sim).is_some(),
            "a century with no fire"
        );
        let (burning, _) = seen(&sim);
        assert!(!burning.is_empty());
        sim.skip_days(blows::BURNS);
        let (flames, smoke) = seen(&sim);
        // Another house may have caught fire since.
        let still = burning.iter().any(|at| flames.contains(at));
        assert!(!still, "a fire does not burn for ever");
        let left = Shown::of(sim.world()).houses;
        let marked = left
            .blows
            .iter()
            .flatten()
            .any(|&blow| blow != blows::Blow::None);
        assert!(
            !smoke.is_empty() || marked,
            "what it left can still be seen"
        );
    }
}
