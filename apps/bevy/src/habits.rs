//! Animals with habits, each set off by what the plan says is going on: gulls wheel over the shore
//! while somebody fishes there, a cat waits by the stall fish is sold from, and a dog keeps with
//! whoever minds the herd. Set dressing, like the hens in a yard: no rule knows of them.
use std::f32::consts::TAU;

use bevy::prelude::*;
use strata_sim::routine::{now, Doing, Good, Now, Place, TownDay};

use crate::kit::{self, motion};
use crate::library::{Cast, Copy, Library};
use crate::people::{living, stepped, Errand, Folk};
use crate::scenery::{Builder, Point};
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// Whether somebody is fishing from the shore or the dock.
pub fn fishers_out(day: &TownDay, minute: u16) -> bool {
    day.people.iter().any(|(_, stops)| {
        matches!(now(stops, minute), Some(Now::At(stop))
            if matches!(stop.doing, Doing::Fish | Doing::Sail)
                && matches!(stop.place, Place::Shore | Place::Dock | Place::Sea))
    })
}

/// Whether fish is sold from a keeper's stall today and it is open now.
pub fn fish_on_sale(day: &TownDay, keeper: usize, minute: u16) -> bool {
    let stall = Place::Stall(keeper);
    day.open(stall, minute).is_some()
        && day
            .handovers
            .iter()
            .any(|h| h.good == Good::Fish && h.from == keeper && h.place == stall)
}

/// Where the nth gull over a point is at a second, and the way it heads: a slow ring, each bird at
/// its own height.
pub fn gull(over: Point, nth: usize, seconds: f32) -> (Point, f32) {
    let turn = seconds * (0.5 + 0.12 * nth as f32) + nth as f32 * TAU / 3.0;
    let out = 0.16 + 0.05 * nth as f32;
    let at = [
        over[0] + turn.cos() * out,
        over[1] + 0.2 + 0.035 * nth as f32,
        over[2] + turn.sin() * out,
    ];
    (at, turn)
}

/// Marks an animal on the map that the plan brought out.
#[derive(Component, Clone)]
pub struct Habit;

pub struct HabitsPlugin;

impl Plugin for HabitsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_habits
                .run_if(resource_exists::<Matte>)
                .run_if(resource_exists::<Folk>)
                .after(crate::people::show_people),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn show_habits(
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
    let (Some(_), Some(paints)) = (sim.world().campaign(), paints) else {
        return;
    };
    let seconds = stepped(time.elapsed_secs());
    let step = motion::step_at(seconds);
    let drawing = (sim.generation(), step, clock.minute(), folk.lived.len());
    if *shown == Some(drawing) {
        return;
    }
    *shown = Some(drawing);
    let minute = clock.minute();
    // The model, where, and which way it faces.
    let mut animals: Vec<(&'static str, Point, f32)> = Vec::new();
    for lived in folk.lived.values() {
        if fishers_out(&lived.plan, minute) {
            if let Some((shore, _)) = lived.spots.at(Place::Shore) {
                for nth in 0..3 {
                    let (at, yaw) = gull(shore, nth, seconds);
                    animals.push(("nature_gull", at, yaw));
                }
            }
        }
        for (nth, &keeper) in lived.spots.stalls.iter().enumerate() {
            if fish_on_sale(&lived.plan, keeper, minute) {
                let (at, _) = living::stall_spot(lived.spots.hall, nth);
                let hall = lived.spots.hall;
                // In front of the counter, looking up at it.
                let out = [at[0] - hall[0], at[2] - hall[2]];
                let long = out[0].hypot(out[1]).max(1e-4);
                let sits = [
                    at[0] - out[0] / long * 0.07 + 0.03,
                    at[1],
                    at[2] - out[1] / long * 0.07,
                ];
                animals.push(("animal_cat", sits, -(out[0]).atan2(out[1])));
            }
        }
        for plan in lived.plans(clock.hour * 60.0) {
            let herding = lived.plan.of(plan.id).is_some_and(|stops| {
                matches!(now(stops, minute), Some(Now::At(stop)) if stop.doing == Doing::Herd)
                    || matches!(now(stops, minute), Some(Now::Between { to, .. })
                        if to.doing == Doing::Herd)
            });
            if !herding {
                continue;
            }
            match plan.errand {
                Errand::Goes { at, heading, .. } => {
                    let long = heading[0].hypot(heading[2]).max(1e-4);
                    let behind = [
                        at[0] - heading[0] / long * 0.07,
                        at[1],
                        at[2] - heading[2] / long * 0.07,
                    ];
                    let yaw = -(heading[0]).atan2(heading[2]);
                    animals.push(("animal_dog_walking", behind, yaw));
                }
                Errand::Stay { at, .. } => {
                    animals.push(("animal_dog", [at[0] + 0.06, at[1], at[2] + 0.02], -0.7));
                }
                _ => {}
            }
        }
    }
    let wanted: Vec<Copy> = animals
        .into_iter()
        .filter_map(|(id, at, yaw)| {
            // Only what moves is drawn anew at each step.
            let moves = step % 12;
            let name = format!("habit/{id}/{moves}");
            let shape = library.shape(&mut meshes, &name, || {
                let mut b = Builder::new(&paints.0);
                b.step = Some(moves);
                if let Some(model) = kit::find(id) {
                    (model.build)(&mut b);
                }
                b.mesh
            })?;
            Some(Copy::at(shape, at, yaw, 1.0))
        })
        .collect();
    cast.show(&mut commands, &Habit, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::routine::{Handover, Opening};

    #[test]
    fn the_cat_comes_only_to_an_open_stall_that_sells_fish() {
        let stall = Place::Stall(3);
        let mut day = TownDay {
            openings: vec![Opening {
                place: stall,
                keeper: 3,
                from: 600,
                until: 700,
            }],
            ..TownDay::default()
        };
        assert!(!fish_on_sale(&day, 3, 650), "it sells something else");
        day.handovers.push(Handover {
            minute: 660,
            good: Good::Fish,
            from: 3,
            to: 4,
            place: stall,
            amount: None,
            source: None,
        });
        assert!(fish_on_sale(&day, 3, 650));
        assert!(!fish_on_sale(&day, 3, 800), "shut");
    }

    #[test]
    fn gulls_wheel_above_the_shore_and_apart_from_each_other() {
        let over = [1.0, 0.0, 1.0];
        let (a, _) = gull(over, 0, 3.0);
        let (b, _) = gull(over, 1, 3.0);
        assert!(a[1] > 0.1 && b[1] > a[1]);
        assert_ne!(a, gull(over, 0, 4.0).0);
    }
}
