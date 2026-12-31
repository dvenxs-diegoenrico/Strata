//! What people have in their hands on the map: the good their plan says they carry, beside them,
//! walking or standing. Only drawing: it reads the plan and writes nothing.
use std::collections::BTreeMap;

use bevy::prelude::*;
use strata_sim::routine::Stop;

use crate::kit::{self, carry, motion};
use crate::library::{Cast, Copy, Library};
use crate::people::{stepped, Errand, Folk};
use crate::scenery::{Builder, Houses, Point};
use crate::seats::hour::in_hand;
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// How far to the side of somebody their load hangs, and how high the model's ground is set.
const ASIDE: f32 = 0.02;
const RAISE: f32 = 0.004;

/// What somebody holds: on the way, what the stop ahead says they bring; standing, what they hold
/// where they are.
pub fn load(stops: &[Stop], minute: u16, walking: bool) -> Option<carry::Good> {
    let next = stops.partition_point(|stop| stop.from <= minute);
    let stop = if walking {
        stops.get(next).or_else(|| stops.last())
    } else {
        stops.get(next.checked_sub(1)?)
    }?;
    in_hand(stop.carrying?)
}

/// Where the load hangs beside somebody who looks `toward` (x, z), and how it is turned.
pub fn beside(at: Point, toward: [f32; 2]) -> (Point, f32) {
    let long = toward[0].hypot(toward[1]);
    let [x, z] = if long > 1e-4 {
        [toward[0] / long, toward[1] / long]
    } else {
        [0.0, 1.0]
    };
    (
        [at[0] - z * ASIDE, at[1] + RAISE, at[2] + x * ASIDE],
        -x.atan2(z),
    )
}

/// Marks a load on the map.
#[derive(Component, Clone)]
pub struct Load;

pub struct CarriedPlugin;

impl Plugin for CarriedPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_loads
                .run_if(resource_exists::<Matte>)
                .run_if(resource_exists::<Folk>)
                .after(crate::people::show_people),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn show_loads(
    mut commands: Commands,
    sim: Res<Sim>,
    folk: Res<Folk>,
    clock: Res<SimClock>,
    time: Res<Time>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cast: Local<Cast>,
    mut shown: Local<Option<(u32, u32, u16, usize)>>,
) {
    let world = sim.world();
    let (Some(_), Some(paints)) = (world.campaign(), paints) else {
        return;
    };
    let step = motion::step_at(stepped(time.elapsed_secs()));
    let now = (sim.generation(), step, clock.minute(), folk.lived.len());
    if *shown == Some(now) {
        return;
    }
    *shown = Some(now);
    let mut wanted = Vec::new();
    let minute = clock.hour * 60.0;
    let houses = (!folk.lived.is_empty()).then(|| Houses::of(world));
    let mut looks = BTreeMap::new();
    for (&town, lived) in &folk.lived {
        let look = *looks
            .entry(town)
            .or_insert_with(|| houses.as_ref().map_or(0, |h| h.halls[town].look));
        for plan in lived.plans(minute) {
            let (at, toward, walking) = match plan.errand {
                Errand::Goes { at, heading, .. } => (at, [heading[0], heading[2]], true),
                Errand::Stay { at, facing, .. } => {
                    (at, [facing[0] - at[0], facing[2] - at[2]], false)
                }
                _ => continue,
            };
            let Some(stops) = lived.plan.of(plan.id) else {
                continue;
            };
            let Some(good) = load(stops, clock.minute(), walking) else {
                continue;
            };
            let id = kit::forms::in_look(good.model(), look);
            let shape = library.shape(&mut meshes, &format!("load/{id}"), || {
                let mut b = Builder::new(&paints.0);
                if let Some(model) = kit::find(id) {
                    (model.build)(&mut b);
                }
                b.mesh
            });
            if let Some(shape) = shape {
                let (place, yaw) = beside(at, toward);
                wanted.push(Copy::at(shape, place, yaw, 1.0));
            }
        }
    }
    cast.show(&mut commands, &Load, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::demo_world::World;

    #[test]
    fn a_load_is_what_the_plan_says_they_hold() {
        let mut world =
            World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..40 {
            world.advance_day();
        }
        let day = strata_sim::routine::town_day(&world, 0);
        let mut held = 0;
        for (_, stops) in &day.people {
            for (n, stop) in stops.iter().enumerate() {
                let good = stop.carrying.and_then(in_hand);
                assert_eq!(load(stops, stop.from, false), good);
                // On the way there they already have it.
                if let Some(before) = n.checked_sub(1).map(|n| &stops[n]) {
                    assert_eq!(load(stops, before.from, true), good);
                }
                held += usize::from(good.is_some());
            }
        }
        assert!(held > 0, "a town's day moves things");
    }

    #[test]
    fn it_hangs_at_the_side_of_the_way_they_go() {
        let (at, _) = beside([1.0, 0.0, 1.0], [0.0, 1.0]);
        assert!((at[0] - 0.98).abs() < 1e-5 && (at[2] - 1.0).abs() < 1e-5);
    }
}
