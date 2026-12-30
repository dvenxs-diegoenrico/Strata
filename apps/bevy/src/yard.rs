//! What a town's work builds, shown on the island with models of the kit. The view reads facts
//! the simulation already has and that the 3D never showed: the works a founder orders (a farm
//! or a fishery, a building site until its day comes), the trades a town has masters of (a
//! market, a smithy, a chapel), the guard it pays (a watchtower) and the grain it has put by (a
//! granary and its sacks, which come and go with the store). Nothing here writes to the world.
use bevy::prelude::*;
use strata_sim::campaign::{track_count, track_name, WorkKind, WorkshopKind};
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::Terrain;

use crate::dressing::troupe::{matte, Form, Pose, Stage, Stand, Troupe};
use crate::dressing::{Coat, Moment};
use crate::ground::found;
use crate::kit::forms::AGRARIAN;
use crate::kit::stages;
use crate::kit::{self, motion};
use crate::library::{Cast, Copy};
use crate::pack::pack;
use crate::palette::Palette;
use crate::relief::{scatter, ReliefMesh};
use crate::renewal::{self, Eras, Turn};
use crate::scenery::{self, Houses, Point, Stock, HOUSES_PER_TILE};
use crate::seasons::Climate;
use crate::sim::Sim;
use std::collections::BTreeMap;

/// Techniques of the discovery layer that raise a building. A town holds a technique only while
/// its knowledge stays over the threshold, so these can be lost again.
pub const WATERMILL: &str = "agriculture.watermill";
pub const SCHOOLS: &str = "letters.schools";
pub const CHARTS: &str = "trade.charts";
/// A town has a library while it holds any of these (`data/world/letters.json`): an archive, or
/// paper or printing to fill shelves with. The same rule as the living day's plan
/// (`docs/superpowers/specs/2026-12-29-living-day-design.md`): keep the two alike.
pub const LIBRARY: [&str; 3] = ["letters.archive", "letters.paper", "letters.printing"];

/// Working buildings with something that moves, redrawn at every step of the loop.
pub const MOVING: [&str; 14] = [
    "building_library",
    "building_bakery",
    "building_brewery",
    "building_mill",
    "building_workshop",
    "works_press",
    "works_factory",
    "works_power",
    "works_mast",
    "works_computing",
    "works_relay",
    "works_warehouse",
    "works_plant",
    "works_observatory",
];

/// The technique that raises each building of knowledge, and the building, in the order the
/// discovery layer reaches them. A town has the building while it holds the technique: lost
/// knowledge takes its building with it.
pub const WORKS: [(&str, &str); 14] = [
    ("trade.bookkeeping", "works_counting_house"),
    ("letters.written_law", "works_court"),
    ("letters.printing", "works_press"),
    ("craft.steam_engine", "works_factory"),
    ("trade.banking", "works_bank"),
    ("craft.electricity", "works_power"),
    ("letters.broadcast", "works_mast"),
    ("agriculture.fertilizer", "works_silos"),
    ("craft.computing", "works_computing"),
    ("letters.networks", "works_relay"),
    ("trade.global_markets", "works_warehouse"),
    ("craft.automation", "works_plant"),
    ("agriculture.biotech", "works_greenhouse"),
    ("letters.synthesis", "works_observatory"),
];

/// Whether a town with these techniques has a library: the one place to change when the living
/// day gives the rule as a function of its own.
pub fn has_library(held: &[&str]) -> bool {
    LIBRARY.iter().any(|kept| held.contains(kept))
}

/// From this rank up a person is a master of their trade, and the trade has a building.
pub const MASTER: u8 = 3;
/// Days of grain a town must have put by before it raises a granary.
pub const GRANARY_DAYS: u64 = 56;
/// Every this many days of grain is one more pile of sacks beside the granary, up to `MAX_SACKS`.
pub const DAYS_PER_PILE: u64 = 84;
pub const MAX_SACKS: u8 = 4;
/// House spots left free at the edge of town for the signs of a crisis (`crisis`).
const CRISIS_SPOTS: usize = 5;

/// What one town's work has built.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Yard {
    pub market: bool,
    pub workshop: bool,
    pub chapel: bool,
    pub watchtower: bool,
    pub granary: bool,
    /// Piles of sacks beside the granary.
    pub sacks: u8,
    /// The town holds the watermill technique.
    pub mill: bool,
    /// The town holds the schools technique.
    pub school: bool,
    /// The town keeps books (`LIBRARY`).
    pub library: bool,
    /// The town holds navigation charts: a lighthouse on its coast, if it has one.
    pub lighthouse: bool,
    /// Which buildings of `WORKS` the town's techniques have raised, a bit each.
    pub works: u16,
    /// The town keeps an oven that sells bread, and a brewery (the `goods` rules).
    pub bakery: bool,
    pub brewery: bool,
    /// Its mill, its oven or its brewery has nobody at work: no sail turns and nothing smokes.
    pub still: [bool; 3],
    /// Buildings whose keeper is away today, a bit each of `openings::KEPT`: nothing smokes in
    /// them and no sail turns.
    pub shut: u16,
    /// How far up its mill, its oven and its brewery are (`stages::PARTS` when they stand), where
    /// the simulation raises them day by day.
    pub raised: Option<[u8; 3]>,
}

/// The models of the three workshops of the `goods` rules, in the order of their kinds.
const SHOPS: [&str; 3] = ["building_mill", "building_bakery", "building_brewery"];

impl Yard {
    pub const FULL: Yard = Yard {
        market: true,
        workshop: true,
        chapel: true,
        watchtower: true,
        granary: true,
        sacks: MAX_SACKS,
        mill: true,
        school: true,
        library: true,
        lighthouse: true,
        works: (1 << WORKS.len()) - 1,
        bakery: true,
        brewery: true,
        still: [false; 3],
        shut: 0,
        raised: None,
    };

    /// The buildings of this yard, in the order they take their ground. The lighthouse is not
    /// among them: it stands on the coast (`shore`).
    pub fn models(self) -> Vec<&'static str> {
        [
            (self.market, "building_market"),
            (self.workshop, "building_workshop"),
            (self.chapel, "building_chapel"),
            (self.granary, "building_granary"),
            (self.watchtower, "building_watchtower"),
            (self.mill, "building_mill"),
            (self.school, "building_school"),
            (self.library, "building_library"),
            (self.bakery, "building_bakery"),
            (self.brewery, "building_brewery"),
        ]
        .into_iter()
        .chain(
            WORKS
                .iter()
                .enumerate()
                .map(|(bit, (_, model))| (self.works & (1 << bit) != 0, *model)),
        )
        .filter_map(|(on, id)| on.then_some(id))
        .collect()
    }

    /// Whether a building that works somebody's days has nobody in it today.
    fn is_still(self, id: &str) -> bool {
        let shut = crate::openings::KEPT
            .iter()
            .position(|kept| *kept == id)
            .is_some_and(|bit| self.shut & (1 << bit) != 0);
        shut || (0..3).any(|kind| SHOPS[kind] == id && self.still[kind])
    }

    /// How far up a workshop is by the simulation's own account of its building site.
    fn raised(self, id: &str) -> Option<u8> {
        let kind = SHOPS.iter().position(|shop| *shop == id)?;
        self.raised.map(|parts| parts[kind])
    }
}

/// The buildings of knowledge a town with these techniques has, as bits of `WORKS`.
pub fn works_of(held: &[&str]) -> u16 {
    WORKS
        .iter()
        .enumerate()
        .filter(|(_, (technique, _))| held.contains(technique))
        .fold(0, |bits, (bit, _)| bits | (1 << bit))
}

/// A granary and its piles of sacks for a store that would last `days`.
pub fn stores(days: u64) -> (bool, u8) {
    if days < GRANARY_DAYS {
        return (false, 0);
    }
    (true, (days / DAYS_PER_PILE).min(u64::from(MAX_SACKS)) as u8)
}

/// How far a work has got on `day`, when it will be ready on `ready_day` and takes `days` to
/// raise: the first third is foundations (0), the second the frame (1), the last the roof (2).
pub fn stage(day: u32, ready_day: u32, days: u32) -> u8 {
    let days = days.max(1);
    let left = ready_day.saturating_sub(day).min(days);
    (((days - left) * 3 / days) as u8).min(2)
}

/// One of the works a founder orders, as the view shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Site {
    pub tile: usize,
    pub fishery: bool,
    /// False while the work is still being raised.
    pub built: bool,
    /// How far the building has got while it is raised: 0 the plot, 1 the walls, 2 the roof.
    pub stage: u8,
    /// How weathered it is once it stands (`stages::wear_of` its years).
    pub wear: u8,
    /// How it stands in the change of eras.
    pub turn: Turn,
}

impl Site {
    /// The building this work is, going up or standing: a farm or a fishing hut.
    pub fn model(self) -> &'static str {
        if self.fishery {
            "building_fishing_hut"
        } else {
            "building_farm"
        }
    }

    /// The time of its life it is drawn at (`stages`): the plot staked out, the walls part
    /// way up, the roof going on, and then standing with its years on it.
    pub fn life(self) -> (u8, u8) {
        if self.built {
            (self.turn.part, self.wear)
        } else {
            ([0, 3, 6][usize::from(self.stage.min(2))], 0)
        }
    }
}

/// Everything the island's work has built.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Yards {
    pub towns: [Yard; MAX_TOWNS],
    pub sites: Vec<Site>,
    /// The time of life of the buildings that are not simply finished and new: how far up
    /// (`stages::PARTS` when it stands) and how weathered, by town and model (`Seen::note`).
    pub life: BTreeMap<(usize, &'static str), (u8, u8)>,
    /// The look each building has got to in the change of eras (`Seen::note`); one that is not
    /// here is in the island's own.
    pub looks: BTreeMap<(usize, &'static str), u8>,
}

/// What the view remembers of a town's working buildings: the day it first saw each one.
/// The simulation says that a town has a market, not since when, so the view keeps the day
/// itself: from it the building goes up over a season and then gathers its years.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Seen {
    /// The day each building appeared; `None` for one that was already there when the view
    /// first looked (a loaded game, the founding), which counts from the island's first day.
    first: BTreeMap<(usize, &'static str), Option<u32>>,
    last_day: Option<u32>,
}

impl Seen {
    /// Takes note of what stands on `day` and writes each building's time of life in `yards`.
    pub fn note(&mut self, yards: &mut Yards, day: u32, eras: &Eras) {
        // A day earlier than the last one seen is another game: nothing is remembered of it.
        let fresh = self.last_day.is_none_or(|last| day < last);
        if fresh {
            self.first.clear();
        }
        self.last_day = Some(day);
        let mut present = std::collections::BTreeSet::new();
        for (town, yard) in yards.towns.iter().enumerate() {
            let light = yard.lighthouse.then_some("building_lighthouse");
            for id in yard.models().into_iter().chain(light) {
                present.insert((town, id));
                let since =
                    *self
                        .first
                        .entry((town, id))
                        .or_insert(if fresh { None } else { Some(day) });
                // What changes with the era is rebuilt in its turn and is as old as that at
                // most; an old chapel is as old as it is.
                let turn = if kit::forms::is_timeless(id) {
                    Turn::default()
                } else {
                    let turn = eras.turn(day, renewal::works(town, id), since);
                    yards.looks.insert((town, id), turn.look);
                    turn
                };
                let (part, wear) = match since {
                    None => (stages::PARTS, scenery::years_worn(day, turn.since)),
                    Some(since) => {
                        let days = day.saturating_sub(since);
                        let part = stages::part_of(days);
                        let stood = (since + stages::RAISE_DAYS).max(turn.since);
                        (part, scenery::years_worn(day, stood))
                    }
                };
                // A workshop goes up as its crew works, not in a season of its own.
                let part = yard.raised(id).unwrap_or(part);
                let life = (part.min(turn.part), wear);
                if life != (stages::PARTS, 0) {
                    yards.life.insert((town, id), life);
                }
            }
        }
        // What a town has lost is forgotten: if it comes back it is built again.
        self.first.retain(|key, _| present.contains(key));
    }
}

fn track(name: &str) -> Option<u8> {
    (0..track_count())
        .find(|&track| track_name(track) == name)
        .map(|track| track as u8)
}

impl Yards {
    pub fn of(world: &World) -> Self {
        let mut yards = Self::default();
        let Some(campaign) = world.campaign() else {
            return yards;
        };
        let (trade, craft, faith) = (track("Comercio"), track("Artesanía"), track("Fe"));
        for (id, person) in world.people() {
            if person.died.is_some() || person.town >= MAX_TOWNS {
                continue;
            }
            let Some(job) = campaign.job(id).filter(|job| job.rank >= MASTER) else {
                continue;
            };
            let yard = &mut yards.towns[person.town];
            yard.market |= Some(job.track) == trade;
            yard.workshop |= Some(job.track) == craft;
            yard.chapel |= Some(job.track) == faith;
        }
        let month = campaign.economy_series().last();
        for (town, yard) in yards.towns.iter_mut().enumerate() {
            if world
                .towns()
                .get(town)
                .is_none_or(|state| state.population == 0)
            {
                *yard = Yard::default();
                continue;
            }
            yard.watchtower = campaign.watch_level(town) > 0;
            let held = campaign.techniques(town);
            yard.mill = held.contains(&WATERMILL);
            if campaign.goods_enabled() {
                // Knowing how is not having one: here the town has to build it and work it.
                let site = |kind| campaign.raising_shop(town, kind);
                let has = |kind| {
                    let shops = campaign.workshops(town);
                    shops.iter().any(|s| s.kind == kind) || site(kind).is_some()
                };
                yard.raised = Some(WorkshopKind::ALL.map(|kind| {
                    site(kind).map_or(stages::PARTS, |site| crate::seats::pantry::part(&site))
                }));
                [yard.mill, yard.bakery, yard.brewery] = WorkshopKind::ALL.map(has);
                yard.still = WorkshopKind::ALL.map(|kind| !campaign.shop_works(town, kind));
            }
            yard.school = held.contains(&SCHOOLS);
            yard.library = has_library(&held);
            yard.lighthouse = held.contains(&CHARTS);
            yard.works = works_of(&held);
            if let Some(month) = month {
                (yard.granary, yard.sacks) = stores(month.reserve_days(town));
            }
        }
        let eras = Eras::of(campaign);
        yards.sites = campaign
            .works()
            .iter()
            .map(|work| {
                let (day, days) = (campaign.day(), work.kind.days());
                let begun = work.ready_day.saturating_sub(days);
                let turn = eras.turn(day, renewal::outlying(work.tile), Some(begun));
                Site {
                    tile: work.tile,
                    fishery: work.kind == WorkKind::Fishery,
                    built: work.ready_day <= day,
                    stage: stage(day, work.ready_day, days),
                    wear: scenery::years_worn(day, work.ready_day.max(turn.since)),
                    turn,
                }
            })
            .collect();
        yards
    }

    /// The time of life a town's building is drawn at: finished and new unless noted.
    pub fn life_of(&self, town: usize, id: &'static str) -> (u8, u8) {
        self.life
            .get(&(town, id))
            .copied()
            .unwrap_or((stages::PARTS, 0))
    }

    /// The look a town's building is drawn in, `island` being the era's.
    pub fn look_of(&self, town: usize, id: &'static str, island: u8) -> u8 {
        self.looks.get(&(town, id)).copied().unwrap_or(island)
    }

    /// Every building in every town: for previews of the models in place, never for play.
    pub fn everywhere(yard: Yard) -> Self {
        Self {
            towns: [yard; MAX_TOWNS],
            ..Self::default()
        }
    }
}

/// The ground a town's working buildings stand on: whole tiles of its building land, beyond the
/// ones its houses, its ruins and the signs of a crisis use, nearest the hall first. A working
/// building is bigger than a house and takes the middle of a tile to itself.
pub fn grounds(terrain: &Terrain, climate: &Climate, houses: &Houses, town: usize) -> Vec<usize> {
    let used =
        (houses.standing[town] + houses.ruined[town] + CRISIS_SPOTS).div_ceil(HOUSES_PER_TILE);
    scenery::building_tiles(terrain, climate, town)
        .into_iter()
        .skip(used)
        .collect()
}

/// The first of a town's free tiles that touches the sea: where its lighthouse stands. A town
/// with no free ground on the coast shows none.
/// Where a town's building of this kind stands and how it is turned, if the town has one and
/// found room for it: the same place `mesh` draws it.
pub fn stand(
    terrain: &Terrain,
    climate: &Climate,
    houses: &Houses,
    yards: &Yards,
    town: usize,
    id: &str,
) -> Option<(Point, f32)> {
    if climate.settled.get(town) != Some(&true) {
        return None;
    }
    let yard = yards.towns[town];
    let mut grounds = grounds(terrain, climate, houses, town);
    if yard.lighthouse {
        if let Some(tile) = shore(terrain, &grounds) {
            grounds.retain(|&ground| ground != tile);
        }
    }
    yard.models()
        .into_iter()
        .zip(&grounds)
        .find(|(model, _)| *model == id)
        .map(|(_, &tile)| (scenery::tile_point(terrain, tile), turn(tile)))
}

pub fn shore(terrain: &Terrain, grounds: &[usize]) -> Option<usize> {
    grounds.iter().copied().find(|&tile| {
        let (x, y) = (tile % terrain.width, tile / terrain.width);
        (0..6).any(|edge| {
            crate::relief::neighbour(terrain, x, y, edge)
                .is_some_and(|next| terrain.tiles[next].elevation <= terrain.sea_level)
        })
    })
}

fn turn(tile: usize) -> f32 {
    (scatter(tile * 17 + 3) % 6) as f32 * 60.0_f32.to_radians()
}

/// The island's work set down: what stands where, and the earth it stands on.
#[derive(Default)]
struct Ground {
    stands: Vec<Stand>,
    /// The footings, which follow the slope under each building and so are each their own: one
    /// mesh for each town and a last one for the works outside.
    footings: [ReliefMesh; MAX_TOWNS + 1],
    /// Where each town's working buildings stand.
    spots: Vec<Spot>,
}

/// A town's building where it is drawn: which, in what form, and how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub town: usize,
    /// The model of the agrarian era, which names the building whatever its look.
    pub building: &'static str,
    pub model: &'static str,
    pub look: u8,
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
}

/// Every working building, pile of sacks and work site, set down where it goes.
fn laid(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
    yards: &Yards,
) -> Ground {
    let mut stock = Stock::new(palette);
    let mut out = Ground::default();
    let earth = palette.town.side.linear();
    let mut raise = |into: usize, form: Form, tile: usize| {
        // The footing is that of the building at rest: turning sails do not move it.
        let span = kit::bounds(stock.get(form.model, "", &[]));
        // A building looks where its plot does, and a turbine into the wind.
        let yaw = match form.model {
            "era6_power" => crate::wind::shown_facing(),
            _ => turn(tile),
        };
        // A single point goes through `found` in the building's place: where it comes out is
        // where the building stands, and what is laid under it is the footing.
        let point = ReliefMesh {
            positions: vec![[0.0; 3]],
            normals: vec![[0.0, 1.0, 0.0]],
            colors: vec![earth],
            ..ReliefMesh::default()
        };
        let earthwork = &mut out.footings[into];
        let at = scenery::tile_point(terrain, tile);
        found(earthwork, terrain, &point, span, at, yaw, 1.0, earth);
        earthwork.normals.pop();
        earthwork.colors.pop();
        let at = earthwork.positions.pop().unwrap_or(at);
        out.stands.push(Stand {
            form,
            at,
            yaw,
            scale: 1.0,
            beat: 0,
        });
        (at, yaw)
    };
    let mut sacks = Vec::new();
    let mut spots = Vec::new();
    for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let yard = yards.towns[town];
        let mut grounds = grounds(terrain, climate, houses, town);
        if yard.lighthouse {
            if let Some(tile) = shore(terrain, &grounds) {
                grounds.retain(|&ground| ground != tile);
                let life = yards.life_of(town, "building_lighthouse");
                let light = Form::new("building_lighthouse", Coat::Grown, life, false);
                raise(town, light, tile);
            }
        }
        // A town that has run out of building land shows what fits; the rest waits for room.
        for (id, &tile) in yard.models().into_iter().zip(&grounds) {
            // What moves in a town's work moves here too: the sails of the mill turn.
            let look = yards.look_of(town, id, houses.look);
            let moves = (MOVING.contains(&id) || look != AGRARIAN) && !yard.is_still(id);
            // A town's work is housed as its era builds.
            let drawn = kit::forms::in_look(id, look);
            let life = yards.life_of(town, id);
            let (at, yaw) = raise(town, Form::new(drawn, Coat::Grown, life, moves), tile);
            spots.push(Spot {
                town,
                building: id,
                model: drawn,
                look,
                at,
                yaw,
                scale: 1.0,
            });
            if id == "building_granary" {
                let at = scenery::tile_point(terrain, tile);
                for pile in 0..yard.sacks {
                    let angle = turn(tile) + 0.9 + f32::from(pile) * 0.7;
                    sacks.push(Stand {
                        form: Form {
                            model: kit::forms::in_look("prop_sacks", look),
                            coat: Coat::Grown,
                            // Sacks are filled and emptied: they are never old.
                            life: (stages::PARTS, 0),
                            moves: false,
                            centred: true,
                        },
                        at: crate::ground::settle(terrain, pile_spot(at, angle)),
                        yaw: angle,
                        scale: 1.0,
                        beat: 0,
                    });
                }
            }
        }
    }
    for site in &yards.sites {
        if site.tile >= terrain.tiles.len() {
            continue;
        }
        // A farm or a fishing hut is built as the era builds, from the first stake on.
        let drawn = kit::forms::in_look(site.model(), site.turn.look);
        let works = Form::new(drawn, Coat::Grown, site.life(), false);
        raise(MAX_TOWNS, works, site.tile);
    }
    out.stands.extend(sacks);
    out.spots = spots;
    out
}

/// Where every town's working buildings stand, as they are drawn.
pub fn spots(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
    yards: &Yards,
) -> Vec<Spot> {
    laid(terrain, palette, climate, houses, yards).spots
}

/// Every working building, pile of sacks and work site as one mesh.
pub fn mesh(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
    yards: &Yards,
    step: Option<u32>,
) -> ReliefMesh {
    let mut stock = Stock::new(palette);
    let ground = laid(terrain, palette, climate, houses, yards);
    let mut out = ReliefMesh::default();
    for footing in &ground.footings {
        kit::place(&mut out, footing, [0.0; 3], 0.0);
    }
    for stand in &ground.stands {
        let step = step.filter(|_| stand.form.moves);
        let part = stand.form.shape(&mut stock, palette, step);
        kit::place(&mut out, &part, stand.at, stand.yaw);
    }
    out
}

/// Where a pile of sacks lies: on a ring around the granary, clear of its posts.
fn pile_spot(granary: Point, angle: f32) -> Point {
    [
        granary[0] + 0.3 * angle.cos(),
        granary[1],
        granary[2] + 0.3 * angle.sin(),
    ]
}

/// A yard to show in every town whatever the simulation says: a capture's preview of the models
/// in place (`--oficios si`). Empty in play.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Preview(pub Option<Yard>);

/// Marks each building of the yards, and the footings.
#[derive(Component, Clone)]
pub struct YardMesh;

pub struct YardPlugin;

impl Plugin for YardPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preview>()
            .add_plugins(crate::openings::OpeningsPlugin)
            .add_plugins(crate::windows::WindowsPlugin)
            .add_plugins(crate::today::TodayPlugin)
            .add_plugins(crate::carried::CarriedPlugin)
            .add_plugins(crate::habits::HabitsPlugin)
            .add_plugins(crate::afar::AfarPlugin)
            .add_plugins(crate::timekeeper::TimekeeperPlugin)
            .add_plugins(crate::market::MarketPlugin)
            .add_systems(Update, show_yards);
    }
}

#[derive(Default)]
struct Kept {
    moment: Option<Moment>,
    /// What the yards on show were set down from.
    key: Option<(Yards, u32, Houses, [bool; MAX_TOWNS])>,
    seen: Seen,
    troupe: Troupe,
    footings: [ReliefMesh; MAX_TOWNS + 1],
    earth: Cast,
}

fn show_yards(
    mut stage: Stage,
    sim: Res<Sim>,
    preview: Res<Preview>,
    doors: Res<crate::openings::Doors>,
    mut kept: Local<Kept>,
) {
    let world = sim.world();
    let (Some(campaign), Some(paints)) = (world.campaign(), stage.paints.as_ref()) else {
        return;
    };
    let palette = Res::clone(paints);
    let kept = &mut *kept;
    kept.troupe.work(&mut stage);
    let step = motion::step_at(crate::people::stepped(stage.time.elapsed_secs()));
    let moment = (sim.generation(), campaign.day(), step);
    if kept.moment.replace(moment) == Some(moment) && !doors.is_changed() {
        return;
    }
    let mut yards = Yards::of(world);
    if let Some(yard) = preview.0 {
        yards.towns = [yard; MAX_TOWNS];
    }
    kept.seen
        .note(&mut yards, campaign.day(), &Eras::of(campaign));
    for (town, yard) in yards.towns.iter_mut().enumerate() {
        yard.shut = doors.shut(town);
    }
    let (houses, climate) = (Houses::of(world), Climate::of(world));
    let key = (yards, sim.generation(), houses, climate.settled);
    if kept.key.as_ref() != Some(&key) {
        let ground = laid(campaign.terrain(), &palette.0, &climate, &houses, &key.0);
        kept.troupe.dye(&mut stage, climate.season, matte);
        kept.troupe.set(&mut stage, ground.stands);
        if kept.footings != ground.footings {
            let laid = ground.footings.iter().filter(|f| !f.positions.is_empty());
            let copies: Vec<Copy> = laid
                .map(|footing| Copy {
                    shape: stage.meshes.add(pack(footing.clone())),
                    place: Transform::default(),
                })
                .collect();
            if let Some(material) = kept.troupe.material() {
                kept.earth
                    .show(&mut stage.commands, &YardMesh, material, copies);
            }
            kept.footings = ground.footings;
        }
        kept.key = Some(key);
    }
    kept.troupe.draw(&mut stage, &YardMesh, |_, stand| Pose {
        step,
        at: stand.at,
        yaw: stand.yaw,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::LOOKS;
    use crate::kit::{bounds, build, find, metres};

    fn island() -> (Sim, Palette) {
        (Sim::new(42), Palette::load().unwrap())
    }

    /// The houses of an island drawn as the agrarian era has them, with the kit's own models.
    fn agrarian(world: &strata_sim::demo_world::World) -> Houses {
        Houses::of(world).in_look(AGRARIAN)
    }

    #[test]
    fn a_store_raises_a_granary_and_fills_it_pile_by_pile() {
        assert_eq!(stores(0), (false, 0));
        assert_eq!(stores(GRANARY_DAYS - 1), (false, 0));
        assert_eq!(stores(GRANARY_DAYS), (true, 0));
        assert_eq!(stores(DAYS_PER_PILE), (true, 1));
        assert_eq!(stores(DAYS_PER_PILE * 3 + 5), (true, 3));
        // However much grain there is, the yard holds only so many piles.
        assert_eq!(stores(100_000), (true, MAX_SACKS));
        // More grain never shows as less.
        let mut last = (false, 0);
        for days in 0..600 {
            let now = stores(days);
            assert!(now >= last, "{days}");
            last = now;
        }
    }

    #[test]
    fn yards_name_models_that_exist_and_a_site_is_a_building_site_until_its_day() {
        assert!(Yard::default().models().is_empty());
        assert_eq!(Yard::FULL.models().len(), 10 + WORKS.len());
        assert!(find("building_lighthouse").is_some());
        // The techniques the yard reads are ones the simulation has.
        for id in [WATERMILL, SCHOOLS, CHARTS] {
            assert!(strata_sim::campaign::technique_ids().contains(&id), "{id}");
        }
        // Every building of knowledge answers to a technique the simulation has, each to its
        // own, and every model that moves is one the yards can draw.
        let mut techniques = std::collections::BTreeSet::new();
        let mut models = std::collections::BTreeSet::new();
        for (technique, model) in WORKS {
            assert!(
                strata_sim::campaign::technique_ids().contains(&technique),
                "{technique} is not a technique"
            );
            assert!(find(model).is_some(), "{model} is not in the kit");
            techniques.insert(technique);
            models.insert(model);
        }
        assert_eq!((techniques.len(), models.len()), (WORKS.len(), WORKS.len()));
        for id in MOVING {
            assert!(find(id).is_some(), "{id}");
            assert!(
                crate::kit::motion::moves(find(id).unwrap(), &Palette::load().unwrap()),
                "{id} is listed as moving and stands still"
            );
        }
        // A town has the building while it holds the technique, and only then.
        assert_eq!(works_of(&[]), 0);
        assert_eq!(works_of(&["craft.masonry", "agriculture.watermill"]), 0);
        let steam = Yard {
            works: works_of(&["craft.steam_engine", "letters.printing"]),
            ..Yard::default()
        };
        assert_eq!(steam.models(), ["works_press", "works_factory"]);
        let all: Vec<&str> = WORKS.iter().map(|(technique, _)| *technique).collect();
        assert_eq!(works_of(&all), Yard::FULL.works);
        // A new island has learnt none of them yet.
        let sim = crate::sim::Sim::new(42);
        assert!(Yards::of(sim.world())
            .towns
            .iter()
            .all(|yard| yard.works == 0));
        for id in Yard::FULL.models() {
            assert!(find(id).is_some(), "{id} is not in the kit");
        }
        assert!(find("prop_sacks").is_some());
        let site = |fishery, built| Site {
            tile: 0,
            fishery,
            built,
            stage: 2,
            wear: 0,
            turn: Turn::default(),
        };
        // A work goes up in three stages over its build time, as the building it will be
        // (it used to borrow a house's foundations and frame): the plot, the walls, the roof.
        let raised = |stage| Site {
            stage,
            ..site(false, false)
        };
        let parts: Vec<u8> = (0..3).map(|step| raised(step).life().0).collect();
        assert_eq!(parts[0], 0);
        assert!(parts.windows(2).all(|pair| pair[0] < pair[1]) && parts[2] < stages::PARTS);
        for step in 0..3 {
            assert_eq!(raised(step).model(), "building_farm");
            assert_eq!(raised(step).life().1, 0, "what is going up is not yet old");
        }
        // Standing, it has its years.
        let old = Site {
            wear: 2,
            ..site(false, true)
        };
        assert_eq!(old.life(), (stages::PARTS, 2));
        assert_eq!(stage(0, 30, 30), 0);
        assert_eq!(stage(9, 30, 30), 0);
        assert_eq!(stage(10, 30, 30), 1);
        assert_eq!(stage(20, 30, 30), 2);
        assert_eq!(stage(29, 30, 30), 2);
        assert_eq!(
            stage(45, 30, 30),
            2,
            "a finished work is past its last stage"
        );
        assert_eq!(
            stage(0, 90, 30),
            0,
            "a work not yet begun shows foundations"
        );
        assert_eq!(stage(5, 5, 0), 2);
        let stages: Vec<u8> = (0..=30).map(|day| stage(day, 30, 30)).collect();
        assert!(stages.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(site(false, false).model(), "building_farm");
        assert_eq!(site(true, false).model(), "building_fishing_hut");
        assert_eq!(site(false, true).model(), "building_farm");
        assert_eq!(site(true, true).model(), "building_fishing_hut");
        for model in [site(false, false), site(false, true), site(true, true)].map(Site::model) {
            assert!(find(model).is_some());
        }
        // The careers the yard reads are the ones the simulation has.
        for name in ["Comercio", "Artesanía", "Fe"] {
            assert!(track(name).is_some(), "no career called {name}");
        }
    }

    #[test]
    fn a_new_world_reads_cleanly_and_empty_towns_build_nothing() {
        let (sim, _) = island();
        let world = sim.world();
        let yards = Yards::of(world);
        assert_eq!(yards, Yards::of(world));
        assert!(yards.sites.is_empty(), "nobody has ordered a work yet");
        for (town, state) in world.towns().iter().enumerate() {
            if state.population == 0 {
                assert_eq!(yards.towns[town], Yard::default());
            }
            assert!(yards.towns[town].sacks <= MAX_SACKS);
            // Sacks lie beside a granary, never without one.
            assert!(yards.towns[town].granary || yards.towns[town].sacks == 0);
        }
    }

    #[test]
    fn working_buildings_take_free_tiles_of_their_own_town() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), agrarian(world));
        let settled: Vec<usize> = (0..MAX_TOWNS)
            .filter(|&town| climate.settled[town])
            .collect();
        assert!(!settled.is_empty());
        for &town in &settled {
            let grounds = grounds(terrain, &climate, &houses, town);
            let taken = houses.standing[town] + houses.ruined[town];
            let homes: Vec<usize> = scenery::building_tiles(terrain, &climate, town)
                .into_iter()
                .take(taken.div_ceil(HOUSES_PER_TILE))
                .collect();
            for tile in &grounds {
                assert_eq!(usize::from(terrain.tiles[*tile].town), town + 1);
                assert!(
                    !homes.contains(tile),
                    "town {town}: a yard on a tile of houses"
                );
            }
        }
        let empty = mesh(
            terrain,
            &palette,
            &climate,
            &houses,
            &Yards::default(),
            None,
        );
        assert!(empty.positions.is_empty());
        let full = Yards::everywhere(Yard::FULL);
        let built = mesh(terrain, &palette, &climate, &houses, &full, None);
        assert!(!built.positions.is_empty());
        assert_eq!(
            built,
            mesh(terrain, &palette, &climate, &houses, &full, None)
        );
        assert!(built.positions.iter().flatten().all(|v| v.is_finite()));
        let (low, _) = bounds(&built);
        assert!(low[1] >= 0.0);
        // Fewer sacks, a smaller mesh: the store shows.
        let mut lean = full.clone();
        for yard in &mut lean.towns {
            yard.sacks = 1;
        }
        let thin = mesh(terrain, &palette, &climate, &houses, &lean, None);
        assert!(thin.positions.len() < built.positions.len());
        // A work shows on its own tile, as a site first and as its building after.
        let tile = terrain.towns[settled[0]].tile;
        let mut works = Yards::default();
        works.sites.push(Site {
            tile,
            fishery: false,
            built: false,
            stage: 2,
            wear: 0,
            turn: Turn::default(),
        });
        let raising = mesh(terrain, &palette, &climate, &houses, &works, None);
        works.sites[0].built = true;
        let raised = mesh(terrain, &palette, &climate, &houses, &works, None);
        assert_ne!(raising, raised);
        let barn = build(find("building_farm").unwrap(), &palette).0;
        assert_eq!(raised.positions.len(), barn.positions.len());
        let centre = scenery::tile_point(terrain, tile);
        let (low, high) = bounds(&raised);
        assert!(
            low[0] < centre[0] && centre[0] < high[0] && low[2] < centre[2] && centre[2] < high[2]
        );
    }

    #[test]
    fn a_lighthouse_stands_on_the_coast_or_not_at_all() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), agrarian(world));
        let light = Yard {
            lighthouse: true,
            ..Yard::default()
        };
        let tower = build(find("building_lighthouse").unwrap(), &palette).0;
        for town in (0..MAX_TOWNS).filter(|&town| climate.settled[town]) {
            let grounds = grounds(terrain, &climate, &houses, town);
            let mut lone = Yards::default();
            lone.towns[town] = light;
            let built = mesh(terrain, &palette, &climate, &houses, &lone, None);
            match shore(terrain, &grounds) {
                Some(tile) => {
                    assert!(grounds.contains(&tile));
                    // One lighthouse, on that tile, which touches the sea: the tower, and at
                    // most the four sides of the footing it stands on where the shore slopes.
                    let footing = built.positions.len() - tower.positions.len();
                    assert!(footing == 0 || footing == 16, "{footing}");
                    let at = scenery::tile_point(terrain, tile);
                    let (low, high) = bounds(&built);
                    assert!(low[0] < at[0] && at[0] < high[0] && low[2] < at[2] && at[2] < high[2]);
                    let (x, y) = (tile % terrain.width, tile / terrain.width);
                    assert!((0..6).any(|edge| {
                        crate::relief::neighbour(terrain, x, y, edge)
                            .is_some_and(|next| terrain.tiles[next].elevation <= terrain.sea_level)
                    }));
                }
                None => assert!(
                    built.positions.is_empty(),
                    "town {town}: a lighthouse inland"
                ),
            }
        }
        // It is the tallest thing a town builds.
        let tall = |id: &str| metres(&build(find(id).unwrap(), &palette).0);
        for id in Yard::FULL.models() {
            assert!(
                tall("building_lighthouse") >= tall(id) || id == "building_chapel",
                "{id}"
            );
        }
    }

    #[test]
    fn the_mill_turns_its_sails_without_leaving_its_tile() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), agrarian(world));
        let mut yards = Yards::default();
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        yards.towns[town].mill = true;
        let rest = mesh(terrain, &palette, &climate, &houses, &yards, None);
        let turned = mesh(terrain, &palette, &climate, &houses, &yards, Some(4));
        assert!(!rest.positions.is_empty());
        assert_eq!(rest.positions.len(), turned.positions.len());
        assert_ne!(rest, turned, "the sails stand still");
        // The loop closes, and the tower stays where it was: the mill's foot does not move.
        assert_eq!(
            mesh(terrain, &palette, &climate, &houses, &yards, Some(0)),
            mesh(
                terrain,
                &palette,
                &climate,
                &houses,
                &yards,
                Some(kit::motion::STEPS)
            )
        );
        let (low_rest, high_rest) = bounds(&rest);
        let (low_turned, high_turned) = bounds(&turned);
        assert!((low_rest[1] - low_turned[1]).abs() < 1e-6);
        let middle =
            |low: [f32; 3], high: [f32; 3]| [(low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0];
        let (was, is) = (middle(low_rest, high_rest), middle(low_turned, high_turned));
        assert!((was[0] - is[0]).abs() < 0.05 && (was[1] - is[1]).abs() < 0.05);
        // A building with nothing that moves is the same at every step.
        let mut still = Yards::default();
        still.towns[town].chapel = true;
        assert_eq!(
            mesh(terrain, &palette, &climate, &houses, &still, None),
            mesh(terrain, &palette, &climate, &houses, &still, Some(4))
        );
    }

    #[test]
    fn working_buildings_keep_their_proportions_to_a_house_and_fit_a_tile() {
        let palette = Palette::load().unwrap();
        let tall = |id: &str| metres(&build(find(id).unwrap(), &palette).0);
        let house = tall("building_house");
        // A chapel's steeple and a watchtower stand over the roofs; a pile of sacks is knee high.
        assert!(tall("building_chapel") > house);
        assert!(tall("building_watchtower") > house);
        assert!(tall("prop_sacks") < house / 3.0);
        // Every working building, turned any way, stays inside its own tile (one unit across).
        for id in Yard::FULL.models().into_iter().chain([
            "building_farm",
            "building_fishing_hut",
            "building_construction",
        ]) {
            let mut mesh = build(find(id).unwrap(), &palette).0;
            kit::centre(&mut mesh);
            let (low, high) = bounds(&mesh);
            let reach = low[0].abs().max(high[0]).hypot(low[2].abs().max(high[2]));
            assert!(
                reach <= 0.45,
                "{id} reaches {reach} from the middle of its tile"
            );
        }
    }

    /// A town has the workshops it built, at work while somebody is in them; without the rules it
    /// is as it always was.
    #[test]
    fn workshops_stand_where_they_were_built_and_rest_without_workers() {
        use strata_sim::campaign::{CampaignOptions, Difficulty};
        let options = CampaignOptions {
            goods: true,
            ..CampaignOptions::GAME
        };
        let mut world = strata_sim::demo_world::World::new_seeded_campaign(
            3,
            1_100,
            Difficulty::Gentle,
            options,
        );
        let mut seen = [false; 2];
        for _ in 0..12 * 60 {
            world.advance();
            let campaign = world.campaign().unwrap();
            let yards = Yards::of(&world);
            for town in 0..world.town_count() {
                let yard = yards.towns[town];
                let shops = campaign.workshops(town);
                let site = |kind| campaign.building_shop(town, kind);
                let has = |kind| shops.iter().any(|s| s.kind == kind) || site(kind);
                assert_eq!(
                    [yard.mill, yard.bakery, yard.brewery],
                    WorkshopKind::ALL.map(has)
                );
                assert_eq!(yard.models().contains(&"building_bakery"), yard.bakery);
                if yard.bakery {
                    let works = campaign.shop_works(town, WorkshopKind::Bakery);
                    assert_eq!(yard.is_still("building_bakery"), !works);
                    seen[usize::from(works)] = true;
                    // On its site it is not finished, and once it opens it stands whole.
                    let part = yard.raised("building_bakery").unwrap();
                    assert_eq!(part < stages::PARTS, site(WorkshopKind::Bakery));
                }
            }
            if seen[1] {
                break;
            }
        }
        assert!(seen[1], "no oven in sixty years");
        assert!(!Yard::FULL.is_still("building_bakery"));
        let palette = Palette::load().unwrap();
        let oven = kit::find("building_bakery").unwrap();
        assert!(motion::moves(oven, &palette), "its oven smokes");
    }

    /// Books are kept once a town has an archive, paper or printing, and only while it does.
    #[test]
    fn a_town_has_a_library_while_it_keeps_books() {
        for kept in LIBRARY {
            assert!(
                strata_sim::campaign::technique_ids().contains(&kept),
                "{kept}"
            );
        }
        let mut world = crate::sim::Sim::new(42);
        assert!(Yards::of(world.world()).towns.iter().all(|y| !y.library));
        world.skip_days(40 * 336);
        let now = Yards::of(world.world());
        let campaign = world.world().campaign().unwrap();
        let mut some = false;
        for town in 0..world.world().town_count() {
            let held = LIBRARY
                .iter()
                .any(|kept| campaign.techniques(town).contains(kept));
            assert_eq!(now.towns[town].library, held, "town {town}");
            assert_eq!(now.towns[town].models().contains(&"building_library"), held);
            some |= held;
        }
        assert!(some, "no town has books after forty years");
    }

    #[test]
    fn a_building_stands_where_it_is_drawn() {
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), agrarian(world));
        let palette = Palette::load().unwrap();
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        let mut yards = Yards::default();
        assert_eq!(
            stand(
                terrain,
                &climate,
                &houses,
                &yards,
                town,
                "building_workshop"
            ),
            None
        );
        yards.towns[town].workshop = true;
        let (at, yaw) = stand(
            terrain,
            &climate,
            &houses,
            &yards,
            town,
            "building_workshop",
        )
        .expect("a town with a master of craft has its smithy");
        assert!(yaw.is_finite());
        // The smithy the mesh draws is around that very point.
        let none = mesh(
            terrain,
            &palette,
            &climate,
            &houses,
            &Yards::default(),
            None,
        );
        let with = mesh(terrain, &palette, &climate, &houses, &yards, None);
        assert!(with.positions.len() > none.positions.len());
        let near = with
            .positions
            .iter()
            .filter(|p| (p[0] - at[0]).hypot(p[2] - at[2]) < 0.4)
            .count();
        let before = none
            .positions
            .iter()
            .filter(|p| (p[0] - at[0]).hypot(p[2] - at[2]) < 0.4)
            .count();
        assert!(near > before);
        // An empty town has none, and a kind the town lacks has no place.
        let mut empty = climate;
        empty.settled = [false; MAX_TOWNS];
        assert_eq!(
            stand(terrain, &empty, &houses, &yards, town, "building_workshop"),
            None
        );
        assert_eq!(
            stand(terrain, &climate, &houses, &yards, town, "building_mill"),
            None
        );
    }

    #[test]
    fn the_hall_and_the_trade_buildings_change_with_the_era() {
        use crate::kit::eras::CHANGING;
        use crate::kit::forms::in_look;
        let palette = Palette::load().unwrap();
        let tall = |id: &str| metres(&build(find(id).unwrap(), &palette).0);
        let wide = |id: &str| {
            let (low, high) = bounds(&build(find(id).unwrap(), &palette).0);
            (high[0] - low[0]).max(high[2] - low[2])
        };
        let mut forms = std::collections::BTreeSet::new();
        for base in CHANGING {
            assert!(find(base).is_some(), "{base}");
            assert_eq!(in_look(base, AGRARIAN), base);
            for look in (0..LOOKS).filter(|&look| look != AGRARIAN) {
                let id = in_look(base, look);
                assert_ne!(id, base, "{base} has no form in look {look}");
                assert!(find(id).is_some(), "{id}");
                forms.insert(id);
                // It fits the tile it is given, and nothing overtops the lighthouse.
                assert!(wide(id) < 0.62, "{id} is {} wide", wide(id));
                if base != "building_civic" {
                    assert!(
                        tall(id) <= tall("building_lighthouse"),
                        "{id} is {} m",
                        tall(id)
                    );
                }
            }
            assert_eq!(in_look(base, 9), in_look(base, LOOKS - 1));
        }
        assert_eq!(forms.len(), CHANGING.len() * 6);
        // A chapel and a lighthouse outlast the eras as they are, and so does what has no form.
        for id in [
            "building_chapel",
            "building_lighthouse",
            "works_factory",
            "building_ruin",
        ] {
            assert_eq!(in_look(id, 2), id);
        }
        // Every building the yards change is one the yards draw, bar the hall.
        for base in CHANGING.iter().filter(|base| **base != "building_civic") {
            assert!(Yard::FULL.models().contains(base), "{base}");
        }
        // The towns and yards draw the look they are in.
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), agrarian(world));
        let full = Yards::everywhere(Yard::FULL);
        let mut yards = Vec::new();
        let mut halls = Vec::new();
        for look in 0..LOOKS {
            let now = houses.in_look(look);
            yards.push(mesh(terrain, &palette, &climate, &now, &full, None));
            halls.push(scenery::towns(terrain, &palette, &climate, &now));
        }
        assert!(yards.windows(2).all(|pair| pair[0] != pair[1]));
        assert!(halls.windows(2).all(|pair| pair[0] != pair[1]));
        // What turns keeps turning in every look.
        for look in 0..LOOKS {
            let later = houses.in_look(look);
            assert_ne!(
                mesh(terrain, &palette, &climate, &later, &full, Some(1)),
                mesh(terrain, &palette, &climate, &later, &full, Some(5))
            );
        }
    }

    #[test]
    fn a_working_building_goes_up_over_a_season_and_then_gathers_its_years() {
        let market = Yard {
            market: true,
            ..Yard::default()
        };
        let with = |yard: Yard| {
            let mut yards = Yards::default();
            yards.towns[1] = yard;
            yards
        };
        let key = (1, "building_market");
        let mut seen = Seen::default();
        // What is there when the view first looks was there before: it stands, with the
        // island's years on it.
        let mut first = with(Yard {
            chapel: true,
            ..Yard::default()
        });
        seen.note(&mut first, 336 * 40, &Eras::still(AGRARIAN));
        assert_eq!(first.life_of(1, "building_chapel"), (stages::PARTS, 2));
        // A market the town gains later is staked out that day and rises through the season.
        let both = Yard {
            chapel: true,
            ..market
        };
        let start = 336 * 40 + 10;
        let mut parts = Vec::new();
        for day in start..=start + stages::RAISE_DAYS {
            let mut yards = with(both);
            seen.note(&mut yards, day, &Eras::still(AGRARIAN));
            parts.push(yards.life_of(key.0, key.1).0);
            assert_eq!(yards.life_of(1, "building_chapel"), (stages::PARTS, 2));
        }
        assert_eq!((parts[0], *parts.last().unwrap()), (0, stages::PARTS));
        assert!(parts.windows(2).all(|pair| pair[0] <= pair[1]));
        // Finished, it is new; years later it has weathered; other towns are untouched.
        let mut yards = with(both);
        seen.note(
            &mut yards,
            start + stages::RAISE_DAYS + 336,
            &Eras::still(AGRARIAN),
        );
        assert_eq!(yards.life_of(key.0, key.1), (stages::PARTS, 0));
        assert!(!yards.life.contains_key(&key));
        let mut yards = with(both);
        seen.note(
            &mut yards,
            start + stages::RAISE_DAYS + 336 * 31,
            &Eras::still(AGRARIAN),
        );
        assert_eq!(yards.life_of(key.0, key.1), (stages::PARTS, 2));
        assert_eq!(yards.life_of(0, key.1), (stages::PARTS, 0));
        // Lost and regained, it is built again from the ground.
        let later = start + 336 * 40;
        seen.note(&mut with(Yard::default()), later, &Eras::still(AGRARIAN));
        let mut yards = with(market);
        seen.note(&mut yards, later + 1, &Eras::still(AGRARIAN));
        assert_eq!(yards.life_of(key.0, key.1).0, 0);
        // A new era rebuilds what it has its own form of, and leaves the old chapel its years.
        let mut old = Seen::default();
        let mut yards = with(both);
        old.note(&mut yards, 336 * 80, &Eras::new(1, [(336 * 74, 2)]));
        assert_eq!(yards.life_of(1, "building_chapel"), (stages::PARTS, 3));
        assert_eq!(yards.life_of(key.0, key.1), (stages::PARTS, 0));
        // Another game (the days run back) remembers nothing of this one.
        let mut yards = with(market);
        seen.note(&mut yards, 5, &Eras::still(AGRARIAN));
        assert_eq!(yards.life_of(key.0, key.1), (stages::PARTS, 0));
        // And the mesh shows it: part built is not the finished building, nor is it weathered.
        let palette = Palette::load().unwrap();
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        let draw = |life: Option<(u8, u8)>| {
            let mut yards = Yards::default();
            yards.towns[town] = market;
            if let Some(life) = life {
                yards.life.insert((town, "building_market"), life);
            }
            mesh(terrain, &palette, &climate, &houses, &yards, None)
        };
        let (new, half, old) = (
            draw(None),
            draw(Some((4, 0))),
            draw(Some((stages::PARTS, 3))),
        );
        assert!(new != half && new != old && half != old);
        assert!(
            bounds(&half).1[1] < bounds(&new).1[1],
            "half built is lower"
        );
        assert_eq!(bounds(&old).1, bounds(&new).1, "weather does not move it");
    }
}
