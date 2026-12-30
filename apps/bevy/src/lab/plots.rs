//! Where everything of a model island stands: the houses, fields and graves of each town, the
//! shore its people fish from, and the ways of its ships over open water. The land is the same in
//! every island of an experiment, so this is worked out once.
use std::collections::{BTreeMap, VecDeque};

use bevy::math::{Vec2, Vec3};
use strata_sim::terrain::{Freshwater, Terrain};

use crate::life;
use crate::relief::{self, scatter};
use crate::scenery;
use crate::seasons::Climate;

use super::table::{point, Frame};

/// The most houses a town shows, and how far apart they stand, in tiles.
pub const MOST_HOUSES: usize = 20;
const APART: f32 = 3.6;
const TIGHT: f32 = 2.1;
/// Fewer houses than this do not make a town.
const FEW: usize = 6;
/// How far from its hall a town of the model reaches.
pub const REACH: f32 = 15.0;
const FIELDS: usize = 9;
const GRAVES: usize = 24;
/// Room for the buildings of the whole town: market, granary, school, watchtower, workshop.
const COMMON: usize = 6;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plot {
    pub site: Vec3,
    pub common: Vec<Vec3>,
    pub houses: Vec<Vec3>,
    pub fields: Vec<Vec3>,
    pub woods: Vec<Vec3>,
    pub graves: Vec<Vec3>,
    /// Dry land by the water, where the nets are, and the water ships put in at.
    pub shore: Option<Vec3>,
    pub harbour: Option<Vec3>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plots {
    pub towns: Vec<Plot>,
    /// Where the ships of each town put in: its harbour, or the nearest coast if it has none.
    pub quays: Vec<Vec3>,
    ways: BTreeMap<(usize, usize), Vec<Vec3>>,
}

impl Plots {
    pub fn of(terrain: &Terrain, climate: &Climate) -> Self {
        let towns: Vec<Plot> = (0..terrain.towns.len())
            .map(|town| plot(terrain, climate, town))
            .collect();
        let open = open_sea(terrain);
        let quays: Vec<Vec3> = towns
            .iter()
            .map(|town| {
                open.iter()
                    .copied()
                    .min_by(|a, b| {
                        let far = |at: &Vec3| flat(*at).distance_squared(flat(town.site));
                        far(a).total_cmp(&far(b))
                    })
                    .unwrap_or(town.site)
            })
            .collect();
        let mut ways = BTreeMap::new();
        for from in 0..towns.len() {
            for to in from + 1..towns.len() {
                if let Some(way) = sail(terrain, quays[from], quays[to]) {
                    ways.insert((from, to), way);
                }
            }
        }
        Self { towns, quays, ways }
    }

    /// The way of a ship between two towns, `done` from 0 to 1, and where it is heading.
    pub fn at_sea(&self, from: usize, to: usize, done: f32) -> Option<(Vec3, Vec3)> {
        let way = self.ways.get(&(from.min(to), from.max(to)))?;
        let done = if from < to { done } else { 1.0 - done };
        let along = done.clamp(0.0, 1.0) * (way.len() - 1) as f32;
        let at = (along as usize).min(way.len() - 2);
        let (a, b) = (way[at], way[at + 1]);
        let heading = if from < to { b - a } else { a - b };
        Some((a.lerp(b, along - at as f32), heading))
    }

    /// A town up close: its houses, its fields and its harbour, in a piece of land `slim` times
    /// as wide as deep.
    pub fn frame(&self, town: usize, slim: f32) -> Frame {
        let plot = &self.towns[town.min(self.towns.len() - 1)];
        let points = std::iter::once(plot.site)
            .chain(plot.houses.iter().take(14).copied())
            .chain(plot.fields.iter().take(4).copied())
            .chain(plot.shore);
        Frame::around(points, slim)
    }

    /// How long that way is.
    pub fn length(&self, from: usize, to: usize) -> f32 {
        self.ways
            .get(&(from.min(to), from.max(to)))
            .map_or(1.0, |way| way.windows(2).map(|w| w[0].distance(w[1])).sum())
    }
}

fn flat(at: Vec3) -> Vec2 {
    Vec2::new(at.x, at.z)
}

/// Takes from `from` what stands at least `apart` from everything in `taken`, `most` at a time.
fn spread(from: &[Vec3], taken: &mut Vec<Vec3>, apart: f32, most: usize) -> Vec<Vec3> {
    let mut out = Vec::new();
    for &at in from {
        if out.len() == most {
            break;
        }
        if taken.iter().all(|t| flat(*t).distance(flat(at)) >= apart) {
            taken.push(at);
            out.push(at);
        }
    }
    out
}

fn plot(terrain: &Terrain, climate: &Climate, town: usize) -> Plot {
    let site = point(terrain, terrain.towns[town].tile);
    let near = |at: &Vec3| flat(*at).distance(flat(site)) <= REACH;
    let sea = |index: usize| terrain.tiles[index].elevation <= terrain.sea_level;
    // The tiles the town builds on, then the dry ground around them, nearest first: the houses of
    // the model are bigger than those of the island.
    let mut ground = scenery::building_tiles(terrain, climate, town);
    let mut around: Vec<usize> = (0..terrain.tiles.len())
        .filter(|&index| !sea(index) && terrain.tiles[index].freshwater == Freshwater::None)
        .filter(|&index| relief::is_field(terrain, index, climate).is_none())
        .filter(|index| !ground.contains(index))
        .collect();
    around.sort_by(|&a, &b| {
        let far = |index: usize| flat(point(terrain, index)).distance_squared(flat(site));
        far(a).total_cmp(&far(b))
    });
    ground.append(&mut around);
    let ground: Vec<Vec3> = ground
        .into_iter()
        .map(|index| point(terrain, index))
        .filter(near)
        .collect();
    // Every town farms, also the one that has not been founded yet.
    let settled = Climate {
        settled: [true; strata_sim::demo_world::MAX_TOWNS],
        ..*climate
    };
    let mut farmed: Vec<usize> = (0..terrain.tiles.len())
        .filter(|&index| relief::is_field(terrain, index, &settled) == Some(town))
        .filter(|&index| near(&point(terrain, index)))
        .collect();
    farmed.sort_by_key(|&index| scatter(index));
    let farmed: Vec<Vec3> = farmed.into_iter().map(|i| point(terrain, i)).collect();
    let mut wild: Vec<usize> = (0..terrain.tiles.len())
        .filter(|&index| !sea(index) && matches!(climate.biome(terrain, index), 6 | 8))
        .filter(|&index| near(&point(terrain, index)))
        .collect();
    wild.sort_by_key(|&index| scatter(index));
    let wild: Vec<Vec3> = wild.into_iter().map(|i| point(terrain, i)).collect();

    // A town on an islet builds closer together.
    let settle = |apart: f32| {
        let mut taken = vec![site];
        // The hall is big: what stands beside it needs a little more room.
        let common = spread(&ground, &mut taken, apart + 1.0, COMMON);
        let houses = spread(&ground, &mut taken, apart, MOST_HOUSES);
        (taken, common, houses)
    };
    let (mut taken, common, houses) = [APART, 3.0, 2.5, TIGHT]
        .into_iter()
        .map(settle)
        .find(|(_, _, houses)| houses.len() >= FEW)
        .unwrap_or_else(|| settle(TIGHT));
    let fields = spread(&farmed, &mut taken, APART, FIELDS);
    // The dead lie past the last house, close together.
    let far: Vec<Vec3> = ground.iter().rev().copied().collect();
    let graves = far
        .iter()
        .find(|at| taken.iter().all(|t| flat(*t).distance(flat(**at)) >= 2.5))
        .or(far.first())
        .map_or(Vec::new(), |&yard| {
            (0..GRAVES)
                .map(|n| {
                    let (column, row) = ((n % 6) as f32, (n / 6) as f32);
                    yard + Vec3::new(column * 0.9 - 2.2, 0.0, row * 1.0 - 1.5)
                })
                .filter(|at| relief::tile_at(terrain, at.x, at.z).is_some_and(|index| !sea(index)))
                .collect()
        });
    let harbour = life::harbour(terrain, town).map(Vec3::from_array);
    let shore = harbour.and_then(|water| {
        (0..terrain.tiles.len())
            .filter(|&index| !sea(index))
            .map(|index| point(terrain, index))
            .min_by(|a, b| {
                let far = |at: &Vec3| flat(*at).distance_squared(flat(water));
                far(a).total_cmp(&far(b))
            })
    });
    let mut none = Vec::new();
    Plot {
        site,
        common,
        houses,
        fields,
        woods: spread(&wild, &mut none, 3.0, 6),
        graves,
        shore,
        harbour,
    }
}

/// The water around the islands, reached from a corner of the map: a lake is no way out.
fn open_sea(terrain: &Terrain) -> Vec<Vec3> {
    let mut seen = vec![false; terrain.tiles.len()];
    seen[0] = true;
    let mut out = Vec::new();
    let mut next = VecDeque::from([0]);
    while let Some(here) = next.pop_front() {
        let (x, y) = (here % terrain.width, here / terrain.width);
        let [cx, cz] = relief::center(terrain, x, y);
        out.push(Vec3::new(cx, 0.1, cz));
        for beside in (0..6).filter_map(|edge| relief::neighbour(terrain, x, y, edge)) {
            let water = terrain.tiles[beside].elevation <= terrain.sea_level;
            if water && !std::mem::replace(&mut seen[beside], true) {
                next.push_back(beside);
            }
        }
    }
    out
}

/// The shortest way over water between two harbours, tile by tile and then smoothed.
fn sail(terrain: &Terrain, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
    let tile = |at: Vec3| relief::tile_at(terrain, at.x, at.z);
    let (start, end) = (tile(from)?, tile(to)?);
    let mut before = vec![usize::MAX; terrain.tiles.len()];
    before[start] = start;
    let mut next = VecDeque::from([start]);
    while let Some(here) = next.pop_front() {
        if here == end {
            break;
        }
        let (x, y) = (here % terrain.width, here / terrain.width);
        for beside in (0..6).filter_map(|edge| relief::neighbour(terrain, x, y, edge)) {
            let water = terrain.tiles[beside].elevation <= terrain.sea_level;
            if water && before[beside] == usize::MAX {
                before[beside] = here;
                next.push_back(beside);
            }
        }
    }
    if before[end] == usize::MAX || start == end {
        return None;
    }
    let mut way = vec![end];
    while let Some(&last) = way.last() {
        if last == start {
            break;
        }
        way.push(before[last]);
    }
    way.reverse();
    let way: Vec<Vec3> = way
        .into_iter()
        .map(|index| {
            let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
            Vec3::new(x, 0.1, z)
        })
        .collect();
    // Each point goes to the middle of those around it: a ship does not turn at every tile.
    let around = 3;
    Some(
        (0..way.len())
            .map(|at| {
                let span = around.min(at).min(way.len() - 1 - at);
                let part = &way[at - span..=at + span];
                let eased = part.iter().sum::<Vec3>() / part.len() as f32;
                // Around a cape the short cut would go over land.
                let water = |index: usize| terrain.tiles[index].elevation <= terrain.sea_level;
                if tile(eased).is_some_and(water) {
                    eased
                } else {
                    way[at]
                }
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;

    #[test]
    fn every_town_has_room_for_its_people_and_ships_stay_on_the_water() {
        let sim = Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let plots = Plots::of(terrain, &Climate::of(world));
        assert_eq!(plots.towns.len(), terrain.towns.len());
        for plot in &plots.towns {
            assert!(plot.houses.len() >= FEW, "{}", plot.houses.len());
            assert!(!plot.common.is_empty() && !plot.graves.is_empty());
            for (n, a) in plot.houses.iter().enumerate() {
                assert!(plot.houses[..n]
                    .iter()
                    .all(|b| a.distance(*b) >= TIGHT * 0.9));
            }
        }
        // Every town trades by sea, also one without a harbour at its door.
        assert!(plots.ways.len() >= plots.towns.len());
        for (&(from, to), way) in &plots.ways {
            assert!(way.len() > 2);
            let (start, _) = plots.at_sea(from, to, 0.0).unwrap();
            let (back, _) = plots.at_sea(to, from, 1.0).unwrap();
            assert!(start.distance(back) < 1e-3);
            let dry = way
                .iter()
                .filter_map(|at| relief::tile_at(terrain, at.x, at.z))
                .filter(|&index| terrain.tiles[index].elevation > terrain.sea_level)
                .count();
            assert!(dry == 0, "{from} to {to} cuts across land");
        }
    }
}
