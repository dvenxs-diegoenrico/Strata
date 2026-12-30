//! The stalls of the plaza as the day has them: where the living day puts each stallholder, in the
//! colors of their house, covered while they are away and as full as what the plan says they took
//! from the store and have not yet handed over. Only drawing: it reads the plan and writes nothing.
use bevy::prelude::*;
use strata_sim::routine::{Place, TownDay};

use crate::kit::stalls::{self, Level, Ware};
use crate::library::{Cast, Copy, Library};
use crate::people::{living, Folk, Kit};
use crate::scenery::{Builder, Houses, Point};
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// How a stall is at a minute of the day.
pub fn level(day: &TownDay, keeper: usize, minute: u16) -> Level {
    let stall = Place::Stall(keeper);
    if day.open(stall, minute).is_none() {
        return Level::Covered;
    }
    let fetched = day
        .handovers
        .iter()
        .any(|h| h.to == keeper && h.place == Place::Granary && h.minute <= minute);
    if !fetched {
        return Level::Bare;
    }
    let sales = day
        .handovers
        .iter()
        .filter(|h| h.from == keeper && h.place == stall);
    let (mut done, mut all) = (0, 0);
    for sale in sales {
        all += 1;
        done += usize::from(sale.minute <= minute);
    }
    match done {
        0 => Level::Full,
        done if done < all => Level::Half,
        _ => Level::Bare,
    }
}

/// Stalls are drawn a little smaller than life: they stand close round the plaza.
const SIZE: f32 = 0.6;

/// Marks the stalls on the map.
#[derive(Component, Clone)]
pub struct StallMesh;

pub struct MarketPlugin;

impl Plugin for MarketPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_stalls
                .run_if(resource_exists::<Matte>)
                .run_if(resource_exists::<Folk>)
                .after(crate::people::show_people),
        );
    }
}

/// One stall of a town as it is now.
#[derive(Clone, Copy, PartialEq)]
struct Stand {
    at: Point,
    yaw: f32,
    look: u8,
    level: Level,
    dye: &'static str,
}

#[allow(clippy::too_many_arguments)]
fn show_stalls(
    mut commands: Commands,
    sim: Res<Sim>,
    folk: Res<Folk>,
    clock: Res<SimClock>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cast: Local<Cast>,
    mut shown: Local<Vec<Stand>>,
) {
    let world = sim.world();
    let (Some(_), Some(paints)) = (world.campaign(), paints) else {
        return;
    };
    let minute = clock.minute();
    let mut stands = Vec::new();
    if !folk.lived.is_empty() {
        let houses = Houses::of(world);
        for (&town, lived) in &folk.lived {
            for (nth, &keeper) in lived.spots.stalls.iter().enumerate() {
                let (at, _) = living::stall_spot(lived.spots.hall, nth);
                let hall = lived.spots.hall;
                stands.push(Stand {
                    at,
                    // The counter looks at the middle of the plaza.
                    yaw: -(hall[0] - at[0]).atan2(hall[2] - at[2]),
                    look: houses.halls[town].look,
                    level: level(&lived.plan, keeper, minute),
                    dye: Kit::of(world, keeper).villager(false).cloth,
                });
            }
        }
    }
    if *shown == stands {
        return;
    }
    let mut wanted = Vec::new();
    for stand in &stands {
        // Under its cloth nobody sees what is sold.
        let name = stalls::name(stand.look, Ware::Grain, stand.level, stand.dye);
        let shape = library.shape(&mut meshes, &name, || {
            let mut b = Builder::new(&paints.0);
            stalls::stall(&mut b, stand.look, Ware::Grain, stand.level, stand.dye);
            b.mesh
        });
        if let Some(shape) = shape {
            wanted.push(Copy::at(shape, stand.at, stand.yaw, SIZE));
        }
    }
    cast.show(&mut commands, &StallMesh, &matte.0, wanted);
    *shown = stands;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Sim;
    use strata_sim::routine::{stalls, town_day, Good, Handover, Opening};

    fn hand(minute: u16, from: usize, to: usize, place: Place) -> Handover {
        Handover {
            minute,
            good: Good::Grain,
            from,
            to,
            place,
            amount: Some(5),
            source: None,
        }
    }

    #[test]
    fn a_stall_is_as_full_as_what_is_left_of_what_was_fetched() {
        let day = TownDay {
            openings: vec![Opening {
                place: Place::Stall(7),
                keeper: 7,
                from: 420,
                until: 1000,
            }],
            handovers: vec![
                hand(480, 2, 7, Place::Granary),
                hand(600, 7, 20, Place::Stall(7)),
                hand(700, 7, 21, Place::Stall(7)),
            ],
            ..TownDay::default()
        };
        // Shut: covered, before and after its hours.
        assert_eq!(level(&day, 7, 300), Level::Covered);
        assert_eq!(level(&day, 7, 1100), Level::Covered);
        // Open with nothing fetched yet, then stocked, picked over and sold out.
        assert_eq!(level(&day, 7, 450), Level::Bare);
        assert_eq!(level(&day, 7, 480), Level::Full);
        assert_eq!(level(&day, 7, 599), Level::Full);
        assert_eq!(level(&day, 7, 650), Level::Half);
        assert_eq!(level(&day, 7, 700), Level::Bare);
        // Nobody else's sales empty it, and a day with no buyer leaves it full.
        let quiet = TownDay {
            handovers: vec![hand(480, 2, 7, Place::Granary)],
            ..day.clone()
        };
        assert_eq!(level(&quiet, 7, 900), Level::Full);
        assert_eq!(level(&day, 8, 900), Level::Covered);
    }

    #[test]
    fn the_stalls_of_a_real_day_open_fill_and_close() {
        let mut sim = Sim::new(42);
        sim.skip_days(10 * 336);
        let world = sim.world();
        let mut seen = std::collections::BTreeSet::new();
        for town in 0..world.town_count() {
            let day = town_day(world, town);
            for keeper in stalls(world, town) {
                assert_eq!(level(&day, keeper, 0), Level::Covered);
                for minute in (0..1440).step_by(20) {
                    seen.insert(level(&day, keeper, minute));
                }
            }
        }
        assert!(seen.len() >= 3, "{seen:?}");
    }
}
