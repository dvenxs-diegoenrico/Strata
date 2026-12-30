//! Open and shut. A place with a keeper is open while its keeper is there (`strata_sim::routine`):
//! open, its door stands ajar and a lamp burns by it at dusk; shut, its windows are boarded, the
//! door is barred and locked, a sign hangs on it and nothing smokes. The doors and windows are the
//! ones each model drew (`kit`, `Builder::doorway`), so every era shuts its own. Only drawing:
//! it reads the plan of the day and writes nothing.
use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use strata_sim::routine::{now, Doing, Now, Place, TownDay};
use strata_sim::terrain::Terrain;

use crate::kit::buildings::{card, front};
use crate::kit::{self, motion};
use crate::library::{Cast, Copy, Library};
use crate::palette::Palette;
use crate::people::Folk;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Builder, Doorway, Houses};
use crate::seasons::Climate;
use crate::sim::{Sim, SimClock};
use crate::yard::{self, Spot, Yards};
use crate::{Matte, Paints};

/// The buildings a keeper opens and shuts, by the model of the agrarian era.
pub const KEPT: [&str; 11] = [
    "building_civic",
    "building_chapel",
    "building_school",
    "building_library",
    "building_workshop",
    "building_mill",
    "building_bakery",
    "building_brewery",
    "building_granary",
    "building_market",
    "works_bank",
];

/// What is open and what is shut now, by town and building (`KEPT`): `true` while its keeper is
/// there. A building not named here is left as it is drawn.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Doors(pub BTreeMap<(usize, &'static str), bool>);

impl Doors {
    /// The shut buildings of a town, a bit each of `KEPT`.
    pub fn shut(&self, town: usize) -> u16 {
        KEPT.iter()
            .enumerate()
            .filter(|(_, building)| self.0.get(&(town, **building)) == Some(&false))
            .fold(0, |bits, (bit, _)| bits | (1 << bit))
    }

    /// Every building of every town, all open or all shut: for captures (`--puertas`).
    pub fn all(open: bool) -> Self {
        let towns = 0..strata_sim::demo_world::MAX_TOWNS;
        Self(
            towns
                .flat_map(|town| KEPT.map(|building| ((town, building), open)))
                .collect(),
        )
    }
}

/// Whether it is the hour of lamps.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Dusk(pub bool);

/// The building a place of the plan is.
pub fn model_of(place: Place) -> Option<&'static str> {
    Some(match place {
        Place::Hall => "building_civic",
        Place::Chapel => "building_chapel",
        Place::School => "building_school",
        Place::Library => "building_library",
        Place::Smithy => "building_workshop",
        Place::Mill => "building_mill",
        Place::Bakery => "building_bakery",
        Place::Brewery => "building_brewery",
        Place::Granary => "building_granary",
        Place::Bank => "works_bank",
        _ => return None,
    })
}

/// Whether a kept place is open at a minute of the day: `None` for one the plan says nothing of,
/// which is left as its building is drawn.
pub fn open_at(day: &TownDay, place: Place, minute: u16) -> Option<bool> {
    if day.open(place, minute).is_some() {
        return Some(true);
    }
    let kept = day.openings.iter().any(|o| o.place == place)
        || day.closed.iter().any(|closed| closed.place == place);
    kept.then_some(false)
}

/// What the plan says of each kept building of a town at a minute.
pub fn doors_of(day: &TownDay, minute: u16) -> Vec<(&'static str, bool)> {
    const PLACES: [Place; 10] = [
        Place::Hall,
        Place::Chapel,
        Place::School,
        Place::Library,
        Place::Smithy,
        Place::Mill,
        Place::Bakery,
        Place::Brewery,
        Place::Granary,
        Place::Bank,
    ];
    PLACES
        .into_iter()
        .filter_map(|place| Some((model_of(place)?, open_at(day, place, minute)?)))
        .collect()
}

/// The kept buildings with somebody locked inside at a minute.
pub fn knocking(day: &TownDay, minute: u16) -> Vec<&'static str> {
    day.people
        .iter()
        .filter_map(|(_, stops)| match now(stops, minute) {
            Some(Now::At(stop)) if stop.doing == Doing::Locked => model_of(stop.place),
            _ => None,
        })
        .collect()
}

/// The doors being beaten on now, by town and building.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Knocking(pub BTreeSet<(usize, &'static str)>);

/// Whether it is dark enough for lamps in a month of the year (0 to 11).
pub fn lamps(month: u32, minute: u16) -> bool {
    let (rise, set) = strata_sim::routine::daylight(month as usize);
    minute < rise || minute >= set
}

/// Set by a capture that shows every door one way (`--puertas`): the plan leaves them alone.
#[derive(Resource)]
pub struct Forced;

/// The doors and lamps of the towns that live their day under the eye.
fn follow_plan(
    sim: Res<Sim>,
    folk: Option<Res<Folk>>,
    clock: Option<Res<SimClock>>,
    mut doors: ResMut<Doors>,
    mut dusk: ResMut<Dusk>,
    mut knocked: ResMut<Knocking>,
) {
    let (Some(folk), Some(clock)) = (folk, clock) else {
        return;
    };
    let minute = clock.minute();
    let now = Doors(
        folk.lived
            .iter()
            .flat_map(|(&town, lived)| {
                doors_of(&lived.plan, minute)
                    .into_iter()
                    .map(move |(building, open)| ((town, building), open))
            })
            .collect(),
    );
    doors.set_if_neq(now);
    knocked.set_if_neq(Knocking(
        folk.lived
            .iter()
            .flat_map(|(&town, lived)| {
                knocking(&lived.plan, minute)
                    .into_iter()
                    .map(move |building| (town, building))
            })
            .collect(),
    ));
    dusk.set_if_neq(Dusk(lamps(sim.world().month() % 12, minute)));
}

/// Where a model's way in is, and its windows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Front {
    pub door: Doorway,
    pub windows: Vec<Doorway>,
    /// Its glass gone dark (`windows::dark_panes`), for a night when nobody is in.
    pub panes: ReliefMesh,
    /// How far the building reaches from its middle, x and z.
    pub half: [f32; 2],
}

/// The widest way in the model drew, or else the middle of its front face: an open hall or a
/// store on stilts is shut off there.
pub(crate) fn front_of(palette: &Palette, model: &str) -> Option<Front> {
    let model = kit::find(model)?;
    let mut b = Builder::new(palette);
    (model.build)(&mut b);
    // As the island draws it: the middle of its footprint on its spot (`kit::centre`).
    let (low, high) = kit::bounds(&b.mesh);
    let (cx, cz) = ((low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0);
    let moved = |hole: Doorway| Doorway {
        x: hole.x - cx,
        z: hole.z - cz,
        ..hole
    };
    let size = |door: &Doorway| door.width * door.height;
    let door = b
        .doors
        .iter()
        .copied()
        .max_by(|a, b| size(a).total_cmp(&size(b)))
        .unwrap_or_else(|| Doorway {
            x: cx,
            y: 0.0,
            width: 0.05,
            height: 0.075,
            z: high[2],
        });
    let mut drawn = b.mesh.clone();
    for point in &mut drawn.positions {
        point[0] -= cx;
        point[2] -= cz;
    }
    Some(Front {
        panes: crate::windows::dark_panes(palette, &drawn),
        door: moved(door),
        windows: b.windows.into_iter().map(moved).collect(),
        half: [(high[0] - low[0]) / 2.0, (high[2] - low[2]) / 2.0],
    })
}

/// The wood, metal or panel an era shuts with: the leaf and its seams.
fn boards(look: u8) -> (&'static str, &'static str) {
    match look {
        0..=2 => ("wood_mid", "wood_dark"),
        3 | 4 => ("rock_mid", "rock_dark"),
        _ => ("bone", "plaster_shadow"),
    }
}

/// Two leaves shut over an opening, a seam between them.
fn shutter(b: &mut Builder, hole: &Doorway, z: f32, look: u8) {
    let (leaf, seam) = boards(look);
    let (leaf, seam) = (b.color(leaf), b.color(seam));
    let (w, x, y, h) = (hole.width / 2.0 + 0.003, hole.x, hole.y, hole.height);
    front(b, [x - w, x + w], [y, y + h], z, leaf);
    front(b, [x - 0.0012, x + 0.0012], [y, y + h], z + 0.0008, seam);
    let rows = if look < 3 { 2 } else { 5 };
    for n in 1..=rows {
        let at = y + h * n as f32 / (rows + 1) as f32;
        front(b, [x - w, x + w], [at, at + 0.0016], z + 0.0008, seam);
    }
}

/// The door barred and locked, the windows boarded and a sign to say it is shut.
fn shut(b: &mut Builder, front_: &Front, look: u8) {
    let door = front_.door;
    let z = door.z + 0.006;
    for window in &front_.windows {
        shutter(b, window, window.z + 0.006, look);
    }
    shutter(b, &door, z, look);
    let (w, x, y, h) = (door.width / 2.0 + 0.008, door.x, door.y, door.height);
    let (iron, brass, red, bone) = (
        b.color("rock_dark"),
        b.color("brass"),
        b.color("cloth_madder"),
        b.color("bone"),
    );
    // The bar across and the lock on it; the last eras light a red strip instead of iron.
    let bar = if look >= 5 { red } else { iron };
    b.beam(
        [x - w, y + h * 0.5, z + 0.004],
        [x + w, y + h * 0.5, z + 0.004],
        0.006,
        bar,
    );
    b.block(
        [x + w * 0.35, y + h * 0.36, z + 0.007],
        0.0,
        [0.012, 0.011, 0.006],
        brass,
        Some(brass),
    );
    for side in [-0.004, 0.004] {
        let at = x + w * 0.35 + side;
        b.beam(
            [at, y + h * 0.36 + 0.011, z + 0.007],
            [at, y + h * 0.36 + 0.018, z + 0.007],
            0.0022,
            iron,
        );
    }
    // The board that says so, red with a pale stripe.
    let top = y + h * 0.86;
    front(
        b,
        [x - 0.016, x + 0.016],
        [top - 0.01, top + 0.008],
        z + 0.008,
        red,
    );
    front(
        b,
        [x - 0.012, x + 0.012],
        [top - 0.002, top + 0.001],
        z + 0.009,
        bone,
    );
}

/// The door standing open on a dark, warm room, and at dusk a lamp beside it.
fn ajar(b: &mut Builder, door: Doorway, look: u8, dusk: bool) {
    let z = door.z + 0.005;
    let (w, x, y, h) = (door.width / 2.0, door.x, door.y, door.height);
    let dark = b.color("soft_black");
    front(b, [x - w, x + w], [y, y + h], z, dark);
    // The floor inside, where the light falls.
    let floor = b.color("wood_light");
    front(b, [x - w, x + w], [y, y + h * 0.12], z + 0.0006, floor);
    let (leaf, seam) = boards(look);
    let (leaf, seam) = (b.color(leaf), b.color(seam));
    let hinge = x - w;
    let out = [hinge - w * 0.7, z + w * 1.5];
    card(
        b,
        &[
            [hinge, y, z],
            [out[0], y, out[1]],
            [out[0], y + h, out[1]],
            [hinge, y + h, z],
        ],
        leaf,
    );
    b.beam([out[0], y, out[1]], [out[0], y + h, out[1]], 0.0035, seam);
    let mat = b.color("cloth_ochre_dark");
    b.block(
        [x, y, z + 0.016],
        0.0,
        [door.width, 0.002, 0.022],
        mat,
        Some(mat),
    );
    if dusk {
        let (iron, flame) = (b.color("rock_dark"), b.color("lava_hot"));
        let at = [x + w + 0.012, y + h * 0.78, z + 0.008];
        b.beam(
            [at[0], at[1] + 0.012, z - 0.004],
            [at[0], at[1] + 0.012, at[2]],
            0.003,
            iron,
        );
        let lick = 0.0012 * b.wave(at[0] * 9.0);
        b.block(at, 0.0, [0.009, 0.01 + lick, 0.009], flame, Some(flame));
        b.block(
            [at[0], at[1] + 0.01 + lick, at[2]],
            0.0,
            [0.013, 0.003, 0.013],
            iron,
            Some(iron),
        );
    }
}

/// The strokes of somebody beating on a shut door from inside, one side and then the other.
pub(crate) fn knocks(palette: &Palette, front_: &Front, other: bool) -> ReliefMesh {
    let mut b = Builder::new(palette);
    let ink = b.color("bone");
    let door = front_.door;
    let side = if other { -1.0 } else { 1.0 };
    let from = door.x + side * (door.width / 2.0 + 0.008);
    let (y, z) = (door.y + door.height * 0.65, door.z + 0.012);
    for (rise, long) in [(-0.012, 0.012), (0.0, 0.018), (0.012, 0.012)] {
        b.beam(
            [from, y + rise, z],
            [from + side * long, y + rise * 1.9, z],
            0.003,
            ink,
        );
    }
    b.mesh
}

/// What is laid over a building's front to show it open or shut, in the building's own frame.
pub(crate) fn dressing(
    palette: &Palette,
    front_: &Front,
    look: u8,
    open: bool,
    dusk: bool,
    step: Option<u32>,
) -> ReliefMesh {
    let mut b = Builder::new(palette);
    b.step = step;
    if open {
        ajar(&mut b, front_.door, look, dusk);
    } else {
        shut(&mut b, front_, look);
        // Nobody in: no light behind the glass at night, and dull glass by day.
        let from = b.mesh.positions.len() as u32;
        let panes = &front_.panes;
        b.mesh.positions.extend_from_slice(&panes.positions);
        b.mesh.normals.extend_from_slice(&panes.normals);
        b.mesh.colors.extend_from_slice(&panes.colors);
        b.mesh
            .indices
            .extend(panes.indices.iter().map(|i| from + i));
    }
    b.mesh
}

/// Marks what is laid over a front.
#[derive(Component, Clone)]
pub struct OpeningMesh;

pub struct OpeningsPlugin;

impl Plugin for OpeningsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Doors>()
            .init_resource::<Dusk>()
            .init_resource::<Knocking>()
            .add_systems(
                Update,
                (
                    follow_plan.run_if(not(resource_exists::<Forced>)),
                    show_openings.run_if(resource_exists::<Matte>),
                )
                    .chain()
                    .after(crate::people::show_people),
            );
    }
}

/// What was last shown, and the fronts of the models looked at so far.
#[derive(Default)]
struct Kept {
    moment: Option<(u32, u32, u32)>,
    spots: Vec<Spot>,
    fronts: BTreeMap<&'static str, Option<Front>>,
    cast: Cast,
}

/// The hall of each settled town, which is drawn with the streets and not with the yards.
fn halls(terrain: &Terrain, climate: &Climate, houses: &Houses) -> Vec<Spot> {
    (0..terrain.towns.len().min(strata_sim::demo_world::MAX_TOWNS))
        .filter(|&town| climate.settled[town])
        .filter_map(|town| {
            let tiles = scenery::building_tiles(terrain, climate, town);
            let hall = scenery::buildings(terrain, climate, houses, town, &tiles)
                .into_iter()
                .next()?;
            Some(Spot {
                town,
                building: "building_civic",
                model: hall.model,
                look: houses.halls[town].look,
                at: hall.at,
                yaw: hall.yaw,
                scale: hall.size,
            })
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn show_openings(
    mut commands: Commands,
    sim: Res<Sim>,
    doors: Res<Doors>,
    dusk: Res<Dusk>,
    knocked: Res<Knocking>,
    time: Res<Time>,
    matte: Res<Matte>,
    paints: Option<Res<Paints>>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut kept: Local<Kept>,
) {
    let world = sim.world();
    let (Some(campaign), Some(paints)) = (world.campaign(), paints) else {
        return;
    };
    if doors.0.is_empty() {
        kept.cast.clear(&mut commands);
        kept.moment = None;
        return;
    }
    let step = motion::step_at(crate::people::stepped(time.elapsed_secs()));
    let moment = (sim.generation(), campaign.day(), step);
    let changed = doors.is_changed() || dusk.is_changed();
    if kept.moment == Some(moment) && !changed {
        return;
    }
    let kept = &mut *kept;
    // Where things stand changes with the day, never with the drawing.
    let day = kept.moment.map(|(island, day, _)| (island, day));
    if day != Some((moment.0, moment.1)) || changed {
        let terrain = campaign.terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let yards = Yards::of(world);
        kept.spots = yard::spots(terrain, &paints.0, &climate, &houses, &yards);
        kept.spots.extend(halls(terrain, &climate, &houses));
    }
    kept.moment = Some(moment);
    let mut wanted = Vec::new();
    for spot in &kept.spots {
        let Some(&open) = doors.0.get(&(spot.town, spot.building)) else {
            continue;
        };
        let front = kept
            .fronts
            .entry(spot.model)
            .or_insert_with(|| front_of(&paints.0, spot.model));
        let Some(front) = front.as_ref() else {
            continue;
        };
        // Only the lamp moves, and only where one is lit.
        let lamp = (open && dusk.0).then_some(step);
        let name = format!(
            "front/{}/{}/{open}/{}/{lamp:?}",
            spot.model, spot.look, dusk.0
        );
        let shape = library.shape(&mut meshes, &name, || {
            dressing(&paints.0, front, spot.look, open, dusk.0, lamp)
        });
        if let Some(shape) = shape {
            wanted.push(Copy::at(shape, spot.at, spot.yaw, spot.scale));
        }
        if !open && knocked.0.contains(&(spot.town, spot.building)) {
            // Three beats a second, one side of the door and then the other.
            let other = (step / 4) % 2 == 1;
            let name = format!("knocks/{}/{other}", spot.model);
            let shape = library.shape(&mut meshes, &name, || knocks(&paints.0, front, other));
            if let Some(shape) = shape {
                wanted.push(Copy::at(shape, spot.at, spot.yaw, spot.scale));
            }
        }
    }
    kept.cast
        .show(&mut commands, &OpeningMesh, &matte.0, wanted);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::{in_look, LOOKS};
    use crate::kit::{bounds, find};
    use strata_sim::routine::{Closed, Opening, Shut};

    #[test]
    fn a_door_is_beaten_on_only_while_somebody_is_locked_behind_it() {
        use strata_sim::campaign::{CampaignOptions, Difficulty};
        let mut world = strata_sim::demo_world::World::new_seeded_campaign(
            5,
            1_100,
            Difficulty::Gentle,
            CampaignOptions::GAME,
        );
        for _ in 0..40 {
            world.advance_day();
        }
        let day = strata_sim::routine::town_day(&world, 0);
        for minute in (0..1_440).step_by(10) {
            let caught = day.people.iter().any(|(_, stops)| {
                matches!(now(stops, minute), Some(Now::At(stop))
                    if stop.doing == Doing::Locked && model_of(stop.place).is_some())
            });
            assert_eq!(!knocking(&day, minute).is_empty(), caught, "{minute}");
        }
        let palette = Palette::load().unwrap();
        let front = front_of(&palette, "building_library").unwrap();
        assert_ne!(
            knocks(&palette, &front, false),
            knocks(&palette, &front, true)
        );
    }

    #[test]
    fn every_kept_place_has_a_building_and_every_building_a_way_in() {
        let palette = Palette::load().unwrap();
        for base in KEPT {
            for look in 0..LOOKS {
                let id = in_look(base, look);
                assert!(find(id).is_some(), "{id}");
                let front = front_of(&palette, id).unwrap_or_else(|| panic!("{id} has no front"));
                let mut drawn = crate::kit::build(find(id).unwrap(), &palette).0;
                crate::kit::centre(&mut drawn);
                let (low, high) = bounds(&drawn);
                let door = front.door;
                // On the building, not out in the air beside it.
                assert!(door.x > low[0] && door.x < high[0], "{id}: {door:?}");
                assert!(
                    door.z > low[2] && door.z <= high[2] + 0.001,
                    "{id}: {door:?}"
                );
                assert!(
                    door.y >= -0.001 && door.y + door.height < high[1],
                    "{id}: {door:?}"
                );
            }
        }
        for place in [
            Place::Hall,
            Place::Chapel,
            Place::School,
            Place::Library,
            Place::Smithy,
            Place::Mill,
            Place::Bakery,
            Place::Brewery,
            Place::Granary,
            Place::Bank,
        ] {
            let model = model_of(place).unwrap_or_else(|| panic!("{place:?}"));
            assert!(KEPT.contains(&model), "{model}");
        }
        assert_eq!(model_of(Place::Shore), None);
        assert_eq!(model_of(Place::Stall(3)), None, "a stall is not a building");
    }

    /// The island draws a building with the middle of its footprint on its spot, so what is laid
    /// over it has to move with it: the hall's tower pushes its door to the left.
    #[test]
    fn a_front_moves_with_the_building_it_is_laid_on() {
        let palette = Palette::load().unwrap();
        let hall = front_of(&palette, "building_civic").unwrap();
        let mut drawn = crate::kit::build(find("building_civic").unwrap(), &palette).0;
        let (low, high) = bounds(&drawn);
        let (cx, cz) = ((low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0);
        crate::kit::centre(&mut drawn);
        assert!(cx > 0.01, "the tower stands to the right: {cx}");
        assert!((hall.door.x - (0.0 - cx)).abs() < 1e-5, "{:?}", hall.door);
        assert!((hall.door.z - (0.114 - cz)).abs() < 1e-5, "{:?}", hall.door);
        assert_eq!(hall.windows.len(), 3);
    }

    #[test]
    fn a_place_is_open_only_while_its_keeper_is_there() {
        let day = TownDay {
            openings: vec![Opening {
                place: Place::Library,
                keeper: 7,
                from: 480,
                until: 720,
            }],
            closed: vec![Closed {
                place: Place::Chapel,
                keeper: Some(3),
                why: Shut::Ill,
            }],
            ..TownDay::default()
        };
        assert_eq!(open_at(&day, Place::Library, 479), Some(false));
        assert_eq!(open_at(&day, Place::Library, 480), Some(true));
        assert_eq!(open_at(&day, Place::Library, 719), Some(true));
        assert_eq!(open_at(&day, Place::Library, 720), Some(false));
        // Shut all day for a reason, and nothing said of a place nobody keeps track of.
        assert_eq!(open_at(&day, Place::Chapel, 600), Some(false));
        assert_eq!(open_at(&day, Place::School, 600), None);
    }

    #[test]
    fn the_doors_follow_the_plan_and_the_lamps_the_sun() {
        let day = TownDay {
            openings: vec![Opening {
                place: Place::Library,
                keeper: 7,
                from: 480,
                until: 720,
            }],
            ..TownDay::default()
        };
        assert_eq!(doors_of(&day, 600), [("building_library", true)]);
        assert_eq!(doors_of(&day, 730), [("building_library", false)]);
        assert!(doors_of(&TownDay::default(), 600).is_empty());
        let (rise, set) = strata_sim::routine::daylight(5);
        assert!(lamps(5, rise - 1) && !lamps(5, rise) && !lamps(5, set - 1) && lamps(5, set));
    }

    #[test]
    fn open_and_shut_can_be_told_apart_in_every_era() {
        let palette = Palette::load().unwrap();
        for base in KEPT {
            for look in 0..LOOKS {
                let front = front_of(&palette, in_look(base, look)).unwrap();
                let shut = dressing(&palette, &front, look, false, false, None);
                let open = dressing(&palette, &front, look, true, false, None);
                let evening = dressing(&palette, &front, look, true, true, Some(3));
                assert!(!shut.positions.is_empty() && !open.positions.is_empty());
                assert_ne!(shut, open, "{base} {look}");
                // A lamp is lit where someone is, at dusk; a shut place lights none.
                assert_ne!(open, evening);
                assert_eq!(shut, dressing(&palette, &front, look, false, true, Some(3)));
                for mesh in [&shut, &open, &evening] {
                    let (low, _) = bounds(mesh);
                    assert!(low[1] > -0.002, "{base} {look}: under the ground");
                }
            }
        }
    }
}
