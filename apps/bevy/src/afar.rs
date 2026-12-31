//! What stands a little way off a living town: the boats of whoever the plan has out on the water,
//! and the graves of its dead where the plan has people go to them (`living::graveyard_spot`).
//! Only drawing: it reads the game and the plan and writes nothing.
use bevy::prelude::*;
use strata_sim::routine::{now, Doing, Now, Place, TownDay};

use crate::ground;
use crate::kit;
use crate::library::{Cast, Copy, Library};
use crate::people::{living, Folk};
use crate::relief;
use crate::scenery::{Builder, Houses, Point};
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// More graves than this would be a field of them: the oldest have sunk into the grass.
const GRAVES: usize = 24;
const ACROSS: usize = 6;

/// Who is out in a boat at a minute.
pub fn at_sea(day: &TownDay, minute: u16) -> Vec<usize> {
    day.people
        .iter()
        .filter(|(_, stops)| {
            matches!(now(stops, minute), Some(Now::At(stop))
                if stop.place == Place::Sea && matches!(stop.doing, Doing::Fish | Doing::Sail))
        })
        .map(|(id, _)| *id)
        .collect()
}

/// Where up to `wanted` boats ride: on the water nearest the hall, sea or river, apart from each
/// other. `water` gives the height of the water at a point, if there is any there.
pub fn moorings(
    hall: Point,
    wanted: usize,
    water: impl Fn(f32, f32) -> Option<f32>,
) -> Vec<(Point, f32)> {
    let mut taken: Vec<(Point, f32)> = Vec::new();
    // Rings out from the plaza, no farther than somebody would walk to a boat.
    for ring in 5..36 {
        let far = ring as f32 * 0.1;
        for n in 0..48 {
            if taken.len() == wanted {
                return taken;
            }
            let a = n as f32 / 48.0 * std::f32::consts::TAU;
            let (x, z) = (hall[0] + a.cos() * far, hall[2] + a.sin() * far);
            let apart = taken
                .iter()
                .all(|(boat, _)| (boat[0] - x).hypot(boat[2] - z) > 0.16);
            // The whole hull on the water, not only its middle.
            let afloat = [
                (0.0, 0.0),
                (0.05, 0.0),
                (-0.05, 0.0),
                (0.0, 0.05),
                (0.0, -0.05),
            ]
            .iter()
            .all(|(dx, dz)| water(x + dx, z + dz).is_some());
            if let Some(height) = water(x, z).filter(|_| apart && afloat) {
                taken.push(([x, height, z], a + 0.3));
            }
        }
    }
    taken
}

/// Where the graves stand: in rows from the place people go to remember back towards the plaza.
/// The other side is left to whoever gathers there (`living`).
pub fn graves(ground: Point, hall: Point, dead: usize) -> Vec<Point> {
    let [x, z] = [hall[0] - ground[0], hall[2] - ground[2]];
    let long = x.hypot(z).max(1e-4);
    let [x, z] = [x / long, z / long];
    (0..dead.min(GRAVES))
        .map(|n| {
            let across = ((n % ACROSS) as f32 - (ACROSS as f32 - 1.0) / 2.0) * 0.045;
            let back = 0.035 + (n / ACROSS) as f32 * 0.045;
            [
                ground[0] + x * back - z * across,
                ground[1],
                ground[2] + z * back + x * across,
            ]
        })
        .collect()
}

/// Marks what is drawn off a town.
#[derive(Component, Clone)]
pub struct Afar;

pub struct AfarPlugin;

impl Plugin for AfarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_afar
                .run_if(resource_exists::<Matte>)
                .run_if(resource_exists::<Folk>)
                .after(crate::people::show_people),
        );
    }
}

#[derive(Default)]
struct Shown {
    moment: Option<(u32, u32, u16, Vec<usize>)>,
    /// The dead of each town, counted once a day.
    dead: Option<(u32, u32, Vec<usize>)>,
    cast: Cast,
}

#[allow(clippy::too_many_arguments)]
fn show_afar(
    mut commands: Commands,
    sim: Res<Sim>,
    folk: Res<Folk>,
    clock: Res<SimClock>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<Shown>,
) {
    let world = sim.world();
    let (Some(campaign), Some(paints)) = (world.campaign(), paints) else {
        return;
    };
    let minute = clock.minute() / 10 * 10;
    let towns: Vec<usize> = folk.lived.keys().copied().collect();
    let moment = Some((sim.generation(), campaign.day(), minute, towns));
    if shown.moment == moment {
        return;
    }
    shown.moment = moment;
    let today = (sim.generation(), campaign.day());
    if shown.dead.as_ref().map(|(g, d, _)| (*g, *d)) != Some(today) {
        let mut dead = vec![0; world.towns().len()];
        for (_, person) in world.people().filter(|(_, person)| person.died.is_some()) {
            if let Some(count) = dead.get_mut(person.town) {
                *count += 1;
            }
        }
        shown.dead = Some((today.0, today.1, dead));
    }
    let terrain = campaign.terrain();
    let houses = (!folk.lived.is_empty()).then(|| Houses::of(world));
    // The model, where and which way.
    let mut things: Vec<(&'static str, Point, f32)> = Vec::new();
    for (&town, lived) in &folk.lived {
        let look = houses.as_ref().map_or(0, |h| h.halls[town].look);
        // Sea, or the stream as it is painted (`ground`).
        let water = |x: f32, z: f32| {
            let tile = relief::tile_at(terrain, x, z)?;
            let wet = terrain.tiles[tile].is_sea() || ground::water(terrain, x, z) > 0.75;
            wet.then(|| ground::surface(terrain, x, z).max(0.0))
        };
        let out = at_sea(&lived.plan, minute).len().min(4);
        for (at, yaw) in moorings(lived.spots.hall, out, water) {
            things.push(("prop_rowboat", at, yaw));
        }
        let dead = shown.dead.as_ref().map_or(0, |(_, _, dead)| dead[town]);
        let chapel = lived.spots.at(Place::Chapel).map(|(_, at)| at);
        let ground = living::graveyard_spot(lived.spots.hall, chapel);
        let hall = lived.spots.hall;
        // Each grave turned the way its row runs.
        let yaw = -(hall[0] - ground[0]).atan2(hall[2] - ground[2]);
        for (n, at) in graves(ground, hall, dead).into_iter().enumerate() {
            let base = if n % 3 == 0 {
                "prop_grave"
            } else {
                "prop_grave_cross"
            };
            things.push((kit::forms::in_look(base, look), at, yaw));
        }
    }
    let wanted: Vec<Copy> = things
        .into_iter()
        .filter_map(|(id, at, yaw)| {
            let shape = library.shape(&mut meshes, &format!("afar/{id}"), || {
                let mut b = Builder::new(&paints.0);
                if let Some(model) = kit::find(id) {
                    (model.build)(&mut b);
                }
                b.mesh
            })?;
            Some(Copy::at(shape, at, yaw, 1.0))
        })
        .collect();
    shown.cast.show(&mut commands, &Afar, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::demo_world::World;

    #[test]
    fn boats_ride_apart_and_only_on_water() {
        let hall = [0.0, 0.5, 0.0];
        // A river a fifth of a unit wide, one unit east of the plaza.
        let river = |x: f32, _: f32| (0.9..1.1).contains(&x).then_some(0.1);
        let boats = moorings(hall, 4, river);
        assert_eq!(boats.len(), 4);
        for (n, (boat, _)) in boats.iter().enumerate() {
            assert!(
                (0.95..1.05).contains(&boat[0]) && boat[1] == 0.1,
                "{boat:?}"
            );
            assert!(boats[n + 1..]
                .iter()
                .all(|(other, _)| (other[0] - boat[0]).hypot(other[2] - boat[2]) > 0.16));
        }
        assert!(moorings(hall, 4, |_, _| None).is_empty());
    }

    #[test]
    fn a_town_has_a_grave_for_each_of_its_dead_up_to_a_field_of_them() {
        let (ground, hall) = ([3.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert!(graves(ground, hall, 0).is_empty());
        assert_eq!(graves(ground, hall, 5).len(), 5);
        assert_eq!(graves(ground, hall, 900).len(), GRAVES);
    }

    #[test]
    fn the_graves_leave_the_mourners_their_half_of_the_ground() {
        // Whichever way the plaza lies from the graveyard.
        for hall in [[0.0, 0.0, 1.0], [3.0, 0.0, 4.0], [5.0, 0.0, -1.0]] {
            let ground: Point = [3.0, 0.0, 1.0];
            let [x, z] = [hall[0] - ground[0], hall[2] - ground[2]];
            let long = f32::hypot(x, z);
            let all = graves(ground, hall, GRAVES);
            for (n, grave) in all.iter().enumerate() {
                let [dx, dz] = [grave[0] - ground[0], grave[2] - ground[2]];
                // On the plaza's side of the spot, and short of the chapel behind it.
                let toward = (dx * x + dz * z) / long;
                assert!((0.03..0.2).contains(&toward), "{hall:?} {toward}");
                assert!(dx.hypot(dz) < 0.22);
                assert!(all[n + 1..]
                    .iter()
                    .all(|other| (other[0] - grave[0]).hypot(other[2] - grave[2]) > 0.04));
            }
        }
    }

    #[test]
    fn only_those_the_plan_has_on_the_water_are_in_boats() {
        let mut world =
            World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..40 {
            world.advance_day();
        }
        let day = strata_sim::routine::town_day(&world, 0);
        assert!(at_sea(&day, 2 * 60).len() <= at_sea(&day, 10 * 60).len());
        for id in at_sea(&day, 10 * 60) {
            assert!(day
                .of(id)
                .unwrap()
                .iter()
                .any(|stop| stop.place == Place::Sea));
        }
    }
}
