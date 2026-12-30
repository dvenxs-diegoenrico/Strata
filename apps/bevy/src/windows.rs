//! Lit windows that mean something. At night every pane of glass glows (`toon.wesl`); in a town
//! that lives its day under the eye, a house glows only while somebody of the plan is at home in
//! it and awake. The others have their windows dark: asleep, or out. Only drawing: it reads the
//! plan of the day and writes nothing.
use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use strata_sim::routine::{now, Doing, Now, Place, TownDay};

use crate::kit::stages;
use crate::library::{Cast, Copy, Library};
use crate::openings::{front_of, Dusk, Front};
use crate::palette::Palette;
use crate::people::Folk;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Aged, Builder, Houses, Point};
use crate::seasons::Climate;
use crate::sim::{Sim, SimClock};
use crate::{Matte, Paints};

/// The households with somebody at home and awake at a minute of the day. A visitor counts: it
/// is the house that has the light.
pub fn awake_homes(day: &TownDay, minute: u16) -> BTreeSet<usize> {
    day.people
        .iter()
        .filter_map(|(_, stops)| match now(stops, minute) {
            Some(Now::At(stop)) if stop.doing != Doing::Sleep => match stop.place {
                Place::Home(home) => Some(home),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Which houses of a town are dark: those where no household that lives behind them is awake at
/// home. A household lives behind the house nearest its door; a house with nobody is dark too.
pub fn dark_houses(
    houses: &[Point],
    doors: &[(usize, Point)],
    awake: &BTreeSet<usize>,
) -> Vec<bool> {
    let mut dark = vec![true; houses.len()];
    for &(home, door) in doors {
        if !awake.contains(&home) {
            continue;
        }
        let far = |at: &Point| (at[0] - door[0]).hypot(at[2] - door[2]);
        let nearest =
            (0..houses.len()).min_by(|&a, &b| far(&houses[a]).total_cmp(&far(&houses[b])));
        if let Some(nearest) = nearest {
            dark[nearest] = false;
        }
    }
    dark
}

/// A dark pane just over each upright pane of glass a model draws, on whatever side of it: the
/// glass the shader lights at night. Panels that lie back to the sky are left alone.
pub(crate) fn dark_panes(palette: &Palette, model: &ReliefMesh) -> ReliefMesh {
    let b = Builder::new(palette);
    let glass = ["window_glass", "window_glass_lo", "muted_blue"].map(|name| b.color(name));
    let dark = b.color("rock_dark");
    let mut out = ReliefMesh::default();
    for triangle in model.indices.chunks_exact(3) {
        let first = triangle[0] as usize;
        let (color, normal) = (model.colors[first], model.normals[first]);
        if normal[1].abs() >= 0.3 || !glass.iter().any(|g| g[..3] == color[..3]) {
            continue;
        }
        for &index in triangle {
            let at = model.positions[index as usize];
            out.indices.push(out.positions.len() as u32);
            // Over the glass and still behind its bars.
            out.positions
                .push([0, 1, 2].map(|axis| at[axis] + normal[axis] * 0.0008));
            out.normals.push(normal);
            out.colors.push(dark);
        }
    }
    out
}

/// Marks a dark window.
#[derive(Component, Clone)]
pub struct DarkWindows;

pub struct WindowsPlugin;

impl Plugin for WindowsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            show_windows
                .run_if(resource_exists::<Matte>)
                .after(crate::people::show_people),
        );
    }
}

#[derive(Default)]
struct Shown {
    /// The island, its day, the ten minutes of it and the towns last drawn.
    moment: Option<(u32, u32, u16, Vec<usize>)>,
    fronts: BTreeMap<&'static str, Option<Front>>,
    cast: Cast,
}

#[allow(clippy::too_many_arguments)]
fn show_windows(
    mut commands: Commands,
    sim: Res<Sim>,
    folk: Option<Res<Folk>>,
    clock: Option<Res<SimClock>>,
    dusk: Res<Dusk>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<Shown>,
) {
    let world = sim.world();
    let (Some(campaign), Some(paints), Some(folk), Some(clock)) =
        (world.campaign(), paints, folk, clock)
    else {
        return;
    };
    if !dusk.0 || folk.lived.is_empty() {
        shown.cast.clear(&mut commands);
        shown.moment = None;
        return;
    }
    // Ten minutes at a time: nobody watches a candle more closely.
    let minute = clock.minute() / 10 * 10;
    // Which towns live their day under the eye: the people in them move at every drawing, and
    // the lights need not.
    let towns: Vec<usize> = folk.lived.keys().copied().collect();
    let moment = Some((sim.generation(), campaign.day(), minute, towns));
    if shown.moment == moment {
        return;
    }
    let shown = &mut *shown;
    shown.moment = moment;
    let terrain = campaign.terrain();
    let (climate, houses) = (Climate::of(world), Houses::of(world));
    let mut wanted = Vec::new();
    for (&town, lived) in &folk.lived {
        let tiles = scenery::building_tiles(terrain, &climate, town);
        // The hall is first, and has its own lamp (`openings`).
        let homes: Vec<_> = scenery::buildings(terrain, &climate, &houses, town, &tiles)
            .into_iter()
            .skip(1)
            .filter(|b| matches!(b.aged, Aged::Kept { part, .. } if part >= stages::PARTS))
            .collect();
        let awake = awake_homes(&lived.plan, minute);
        let doors: Vec<(usize, Point)> = awake
            .iter()
            .filter_map(|&home| Some((home, lived.spots.at(Place::Home(home))?.0)))
            .collect();
        let spots: Vec<Point> = homes.iter().map(|b| b.at).collect();
        for (building, dark) in homes.iter().zip(dark_houses(&spots, &doors, &awake)) {
            if !dark {
                continue;
            }
            let front_ = shown
                .fronts
                .entry(building.model)
                .or_insert_with(|| front_of(&paints.0, building.model));
            let Some(front_) = front_.as_ref().filter(|f| f.panes.triangles() > 0) else {
                continue;
            };
            let name = format!("asleep/{}", building.model);
            let shape = library.shape(&mut meshes, &name, || front_.panes.clone());
            if let Some(shape) = shape {
                wanted.push(Copy::at(shape, building.at, building.yaw, building.size));
            }
        }
    }
    shown
        .cast
        .show(&mut commands, &DarkWindows, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::buildings::front;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::demo_world::World;

    #[test]
    fn a_house_is_lit_only_while_somebody_of_it_is_awake_inside() {
        let houses = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
        // Two households share the first house; the third house has none.
        let doors = [
            (4, [0.1, 0.0, 0.1]),
            (7, [0.0, 0.0, 0.1]),
            (9, [1.1, 0.0, 0.0]),
        ];
        let awake: BTreeSet<usize> = [7].into();
        assert_eq!(dark_houses(&houses, &doors, &awake), [false, true, true]);
        assert_eq!(dark_houses(&houses, &doors, &BTreeSet::new()), [true; 3]);
        assert!(dark_houses(&[], &doors, &awake).is_empty());
    }

    #[test]
    fn only_upright_glass_is_darkened_and_just_in_front_of_itself() {
        let palette = Palette::load().unwrap();
        let mut b = Builder::new(&palette);
        let (glass, wall) = (b.color("window_glass"), b.color("rock_light"));
        front(&mut b, [0.0, 0.01], [0.0, 0.01], 0.1, glass);
        front(&mut b, [0.02, 0.03], [0.0, 0.01], 0.1, wall);
        // A solar panel: glass, but lying back.
        b.face(
            &[
                [0.0, 0.2, 0.0],
                [0.1, 0.2, 0.0],
                [0.1, 0.2, 0.1],
                [0.0, 0.2, 0.1],
            ],
            glass,
            [0.05, 0.1, 0.05],
        );
        let panes = dark_panes(&palette, &b.mesh);
        assert_eq!(panes.triangles(), 2);
        assert!(panes.positions.iter().all(|p| p[2] > 0.1 && p[2] < 0.101));
        assert!(panes.positions.iter().all(|p| p[0] <= 0.0101));
    }

    #[test]
    fn a_town_sleeps_at_night_and_is_home_in_the_evening() {
        let mut world =
            World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..40 {
            world.advance_day();
        }
        let day = strata_sim::routine::town_day(&world, 0);
        let evening = awake_homes(&day, 19 * 60);
        let night = awake_homes(&day, 2 * 60);
        assert!(!evening.is_empty());
        assert!(
            night.len() * 4 < evening.len(),
            "{} {}",
            night.len(),
            evening.len()
        );
        for home in &evening {
            assert!(day.people.iter().any(|(_, stops)| matches!(
                now(stops, 19 * 60),
                Some(Now::At(stop)) if stop.place == Place::Home(*home) && stop.doing != Doing::Sleep
            )));
        }
    }
}
