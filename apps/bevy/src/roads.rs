//! The roads between the towns. The simulation has none: it says which towns and hamlets are
//! lived in and how each builds, and people do go from one to another over the land (families
//! that leave a town in crisis, levies). So a road runs where those feet would tread, the easiest
//! way over the land (`march::overland`), between neighbours and from each hamlet to its town.
//! It is as good as the poorer of its two ends can make it, and grass takes it back when nobody
//! lives at one of them.
use std::collections::BTreeSet;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use bevy::prelude::Resource;
use strata_sim::demo_world::MAX_TOWNS;
use strata_sim::terrain::{hex_distance, Freshwater, Terrain};

use crate::ground;
use crate::kit::wild::{deck, BRIDGE};
use crate::march::{self, Way};
use crate::relief;
use crate::scenery::Point;
use crate::seasons::{Climate, MAX_HAMLETS};

/// Half the width of a road, by how its ends build: a trail, a cart road, a paved road and the
/// asphalt of the later eras.
const HALF: [f32; 4] = [0.062, 0.08, 0.09, 0.1];
/// No tree grows closer than this to the middle of a road.
pub const VERGE: f32 = 0.17;
/// How far from a road anything still asks about it.
const NEAR: f32 = 0.24;
/// How far from its hall a town looks for its fields over the river, in tiles.
const FIELDS: i32 = 5;
/// How often a road is looked at for water, and how much of a bridge one length spans.
const LOOK: f32 = 0.02;
const SPAN: f32 = 0.4;
/// How far out from the end of a deck one starts to step up to it, against the bridge's size.
const RAMP: f32 = 0.09;

/// What a road is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Made {
    /// Trodden earth.
    Trail,
    /// A cart road, of beaten gravel.
    Cart,
    Paved,
    Asphalt,
}

impl Made {
    /// The road of a place that builds in this look.
    pub fn of(look: u8) -> Self {
        match look {
            0 => Self::Trail,
            1 => Self::Cart,
            2 => Self::Paved,
            _ => Self::Asphalt,
        }
    }
}

/// One road: its line, what it is made of and the look of the poorer of its ends.
#[derive(Clone, Debug, PartialEq)]
pub struct Road {
    pub tiles: Vec<usize>,
    pub way: Way,
    pub look: u8,
}

/// Where a road crosses a stream: the middle of the water, the turn that lays a bridge (whose
/// length is its x) along the road, and how much longer than the model it has to be.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span {
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
    pub look: u8,
    /// How high the water under it lies.
    pub floor: f32,
}

impl Span {
    /// How high the deck is at a point, or how far up the step to it; `low` away from it.
    fn up(&self, x: f32, z: f32, low: f32) -> f32 {
        let (s, c) = self.yaw.sin_cos();
        let (dx, dz) = (x - self.at[0], z - self.at[2]);
        let along = (dx * c + dz * s) / self.scale;
        let across = (dz * c - dx * s) / self.scale;
        let past = along.abs() - BRIDGE.0;
        if across.abs() > 0.07 || past > RAMP {
            return low;
        }
        let deck = self.floor + self.scale * deck(along);
        low + (deck - low) * (1.0 - past.max(0.0) / RAMP)
    }
}

/// All that the roads depend on besides the island.
type Key = ([bool; MAX_TOWNS], [u32; MAX_HAMLETS], [u8; MAX_TOWNS]);

fn key(climate: &Climate) -> Key {
    (climate.settled, climate.cleared, climate.looks)
}

/// A straight piece of road: from, to and what it is made of.
type Piece = ([f32; 2], [f32; 2], Made);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Roads {
    pub roads: Vec<Road>,
    pub spans: Vec<Span>,
    /// The pieces of road near each tile.
    near: Vec<Vec<Piece>>,
}

/// Two towns are neighbours if no third is closer to both than they are to each other: a road
/// between any others would run beside the ones there already are.
fn links(terrain: &Terrain, towns: &[usize]) -> Vec<(u32, usize, usize)> {
    let toils: Vec<Vec<u32>> = towns
        .iter()
        .map(|&town| march::toils(terrain, terrain.towns[town].tile))
        .collect();
    let away = |a: usize, b: usize| toils[a][terrain.towns[towns[b]].tile];
    let mut out = Vec::new();
    for a in 0..towns.len() {
        for b in a + 1..towns.len() {
            let far = away(a, b);
            let between =
                (0..towns.len()).any(|c| c != a && c != b && away(a, c).max(away(c, b)) < far);
            if far != u32::MAX && !between {
                out.push((far, towns[a], towns[b]));
            }
        }
    }
    out.sort_unstable();
    out
}

impl Roads {
    pub fn of(terrain: &Terrain, climate: &Climate) -> Self {
        let towns: Vec<usize> = (0..terrain.towns.len().min(MAX_TOWNS))
            .filter(|&town| climate.settled[town])
            .collect();
        let mut trodden = vec![false; terrain.tiles.len()];
        let mut roads: Vec<Road> = Vec::new();
        let mut lay = |from: usize, to: usize, look: u8| {
            let tiles = march::along(terrain, from, to, &trodden);
            if tiles.len() < 2 {
                return;
            }
            for &tile in &tiles {
                trodden[tile] = true;
            }
            roads.push(Road {
                way: march::trodden(terrain, &tiles),
                tiles,
                look,
            });
        };
        for (_, a, b) in links(terrain, &towns) {
            let look = climate.looks[a].min(climate.looks[b]);
            lay(terrain.towns[a].tile, terrain.towns[b].tile, look);
        }
        for hamlet in climate.cleared.iter().filter_map(|&n| n.checked_sub(1)) {
            let hamlet = hamlet as usize;
            let town = terrain
                .tiles
                .get(hamlet)
                .and_then(|tile| usize::from(tile.town).checked_sub(1));
            // A hamlet's own path is a step behind the roads of its town.
            if let Some(town) = town.filter(|town| towns.contains(town)) {
                let look = climate.looks[town].saturating_sub(1).min(2);
                lay(hamlet, terrain.towns[town].tile, look);
            }
        }
        // A town with fields over the river has a way across to the nearest of them.
        for &town in &towns {
            let hall = terrain.towns[town].tile;
            let near = |tile: usize| hex_distance(tile, hall, terrain.width) <= FIELDS;
            let river = |tile: usize| terrain.tiles[tile].freshwater == Freshwater::River;
            let crosses = |tiles: &[usize]| tiles.iter().any(|&tile| river(tile) && near(tile));
            if roads.iter().any(|road| crosses(&road.tiles)) {
                continue;
            }
            let mut fields: Vec<(i32, usize)> = (0..terrain.tiles.len())
                .filter(|&tile| {
                    near(tile) && relief::is_field(terrain, tile, climate) == Some(town)
                })
                .map(|tile| (hex_distance(tile, hall, terrain.width), tile))
                .collect();
            fields.sort_unstable();
            let over = fields
                .iter()
                .map(|&(_, field)| march::overland(terrain, hall, field))
                .find(|tiles| crosses(tiles));
            if let Some(tiles) = over {
                roads.push(Road {
                    way: march::trodden(terrain, &tiles),
                    tiles,
                    look: climate.looks[town].saturating_sub(1).min(2),
                });
            }
        }
        let mut out = Self {
            near: vec![Vec::new(); terrain.tiles.len()],
            spans: Vec::new(),
            roads,
        };
        out.mark(terrain);
        out.bridge(terrain);
        out
    }

    /// Notes which tiles each piece of road is near.
    fn mark(&mut self, terrain: &Terrain) {
        for road in &self.roads {
            let made = Made::of(road.look);
            for pair in road.way.points().windows(2) {
                let (a, b) = ([pair[0][0], pair[0][2]], [pair[1][0], pair[1][2]]);
                let mut tiles = BTreeSet::new();
                let steps = ((b[0] - a[0]).hypot(b[1] - a[1]) / NEAR).ceil().max(1.0) as usize;
                for n in 0..=steps {
                    let t = n as f32 / steps as f32;
                    let (x, z) = (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t);
                    for (dx, dz) in [
                        (0.0, 0.0),
                        (NEAR, 0.0),
                        (-NEAR, 0.0),
                        (0.0, NEAR),
                        (0.0, -NEAR),
                    ] {
                        tiles.extend(relief::tile_at(terrain, x + dx, z + dz));
                    }
                }
                for tile in tiles {
                    // Where two roads share a stretch it is the better one's.
                    let near = &mut self.near[tile];
                    match near.iter_mut().find(|(p, q, _)| (*p, *q) == (a, b)) {
                        Some(known) => known.2 = known.2.max(made),
                        None => near.push((a, b, made)),
                    }
                }
            }
        }
    }

    /// Finds where the roads cross water.
    fn bridge(&mut self, terrain: &Terrain) {
        let streams = ground::Streams::of(terrain);
        let mut spans: Vec<Span> = Vec::new();
        for road in &self.roads {
            let count = (road.way.length() / LOOK) as usize;
            let mut wet = None;
            for n in 0..=count {
                let far = n as f32 * LOOK;
                let (at, _) = road.way.at(far);
                let is_wet = n < count && streams.water(terrain, at[0], at[2]) > 0.5;
                match (wet, is_wet) {
                    (None, true) => wet = Some(far),
                    (Some(from), false) => {
                        wet = None;
                        let (at, heading) = road.way.at((from + far) / 2.0);
                        let taken =
                            |span: &Span| (span.at[0] - at[0]).hypot(span.at[2] - at[2]) < 0.35;
                        if let Some(known) = spans.iter_mut().find(|span| taken(span)) {
                            known.look = known.look.max(road.look);
                            continue;
                        }
                        spans.push(Span {
                            at: [at[0], relief::ground_at(terrain, at[0], at[2]), at[2]],
                            yaw: heading + std::f32::consts::FRAC_PI_2,
                            scale: ((far - from) / SPAN).clamp(0.85, 1.6),
                            look: road.look,
                            floor: ground::level(terrain, at[0], at[2]),
                        });
                    }
                    _ => {}
                }
            }
        }
        self.spans = spans;
    }

    /// How far a point is from the middle of the nearest road, and what that road is made of.
    fn nearest(&self, tile: usize, x: f32, z: f32) -> Option<(f32, Made)> {
        self.near
            .get(tile)?
            .iter()
            .map(|&(a, b, made)| (ground::to_segment([x, z], a, b), made))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The road that runs over a point of this tile, if one does. Its edge is trodden, not cut.
    pub fn over(&self, tile: usize, x: f32, z: f32) -> Option<Made> {
        let (away, made) = self.nearest(tile, x, z)?;
        // Wider and narrower along the way, never from one step to the next.
        let worn = 0.008 * ground::noise(x * 1.5, z * 1.5, 31);
        (away < HALF[made as usize] + worn).then_some(made)
    }

    /// Whether a point is clear of every road, verge and all.
    pub fn is_clear(&self, terrain: &Terrain, x: f32, z: f32) -> bool {
        relief::tile_at(terrain, x, z)
            .and_then(|tile| self.nearest(tile, x, z))
            .is_none_or(|(away, _)| away > VERGE)
    }

    /// Where a foot or a wheel stands on the way: on the ground, or up on the deck of a bridge.
    pub fn stand(&self, terrain: &Terrain, at: Point) -> Point {
        let [x, y, z] = ground::stand(terrain, at);
        let up = self.spans.iter().map(|span| span.up(x, z, y));
        [x, up.fold(y, f32::max), z]
    }

    /// The way from one town to another by the roads there are, cutting across only where none
    /// goes. Nothing if the sea parts them.
    pub fn between(&self, terrain: &Terrain, from: usize, to: usize) -> Option<Way> {
        let (from, to) = (terrain.towns.get(from)?, terrain.towns.get(to)?);
        let mut trodden = vec![false; terrain.tiles.len()];
        for &tile in self.roads.iter().flat_map(|road| &road.tiles) {
            trodden[tile] = true;
        }
        let tiles = march::along(terrain, from.tile, to.tile, &trodden);
        (tiles.len() > 1).then(|| march::trodden(terrain, &tiles))
    }

    /// Changes when anything of the roads that is painted near this tile does.
    pub fn mark_of(&self, tile: usize) -> u64 {
        let near = self.near.get(tile).map_or(&[][..], |near| near);
        if near.is_empty() {
            return 0;
        }
        // In no order: a new road elsewhere may put these in another.
        near.iter().fold(1, |sum: u64, (a, b, made)| {
            let mut hasher = DefaultHasher::new();
            ([*a, *b].map(|p| p.map(f32::to_bits)), made).hash(&mut hasher);
            sum.wrapping_add(hasher.finish())
        })
    }
}

/// The roads of the island on show, worked out again only when the places they join change.
#[derive(Resource, Default)]
pub struct Paths(Option<(u32, Key, Arc<Roads>)>);

impl Paths {
    /// `game` tells one island from the next (`Sim::generation`).
    pub fn of(&mut self, game: u32, terrain: &Terrain, climate: &Climate) -> Arc<Roads> {
        let key = key(climate);
        match &self.0 {
            Some((of, known, roads)) if (*of, known) == (game, &key) => roads.clone(),
            _ => {
                let roads = Arc::new(Roads::of(terrain, climate));
                self.0 = Some((game, key, roads.clone()));
                roads
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_town_on_the_same_land_can_be_reached_by_road_and_none_goes_over_the_sea() {
        for seed in [7, 42, 99] {
            let terrain = Terrain::watersheds(seed);
            let climate = Climate::calm();
            let roads = Roads::of(&terrain, &climate);
            assert_eq!(roads, Roads::of(&terrain, &climate));
            for road in &roads.roads {
                for &tile in &road.tiles {
                    assert!(terrain.tiles[tile].elevation > terrain.sea_level);
                }
            }
            // Spreading from each town by road alone reaches whatever its feet could.
            for from in 0..terrain.towns.len() {
                let mut seen = BTreeSet::from([terrain.towns[from].tile]);
                loop {
                    let had = seen.len();
                    for road in &roads.roads {
                        if road.tiles.iter().any(|tile| seen.contains(tile)) {
                            seen.extend(&road.tiles);
                        }
                    }
                    if seen.len() == had {
                        break;
                    }
                }
                for to in &terrain.towns {
                    let walks =
                        !march::overland(&terrain, terrain.towns[from].tile, to.tile).is_empty();
                    assert_eq!(walks, seen.contains(&to.tile), "seed {seed}");
                }
            }
        }
    }

    #[test]
    fn a_road_has_a_bridge_wherever_it_meets_water() {
        let (mut crossings, mut raised) = (0, 0.0_f32);
        for seed in [7, 42, 99] {
            let terrain = Terrain::watersheds(seed);
            let roads = Roads::of(&terrain, &Climate::calm());
            crossings += roads.spans.len();
            for road in &roads.roads {
                for n in 0..(road.way.length() / 0.05) as usize {
                    let (at, _) = road.way.at(n as f32 * 0.05);
                    if ground::water(&terrain, at[0], at[2]) > 0.5 {
                        let near = roads
                            .spans
                            .iter()
                            .map(|s| (s.at[0] - at[0]).hypot(s.at[2] - at[2]) - 0.27 * s.scale)
                            .fold(f32::MAX, f32::min);
                        assert!(near < 0.12, "seed {seed}: wet feet {near} off a bridge");
                        let up =
                            roads.stand(&terrain, at)[1] - ground::level(&terrain, at[0], at[2]);
                        assert!((-1e-4..0.15).contains(&up), "{up} over the water");
                        raised = raised.max(up);
                    }
                }
                // Nobody walks up the bed of a river.
                let wet = |tile: usize| terrain.tiles[tile].freshwater != Freshwater::None;
                let long = road.tiles.windows(4).any(|t| t.iter().all(|&t| wet(t)));
                assert!(!long, "seed {seed}");
            }
        }
        println!("{crossings} bridges on three islands");
        assert!(raised > 0.04, "they cross on the deck");
        assert!(crossings > 0, "some road crosses some river");
    }

    #[test]
    fn a_road_follows_its_ends_and_goes_with_them() {
        let terrain = Terrain::watersheds(42);
        let mut climate = Climate::calm();
        climate.looks = [0; MAX_TOWNS];
        let first = Roads::of(&terrain, &climate);
        let on = |roads: &Roads, made| {
            let near = roads.near.iter().flatten();
            near.filter(|piece| piece.2 == made).count()
        };
        assert!(on(&first, Made::Trail) > 0 && on(&first, Made::Cart) == 0);
        // One town paving is not enough: a road is as good as its poorer end.
        // Only its way to its own fields follows it alone.
        climate.looks[0] = 2;
        let halls = |roads: &Roads| {
            let hall = |tile: Option<&usize>| terrain.towns.iter().any(|t| Some(&t.tile) == tile);
            let roads = roads.roads.iter().cloned();
            roads
                .filter(|road| hall(road.tiles.first()) && hall(road.tiles.last()))
                .collect::<Vec<_>>()
        };
        let one = Roads::of(&terrain, &climate);
        assert!(!halls(&first).is_empty());
        assert_eq!(halls(&one), halls(&first));
        climate.looks = [2; MAX_TOWNS];
        let paved = Roads::of(&terrain, &climate);
        assert!(on(&paved, Made::Paved) > 0 && on(&paved, Made::Trail) == 0);
        // The tiles it runs by are painted again, and only those.
        for tile in 0..terrain.tiles.len() {
            assert_eq!(
                first.mark_of(tile) == paved.mark_of(tile),
                first.near[tile].is_empty()
            );
        }
        climate.settled = [false; MAX_TOWNS];
        assert!(Roads::of(&terrain, &climate).roads.is_empty());
        // A hamlet has its path to town.
        let climate = Climate::calm();
        let hall = terrain.towns[0].tile;
        let tile = (0..terrain.tiles.len())
            .find(|&tile| {
                terrain.tiles[tile].town == 1
                    && terrain.tiles[tile].elevation > terrain.sea_level
                    && strata_sim::terrain::hex_distance(tile, hall, terrain.width) == 3
                    && !march::overland(&terrain, tile, hall).is_empty()
            })
            .unwrap();
        let mut with = climate;
        with.cleared[0] = tile as u32 + 1;
        let (without, with) = (Roads::of(&terrain, &climate), Roads::of(&terrain, &with));
        assert_eq!(with.roads.len(), without.roads.len() + 1);
        assert!(with
            .roads
            .iter()
            .any(|road| road.tiles.first() == Some(&tile)));
        let [x, z] = relief::center(&terrain, tile % terrain.width, tile / terrain.width);
        assert!(with.over(tile, x, z).is_some() && !with.is_clear(&terrain, x, z));
    }

    #[test]
    fn working_out_the_roads_is_quick_and_done_once() {
        let terrain = Terrain::watersheds(42);
        let climate = Climate::calm();
        let mut paths = Paths::default();
        let first = paths.of(1, &terrain, &climate);
        let mut winter = climate;
        winter.season = crate::seasons::Season::Winter;
        assert!(Arc::ptr_eq(&first, &paths.of(1, &terrain, &winter)));
        assert!(!Arc::ptr_eq(&first, &paths.of(2, &terrain, &climate)));
        let began = std::time::Instant::now();
        let _ = Roads::of(&terrain, &climate);
        println!("the roads of an island: {:?}", began.elapsed());
    }
}
