//! Where people stand at each place: at its door, in the queue before it, sitting by its wall or
//! behind its counter; and where the stalls of a town are set up on its plaza. Pure: every spot is
//! on land and outside the walls, and no two are the same.
use strata_sim::terrain::Terrain;

use crate::relief;
use crate::scenery::Point;

/// The least two people stand apart.
pub const APART: f32 = 0.034;
/// The stalls a plaza has room for.
pub const STALLS: usize = 8;

/// A building as people stand around it: where it is, how it is turned and drawn, how far it
/// reaches from its middle (x and z, at full size) and where along its front the door is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Site {
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
    pub half: [f32; 2],
    pub door: f32,
}

/// How far out from the wall one stands at a door or sits against it.
const AT_WALL: f32 = 0.022;
/// How far out the queue begins, and its step.
const QUEUE: f32 = 0.07;
const STEP: f32 = 0.045;

/// Where the stalls stand round the hall, by the angle: between the well, the bench, the old
/// market table and the lamp (`dressing::plaza_of`), leaving the way to the hall's door clear.
const PITCHES: [f32; STALLS] = [2.9, 4.35, 0.05, 1.95, 4.75, 3.4, 1.05, 5.75];
const PITCH: f32 = 0.47;

/// A point of a frame that stands at `at` turned by `yaw`, as `kit::place` turns a model.
fn out(at: Point, yaw: f32, x: f32, z: f32) -> Point {
    let (sin, cos) = yaw.sin_cos();
    [at[0] + x * cos - z * sin, at[1], at[2] + x * sin + z * cos]
}

fn land(terrain: &Terrain, p: Point) -> bool {
    relief::tile_at(terrain, p[0], p[2])
        .is_some_and(|tile| terrain.tiles[tile].elevation > terrain.sea_level)
}

/// The `n`th of the places of a site that are on land, out of `places` given in its own frame.
fn nth(
    terrain: &Terrain,
    site: &Site,
    places: impl Iterator<Item = [f32; 2]>,
    n: usize,
) -> Option<Point> {
    places
        .map(|[x, z]| out(site.at, site.yaw, x, z))
        .filter(|&p| land(terrain, p))
        .nth(n)
}

impl Site {
    /// The front wall and the door along it, at the size the building is drawn.
    fn front(&self) -> (f32, f32) {
        (self.door * self.scale, self.half[1] * self.scale)
    }
}

/// The place in front of the door, where whoever arrives stands.
pub fn door(terrain: &Terrain, site: &Site) -> Option<Point> {
    let (x, z) = site.front();
    nth(terrain, site, std::iter::once([x, z + AT_WALL]), 0)
}

/// The `n`th in the queue before the door, the first nearest it: straight out for four, then
/// bending to one side and, where that is water, to the other.
pub fn queue(terrain: &Terrain, site: &Site, n: usize) -> Option<Point> {
    let (x, z) = site.front();
    let straight = (0..4).map(move |k| [x, z + QUEUE + STEP * k as f32]);
    let bend = z + QUEUE + STEP * 3.0;
    let sides = [1.0, -1.0]
        .into_iter()
        .flat_map(move |side| (1..9).map(move |k| [x + side * STEP * k as f32, bend]));
    nth(terrain, site, straight.chain(sides), n)
}

/// The `n`th place to sit along the front wall, clear of the door.
pub fn seat(terrain: &Terrain, site: &Site, n: usize) -> Option<Point> {
    let (x, z) = site.front();
    let along = (0..6).flat_map(move |k| {
        let away = 0.055 + STEP * k as f32;
        [[x - away, z + AT_WALL], [x + away, z + AT_WALL]]
    });
    nth(terrain, site, along, n)
}

/// Where the `n`th stall of the town is set up around the hall, and how it is turned: its counter
/// toward the middle of the plaza.
pub fn stall(hall: Point, n: usize) -> Option<(Point, f32)> {
    let angle = *PITCHES.get(n)?;
    let at = [
        hall[0] + PITCH * angle.cos(),
        hall[1],
        hall[2] + PITCH * angle.sin(),
    ];
    Some((at, -(hall[0] - at[0]).atan2(hall[2] - at[2])))
}

/// Behind the counter of a stall.
pub fn keeper((at, yaw): (Point, f32)) -> Point {
    out(at, yaw, 0.0, -0.06)
}

/// The `n`th of those buying at a stall: the first at the counter, the rest behind and then to
/// one side.
pub fn buyer((at, yaw): (Point, f32), n: usize) -> Point {
    let back = n.min(2) as f32;
    let side = n.saturating_sub(2) as f32;
    out(at, yaw, 0.042 * side, 0.072 + 0.042 * back)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::openings::{front_of, KEPT};
    use crate::palette::Palette;
    use crate::seasons::Climate;
    use crate::sim::Sim;
    use crate::yard::{self, Yard, Yards};

    fn apart(a: Point, b: Point) -> f32 {
        (a[0] - b[0]).hypot(a[2] - b[2])
    }

    fn on_land(terrain: &Terrain, p: Point) -> bool {
        crate::relief::tile_at(terrain, p[0], p[2])
            .is_some_and(|tile| terrain.tiles[tile].elevation > terrain.sea_level)
    }

    /// Inside the walls of a site, in its own frame.
    fn inside(site: &Site, p: Point) -> bool {
        let (sin, cos) = site.yaw.sin_cos();
        let (dx, dz) = (p[0] - site.at[0], p[2] - site.at[2]);
        let (x, z) = (dx * cos + dz * sin, dz * cos - dx * sin);
        x.abs() < site.half[0] * site.scale && z.abs() < site.half[1] * site.scale
    }

    #[test]
    fn people_stand_on_land_outside_the_walls_and_one_to_a_spot() {
        let palette = Palette::load().unwrap();
        let sim = Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let climate = Climate::of(world);
        let houses = crate::scenery::Houses::of(world);
        let yards = Yards::everywhere(Yard::FULL);
        let spots = yard::spots(terrain, &palette, &climate, &houses, &yards);
        let kept: Vec<_> = spots
            .into_iter()
            .filter(|spot| KEPT.contains(&spot.building))
            .collect();
        assert!(kept.len() > 10, "{}", kept.len());
        for spot in kept {
            let front = front_of(&palette, spot.model).unwrap();
            let site = Site {
                at: spot.at,
                yaw: spot.yaw,
                scale: spot.scale,
                half: front.half,
                door: front.door.x,
            };
            let mut all = vec![door(terrain, &site).expect("a door to stand at")];
            all.extend((0..8).filter_map(|n| queue(terrain, &site, n)));
            all.extend((0..4).filter_map(|n| seat(terrain, &site, n)));
            assert!(all.len() >= 8, "{}: only {} places", spot.model, all.len());
            for (n, &p) in all.iter().enumerate() {
                assert!(on_land(terrain, p), "{} {n}: in the water", spot.model);
                assert!(!inside(&site, p), "{} {n}: inside the walls", spot.model);
                for &q in &all[n + 1..] {
                    assert!(apart(p, q) >= APART, "{}: two on one spot", spot.model);
                }
            }
            // The queue grows away from the door.
            let first = queue(terrain, &site, 0).unwrap();
            let third = queue(terrain, &site, 2).unwrap();
            assert!(apart(third, all[0]) > apart(first, all[0]));
        }
    }

    #[test]
    fn stalls_ring_the_plaza_clear_of_each_other_and_of_its_furniture() {
        let hall = [3.0, 0.5, -2.0];
        let stalls: Vec<(Point, f32)> = (0..STALLS).map(|n| stall(hall, n).unwrap()).collect();
        assert_eq!(stall(hall, STALLS), None);
        for (n, &(at, _)) in stalls.iter().enumerate() {
            let away = apart(at, hall);
            assert!((0.38..0.56).contains(&away), "{n}: {away}");
            for &(other, _) in &stalls[n + 1..] {
                assert!(apart(at, other) > 0.15, "{n}");
            }
            for (_, angle) in crate::dressing::plaza_of(crate::seasons::Season::Summer, 1) {
                let edge = crate::dressing::PLAZA_EDGE;
                let thing = [
                    hall[0] + edge * angle.cos(),
                    hall[1],
                    hall[2] + edge * angle.sin(),
                ];
                assert!(apart(at, thing) > 0.11, "{n} stands on the furniture");
            }
            // The keeper is behind the counter and the buyers are toward the middle.
            let behind = keeper(stalls[n]);
            let first = buyer(stalls[n], 0);
            assert!(apart(behind, hall) > away && apart(first, hall) < away);
            assert!(apart(buyer(stalls[n], 1), first) >= APART);
            assert!(apart(behind, first) >= APART);
        }
    }
}
