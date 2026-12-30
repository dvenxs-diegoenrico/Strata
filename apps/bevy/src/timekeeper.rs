//! The piece a living town keeps the hour by, on its plaza (`kit::clocks`): each shows the hour
//! the island is at. Only drawing.
use bevy::prelude::*;

use crate::dressing::PLAZA_EDGE;
use crate::kit::clocks;
use crate::library::{Cast, Copy, Library};
use crate::people::Folk;
use crate::scenery::{Builder, Houses, Point};
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// At the front of the plaza, between the well and the bench.
const ANGLE: f32 = 1.5;

/// Where a town's timepiece stands.
pub fn spot(hall: Point) -> Point {
    [
        hall[0] + ANGLE.cos() * PLAZA_EDGE,
        hall[1],
        hall[2] + ANGLE.sin() * PLAZA_EDGE,
    ]
}

/// Marks the timepieces.
#[derive(Component, Clone)]
pub struct Timepiece;

pub struct TimekeeperPlugin;

impl Plugin for TimekeeperPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_timepieces
                .run_if(resource_exists::<Matte>)
                .run_if(resource_exists::<Folk>)
                .after(crate::people::show_people),
        );
    }
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_timepieces(
    mut commands: Commands,
    sim: Res<Sim>,
    folk: Res<Folk>,
    clock: Res<SimClock>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cast: Local<Cast>,
    mut shown: Local<Option<(u32, u32, u32, Vec<usize>)>>,
) {
    let world = sim.world();
    let (Some(campaign), Some(paints)) = (world.campaign(), paints) else {
        return;
    };
    let hour = u32::from(clock.minute() / 60);
    let towns: Vec<usize> = folk.lived.keys().copied().collect();
    let now = Some((sim.generation(), campaign.day(), hour, towns));
    if *shown == now {
        return;
    }
    *shown = now;
    let houses = (!folk.lived.is_empty()).then(|| Houses::of(world));
    let mut wanted = Vec::new();
    for (&town, lived) in &folk.lived {
        let look = houses.as_ref().map_or(0, |h| h.halls[town].look);
        let shape = library.shape(&mut meshes, &format!("clock/{look}/{hour}"), || {
            let mut b = Builder::new(&paints.0);
            clocks::draw(&mut b, look, hour);
            b.mesh
        });
        if let Some(shape) = shape {
            wanted.push(Copy::at(shape, spot(lived.spots.hall), 0.0, 1.0));
        }
    }
    cast.show(&mut commands, &Timepiece, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;

    #[test]
    fn every_era_has_a_timepiece_that_tells_the_hour_apart() {
        let palette = Palette::load().unwrap();
        for look in 0..crate::kit::forms::LOOKS {
            let at = |hour| {
                let mut b = Builder::new(&palette);
                clocks::draw(&mut b, look, hour);
                assert!(b.missing.take().is_empty(), "{look}");
                b.mesh
            };
            // The bell looks the same all day: it is heard, not read.
            assert_eq!(at(9) != at(12), look != 2, "{look}");
        }
    }
}
