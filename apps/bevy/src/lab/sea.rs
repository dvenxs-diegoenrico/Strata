//! What moves on the water around a model island: the ships of its trade, the boats of its shores
//! and the gulls.
use bevy::math::Vec3;
use strata_sim::demo_world::World;

use crate::kit::motion;

use super::folk::{chance, Figure};
use super::plots::Plots;

/// How much bigger than life a ship is drawn.
const SHIPS: f32 = 13.0;
/// Tiles a ship sails in a second.
const SAIL: f32 = 4.5;
/// Sailings of the last month for each ship on a way, and the most ships on it.
const SAILINGS: u32 = 3;
const FLEET: u32 = 4;

/// The ships on their way: so many on each route as sailed it in the last month. A voyage of the
/// simulation lasts two or three days, too short to be seen, so what is shown is the traffic.
pub fn ships(
    plots: &Plots,
    sailings: impl IntoIterator<Item = ((usize, usize), u32)>,
    seconds: f32,
) -> Vec<Figure> {
    let mut out = Vec::new();
    for ((from, to), count) in sailings {
        let ships = count.div_ceil(SAILINGS).min(FLEET);
        let trip = plots.length(from, to) / SAIL;
        for n in 0..ships {
            let start = n as f32 / ships as f32 + chance(from, to as u32, 6);
            let done = (seconds / trip.max(1.0) + start).fract();
            let Some((at, way)) = plots.at_sea(from, to, done) else {
                continue;
            };
            out.push(Figure {
                model: "prop_fishing_boat",
                step: motion::step_at(seconds + n as f32),
                at,
                // Ships are drawn along x.
                yaw: -way.z.atan2(way.x),
                scale: SHIPS,
            });
        }
    }
    out
}

/// The boats of a fishing shore, and the gulls over it, while somebody lives there.
pub fn shore_life(world: &World, plots: &Plots, seconds: f32) -> Vec<Figure> {
    let mut out = Vec::new();
    for (town, water) in plots.towns.iter().enumerate() {
        if world
            .towns()
            .get(town)
            .is_none_or(|town| town.population == 0)
        {
            continue;
        }
        let water = water.harbour.unwrap_or(plots.quays[town]);
        let turn = seconds * 0.25 + town as f32 * 1.7;
        out.push(Figure {
            model: "prop_rowboat",
            step: motion::step_at(seconds + town as f32),
            at: water + Vec3::new(turn.cos() * 0.7, 0.05, turn.sin() * 0.5),
            yaw: turn.sin() * 0.3,
            scale: SHIPS,
        });
        for n in 0..2 {
            let (at, yaw) = crate::life::gull_at(water.to_array(), n, seconds);
            let around = (Vec3::from_array(at) - water) * Vec3::new(5.0, 6.0, 5.0);
            out.push(Figure {
                model: "nature_gull",
                step: motion::step_at(seconds + n as f32 * 0.4),
                at: water + around,
                yaw: -yaw,
                scale: SHIPS,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seasons::Climate;
    use crate::sim::Sim;

    #[test]
    fn more_trade_puts_more_ships_at_sea() {
        let sim = Sim::new(42);
        let world = sim.world();
        let plots = Plots::of(world.campaign().unwrap().terrain(), &Climate::of(world));
        let route = (0..5)
            .flat_map(|a| (0..5).map(move |b| (a, b)))
            .find(|&(a, b)| plots.at_sea(a, b, 0.5).is_some())
            .unwrap();
        assert!(ships(&plots, [], 1.0).is_empty());
        let (few, many) = (
            ships(&plots, [(route, 2)], 1.0),
            ships(&plots, [(route, 9)], 1.0),
        );
        assert_eq!((few.len(), many.len()), (1, 3));
    }
}
