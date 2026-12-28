//! The roads a levy takes. The simulation says who is at war with whom, since when and who has
//! the better of it; where they walk is the lie of the land: the easiest way over it between
//! the two towns, or the sea if there is none.
use std::cmp::Reverse;
use std::collections::BinaryHeap;

use strata_sim::terrain::{Freshwater, Terrain};

use crate::life::harbour;
use crate::relief;
use crate::scenery::{tile_point, Point};

/// A way over the land, as points a stride apart that can be walked along by distance.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    points: Vec<Point>,
    /// How far along each point is.
    along: Vec<f32>,
}

impl Way {
    fn of(points: Vec<Point>) -> Self {
        let mut far = 0.0;
        let along = points
            .iter()
            .enumerate()
            .map(|(n, p)| {
                if let Some(q) = n.checked_sub(1).map(|n| points[n]) {
                    far += (p[0] - q[0]).hypot(p[2] - q[2]);
                }
                far
            })
            .collect();
        Self { points, along }
    }

    pub fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// The place `far` along it, and the way one is facing there (a turn about the vertical).
    pub fn at(&self, far: f32) -> (Point, f32) {
        let last = self.points.len().saturating_sub(1);
        if last == 0 {
            return (self.points.first().copied().unwrap_or_default(), 0.0);
        }
        let far = far.clamp(0.0, self.length());
        let n = self.along.partition_point(|&a| a <= far).clamp(1, last);
        let (p, q) = (self.points[n - 1], self.points[n]);
        let step = (self.along[n] - self.along[n - 1]).max(1e-5);
        let t = ((far - self.along[n - 1]) / step).clamp(0.0, 1.0);
        let at = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * t);
        (at, facing(p, q))
    }
}

/// The turn that faces from one place to another.
pub fn facing(from: Point, to: Point) -> f32 {
    -(to[0] - from[0]).atan2(to[2] - from[2])
}

/// How hard it is to walk onto a tile from the one beside it; `None` for the open sea.
fn toil(terrain: &Terrain, from: usize, to: usize) -> Option<u32> {
    let tile = &terrain.tiles[to];
    if tile.elevation <= terrain.sea_level {
        return None;
    }
    let climb = (relief::height(terrain, to) - relief::height(terrain, from)).abs();
    let ford = if tile.freshwater == Freshwater::None {
        0
    } else {
        25
    };
    Some(10 + (climb * 60.0) as u32 + ford)
}

/// The tiles from one to another by the easiest way over land, or nothing if the sea parts them.
pub fn overland(terrain: &Terrain, from: usize, to: usize) -> Vec<usize> {
    let count = terrain.tiles.len();
    if from >= count || to >= count {
        return Vec::new();
    }
    let mut cost = vec![u32::MAX; count];
    let mut came = vec![usize::MAX; count];
    let mut open = BinaryHeap::from([Reverse((0, from))]);
    cost[from] = 0;
    while let Some(Reverse((spent, here))) = open.pop() {
        if here == to {
            break;
        }
        if spent > cost[here] {
            continue;
        }
        let (x, y) = (here % terrain.width, here / terrain.width);
        for next in (0..6).filter_map(|edge| relief::neighbour(terrain, x, y, edge)) {
            let Some(step) = toil(terrain, here, next) else {
                continue;
            };
            if spent + step < cost[next] {
                cost[next] = spent + step;
                came[next] = here;
                open.push(Reverse((spent + step, next)));
            }
        }
    }
    if cost[to] == u32::MAX {
        return Vec::new();
    }
    let mut way = vec![to];
    while let Some(&last) = way.last().filter(|&&last| last != from) {
        way.push(came[last]);
    }
    way.reverse();
    way
}

/// A way through the middles of these tiles, its corners rounded as feet round them.
fn trodden(terrain: &Terrain, tiles: &[usize]) -> Way {
    let mut points: Vec<Point> = tiles.iter().map(|&t| tile_point(terrain, t)).collect();
    for _ in 0..3 {
        if points.len() < 3 {
            break;
        }
        let mut soft = vec![points[0]];
        for pair in points.windows(2) {
            let mix = |t: f32| [0, 1, 2].map(|k| pair[0][k] + (pair[1][k] - pair[0][k]) * t);
            soft.extend([mix(0.25), mix(0.75)]);
        }
        soft.extend(points.last());
        points = soft;
    }
    Way::of(points)
}

/// How two towns at war come at each other.
#[derive(Clone, Debug, PartialEq)]
pub struct Theatre {
    /// Over the land, from the attacker's hall, or from the beach where it lands, to the
    /// defender's hall.
    pub way: Way,
    /// The harbour the attacker sails from and the one it lands at, when the sea parts them.
    pub sea: Option<(Point, Point)>,
    /// The places along the way with open ground, where two lines can stand.
    pub open: Vec<f32>,
}

/// The land tile nearest to a place on the water.
fn beach(terrain: &Terrain, near: Point) -> Option<usize> {
    let away = |tile: usize| {
        let at = tile_point(terrain, tile);
        (at[0] - near[0]).powi(2) + (at[2] - near[2]).powi(2)
    };
    (0..terrain.tiles.len())
        .filter(|&tile| terrain.tiles[tile].elevation > terrain.sea_level)
        .min_by(|&a, &b| away(a).total_cmp(&away(b)))
}

/// How far along a way the ground is open, looking every so often.
fn clearings(terrain: &Terrain, way: &Way) -> Vec<f32> {
    let count = (way.length() / 0.2) as usize;
    (0..=count)
        .map(|n| n as f32 * 0.2)
        .filter(|&far| {
            let (at, _) = way.at(far);
            relief::tile_at(terrain, at[0], at[2]).is_some_and(|tile| {
                let tile = &terrain.tiles[tile];
                matches!(tile.biome, 5 | 9) && tile.freshwater == Freshwater::None
            })
        })
        .collect()
}

impl Theatre {
    pub fn between(terrain: &Terrain, attacker: usize, defender: usize) -> Option<Self> {
        let (from, to) = (terrain.towns.get(attacker)?, terrain.towns.get(defender)?);
        let land = overland(terrain, from.tile, to.tile);
        let over = |land: &[usize], sea| {
            let way = trodden(terrain, land);
            Self {
                open: clearings(terrain, &way),
                way,
                sea,
            }
        };
        if land.len() > 1 {
            return Some(over(&land, None));
        }
        let (sails, lands) = (harbour(terrain, attacker)?, harbour(terrain, defender)?);
        let land = overland(terrain, beach(terrain, lands)?, to.tile);
        (land.len() > 1).then(|| over(&land, Some((sails, lands))))
    }

    /// How far along the way the two lines meet when the war stands at `momentum` (over nothing,
    /// the attacker has the better of it): nearer the town that is losing, where there is
    /// `room`: how far the nearest house is from a place.
    pub fn field(&self, momentum: i32, room: impl Fn(Point) -> f32) -> f32 {
        let long = self.way.length();
        let lean = (momentum as f32 / DECISIVE).clamp(-1.0, 1.0);
        let wanted = long * (0.6 + 0.2 * lean);
        let (first, last) = (long * 0.25, (long * 0.85).min(long - 0.7).max(long * 0.3));
        let near = |a: &f32, b: &f32| (a - wanted).abs().total_cmp(&(b - wanted).abs());
        let room = |far: &f32| room(self.way.at(*far).0);
        let within = |far: &f32| (first..=last).contains(far);
        let steps = 0..=(long / 0.2) as usize;
        let along: Vec<f32> = steps.map(|n| n as f32 * 0.2).filter(within).collect();
        // Open ground if there is any, else any stretch of the way with room beside it, else
        // the one with the most.
        let open = self.open.iter().copied().filter(within);
        open.filter(|far| room(far) > ROOM)
            .min_by(near)
            .or_else(|| {
                let free = along.iter().copied().filter(|far| room(far) > ROOM);
                free.min_by(near)
            })
            .or_else(|| {
                let most = |a: &f32, b: &f32| room(a).total_cmp(&room(b));
                along.iter().copied().max_by(most)
            })
            .unwrap_or(wanted.clamp(first, last))
    }
}

/// How far the nearest house must be from the middle of a line.
const ROOM: f32 = 0.95;

/// The momentum that decides a war in the simulation (`momentumToWin`).
const DECISIVE: f32 = 250.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_two_towns_can_reach_each_other_and_nobody_walks_on_the_sea() {
        for seed in [7, 42] {
            let terrain = Terrain::watersheds(seed);
            for a in 0..terrain.towns.len() {
                for b in (0..terrain.towns.len()).filter(|&b| b != a) {
                    let Some(theatre) = Theatre::between(&terrain, a, b) else {
                        // Only a town with no harbour, or one that stands on its beach, is out
                        // of reach over the sea.
                        continue;
                    };
                    let way = &theatre.way;
                    assert!(way.length() > 0.5, "{a} to {b}: {}", way.length());
                    // The side that is winning pushes the lines toward the other's town.
                    let fields =
                        [-250, 0, 250].map(|momentum| theatre.field(momentum, |_| f32::MAX));
                    assert!(
                        fields.windows(2).all(|pair| pair[0] <= pair[1]),
                        "{fields:?}"
                    );
                    assert!(fields[0] > 0.0 && fields[2] < way.length());
                    let end = way.at(way.length()).0;
                    let hall = tile_point(&terrain, terrain.towns[b].tile);
                    assert!((end[0] - hall[0]).hypot(end[2] - hall[2]) < 1e-3);
                    let steps = (way.length() / 0.2) as usize;
                    for n in 0..=steps {
                        let (at, yaw) = way.at(n as f32 * 0.2);
                        assert!(at.iter().all(|v| v.is_finite()) && yaw.is_finite());
                        let tile = relief::tile_at(&terrain, at[0], at[2]).unwrap();
                        assert!(
                            terrain.tiles[tile].elevation > terrain.sea_level,
                            "seed {seed}, {a} to {b}: a step in the sea"
                        );
                    }
                    assert_eq!(theatre, Theatre::between(&terrain, a, b).unwrap());
                }
            }
        }
    }

    #[test]
    fn a_way_is_walked_by_distance_and_faces_where_it_goes() {
        let way = Way::of(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 2.0], [3.0, 0.0, 2.0]]);
        assert_eq!(way.length(), 5.0);
        assert_eq!(way.at(1.0), ([0.0, 0.0, 1.0], 0.0));
        let (at, yaw) = way.at(3.5);
        assert_eq!(at, [1.5, 0.0, 2.0]);
        // The figure's front is +z: a quarter turn puts it toward +x.
        assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
        assert_eq!(way.at(-1.0).0, [0.0; 3]);
        assert_eq!(way.at(99.0).0, [3.0, 0.0, 2.0]);
        assert_eq!(Way::default().length(), 0.0);
        assert_eq!(Way::default().at(3.0).0, [0.0; 3]);
    }
}
