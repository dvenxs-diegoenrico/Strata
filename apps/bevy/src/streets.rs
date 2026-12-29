//! The towns' halls and houses. Every home in the same state (the model, the town's paint, how
//! far up it is, how weathered or how long empty) shows one shared drawing; only its footing and
//! its yard, which are cut to the ground of the spot, are a small shape of their own. When a
//! town changes, only what changed in that town is touched, and what is far from the eye is
//! drawn coarser.
use bevy::prelude::*;
use strata_sim::demo_world::MAX_TOWNS;
use strata_sim::terrain::Terrain;

use crate::camera::Orbit;
use crate::coarse::{coarse, tier, TIERS};
use crate::kit::{self, motion, stages};
use crate::library::{Cast, Copy, Gaze, Library, A_DRAWING};
use crate::relief::ReliefMesh;
use crate::scenery::{self, Aged, Building, Point, Stock};
use crate::sim::Sim;
use crate::{wind, Matte, Paints, Shown, Towns};

/// How many times its own size away from the eye a building is drawn coarser, and with how many
/// cells along its longest side: under fourteen art pixels from end to end, and under six.
const LINES: [f32; TIERS - 1] = [40.0, 90.0];
const CELLS: [f32; TIERS - 1] = [24.0, 14.0];
/// The longest side of an ordinary building at full size.
const SIDE: f32 = 0.3;

/// A home, or the ground of its spot, as it is shown.
struct Piece {
    building: Building,
    ground: bool,
    floor: Point,
    tier: usize,
}

/// One town as it is shown.
#[derive(Default)]
struct Street {
    buildings: Vec<Building>,
    pieces: Vec<Piece>,
    cast: Cast,
    /// What moves on the roofs, and the dust of the works.
    lively: Cast,
    /// The homes that have just gone up a stage, by their piece, and for how many drawings.
    rising: Vec<(usize, u32)>,
}

/// How many drawings a home takes to settle after it goes up a stage.
const SETTLES: u32 = motion::STEPS;

/// How tall a home that went up a stage stands, against itself, `n` drawings later: it is
/// pressed down, springs over its height and comes to rest.
fn settling(n: u32) -> f32 {
    if n >= SETTLES {
        return 1.0;
    }
    let t = n as f32 / SETTLES as f32;
    1.0 - 0.22 * (-4.0 * t).exp() * (t * 11.0).cos()
}

/// How far up a home is, if it is one being built or lived in.
fn part(building: &Building) -> Option<u8> {
    match building.aged {
        Aged::Kept { part, .. } => Some(part),
        _ => None,
    }
}

/// What turns or flies on a roof: the town's colors on its hall, and a weathercock on some of the
/// houses of the eras of pitched roofs. Only a finished building that somebody keeps has one.
fn on_the_roof(building: &Building) -> Option<&'static str> {
    if part(building)? < stages::PARTS {
        return None;
    }
    if !building.founded {
        return Some("prop_flag");
    }
    let pitched = [
        "building_house",
        "building_townhouse",
        "building_house_brick",
    ];
    let lot = building.at[0].to_bits() ^ building.at[2].to_bits().rotate_left(9);
    let one_in_six = lot.wrapping_mul(0x9E37_79B1) >> 16;
    (pitched.contains(&building.model) && one_in_six.is_multiple_of(6)).then_some("prop_vane")
}

/// The highest point of a shape: the middle of its ridge, or of its top.
fn crest(mesh: &ReliefMesh) -> Point {
    let top = kit::bounds(mesh).1[1];
    let high = mesh.positions.iter().filter(|p| p[1] > top - 0.002);
    let (mut sum, mut count) = ([0.0; 2], 0.0_f32);
    for p in high {
        sum = [sum[0] + p[0], sum[1] + p[2]];
        count += 1.0;
    }
    let count = count.max(1.0);
    [sum[0] / count, top - 0.002, sum[1] / count]
}

/// Marks what moves on the roofs of a town.
#[derive(Component, Clone)]
pub struct Stirring;

/// What is shown of every town, and what it was last worked out from.
#[derive(Default)]
pub(crate) struct Kept {
    island: Option<u32>,
    shown: Option<Shown>,
    step: Option<u32>,
    streets: [Street; MAX_TOWNS],
}

/// What the drawings are made with.
struct Workshop<'a> {
    terrain: &'a Terrain,
    island: u32,
    earth: [f32; 4],
    stock: Stock<'a>,
    library: &'a mut Library,
    meshes: &'a mut Assets<Mesh>,
    eye: Vec3,
}

impl Workshop<'_> {
    /// The detail a piece is drawn in from here.
    fn tier(&self, piece: &Piece) -> usize {
        let away = self.eye.distance(Vec3::from_array(piece.floor));
        let sizes = away / (SIDE * piece.building.size);
        tier(LINES, sizes, Some(piece.tier))
    }

    /// A small thing that moves, at a drawing of its loop.
    fn lively(&mut self, model: &'static str, step: u32) -> Handle<Mesh> {
        let stock = &mut self.stock;
        let shape = self
            .library
            .shape(self.meshes, &format!("lively/{model}/{step}"), || {
                stock
                    .get_life(model, "", &[], Some(step), (stages::PARTS, 0))
                    .clone()
            });
        shape.unwrap_or_default()
    }

    /// What moves in a town near the eye: roofs, and the dust round what goes up.
    fn stir(&mut self, street: &Street, gaze: &Gaze, step: u32) -> Vec<Copy> {
        let mut out = Vec::new();
        for (n, piece) in street.pieces.iter().enumerate() {
            let building = &piece.building;
            if piece.ground || !gaze.holds(piece.floor) {
                continue;
            }
            if let Some(model) = on_the_roof(building) {
                let [x, y, z] = crest(building.drawn(&mut self.stock)).map(|v| v * building.size);
                let (sin, cos) = building.yaw.sin_cos();
                // Turned as `Copy::at` turns the building under it.
                let floor = piece.floor;
                let at = [
                    floor[0] + x * cos - z * sin,
                    floor[1] + y,
                    floor[2] + x * sin + z * cos,
                ];
                // No two houses' cocks swing together.
                let shape = self.lively(model, (step + n as u32 * 5) % motion::STEPS);
                // A little over true size, or it would be lost among the roofs.
                let yaw = if model == "prop_vane" {
                    wind::against()
                } else {
                    wind::yaw()
                };
                out.push(Copy::at(shape, at, yaw, 1.4));
            }
            if let Some((_, age)) = street.rising.iter().find(|(at, _)| *at == n) {
                let shape = self.lively("disaster_dust", (*age).min(motion::STEPS - 1));
                out.push(Copy::at(shape, piece.floor, 0.0, building.size));
            }
        }
        out
    }

    fn drawing(&mut self, piece: &Piece) -> Handle<Mesh> {
        let Piece { building, tier, .. } = piece;
        let name = if piece.ground {
            // The ground of one spot of one island, for one kind of building.
            let [x, _, z] = building.at.map(f32::to_bits);
            let (model, yard) = (building.model, building.yard);
            format!("ground/{}/{x:x}.{z:x}/{model}/{yard}/{tier}", self.island)
        } else {
            format!("{}/{tier}", building.name())
        };
        let (terrain, earth, stock) = (self.terrain, self.earth, &mut self.stock);
        let shape = self.library.shape(self.meshes, &name, || {
            let whole = if piece.ground {
                let mut ground = ReliefMesh::default();
                building.lay(&mut ground, terrain, stock, earth);
                for p in &mut ground.positions {
                    *p = scenery::sub(*p, building.at);
                }
                ground
            } else {
                building.drawn(stock).clone()
            };
            match *tier {
                0 => whole,
                tier => coarse(&whole, CELLS[tier - 1]),
            }
        });
        shape.unwrap_or_default()
    }

    /// The pieces of a town: each home, and the ground it stands on where there is any to show.
    fn pieces(&mut self, buildings: &[Building], had: &[Piece]) -> Vec<Piece> {
        let mut out = Vec::new();
        for building in buildings {
            let (floor, stepped) = building.floor(self.terrain, &mut self.stock);
            for ground in [false, true] {
                if ground && !building.yard && !stepped {
                    continue;
                }
                let floor = if ground { building.at } else { floor };
                let mut piece = Piece {
                    building: *building,
                    ground,
                    floor,
                    tier: had.get(out.len()).map_or(0, |piece| piece.tier),
                };
                piece.tier = self.tier(&piece);
                out.push(piece);
            }
        }
        out
    }
}

fn place(piece: &Piece, shape: Handle<Mesh>) -> Copy {
    if piece.ground {
        return Copy::at(shape, piece.floor, 0.0, 1.0);
    }
    Copy::at(shape, piece.floor, piece.building.yaw, piece.building.size)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn show_towns(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    paints: Res<Paints>,
    matte: Res<Matte>,
    time: Res<Time>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&Orbit>,
    mut kept: Local<Kept>,
) {
    let (Some(campaign), Some(orbit)) = (sim.world().campaign(), cameras.iter().next()) else {
        return;
    };
    let (terrain, palette) = (campaign.terrain(), &paints.0);
    let kept = &mut *kept;
    if kept.island != Some(sim.generation()) {
        kept.island = Some(sim.generation());
        kept.shown = None;
        for street in &mut kept.streets {
            street.cast.clear(&mut commands);
            street.lively.clear(&mut commands);
            street.rising.clear();
            street.pieces.clear();
            street.buildings.clear();
        }
    }
    let changed = kept.shown.as_ref() != Some(&*shown);
    let step = motion::step_at(crate::people::stepped(time.elapsed_secs()));
    if !changed && kept.step == Some(step) {
        return;
    }
    kept.shown = Some(*shown);
    kept.step = Some(step);
    let mut workshop = Workshop {
        terrain,
        island: sim.generation(),
        earth: palette.town.side.linear(),
        stock: Stock::new(palette),
        library: &mut library,
        meshes: &mut meshes,
        eye: orbit.transform().translation,
    };
    let had = workshop.library.len();
    let gaze = Gaze::of(orbit);
    for (town, street) in kept.streets.iter_mut().enumerate() {
        // The camera came nearer or went away: some of the town is drawn in another detail.
        for (n, piece) in street.pieces.iter_mut().enumerate() {
            if workshop.library.len() >= had + A_DRAWING {
                break;
            }
            let now = workshop.tier(piece);
            if now != piece.tier {
                piece.tier = now;
                let shape = workshop.drawing(piece);
                street.cast.redraw(&mut commands, n, shape);
            }
        }
        for k in 0..street.rising.len() {
            let (n, age) = &mut street.rising[k];
            *age += 1;
            if let (Some(piece), Some(shown)) = (street.pieces.get(*n), street.cast.shown(*n)) {
                let mut copy = place(piece, shown.shape.clone());
                copy.place.scale.y *= settling(*age);
                street.cast.put(&mut commands, &Towns, &matte.0, *n, copy);
            }
        }
        street.rising.retain(|(_, age)| *age < SETTLES);
        let lively = workshop.stir(street, &gaze, step);
        street
            .lively
            .show(&mut commands, &Stirring, &matte.0, lively);
        if !changed {
            continue;
        }
        let tiles = scenery::building_tiles(terrain, &shown.climate, town);
        let now = scenery::buildings(terrain, &shown.climate, &shown.houses, town, &tiles);
        if now == street.buildings {
            continue;
        }
        street.pieces = workshop.pieces(&now, &street.pieces);
        // A home that went up a stage since it was last drawn settles; a new island only appears.
        street.rising.clear();
        for (n, piece) in street.pieces.iter().enumerate() {
            let now = &piece.building;
            let before = street.buildings.iter().find(|had| had.at == now.at);
            let rose = before.is_some_and(|had| part(had) < part(now) && part(had).is_some());
            if rose && !piece.ground && gaze.holds(piece.floor) {
                street.rising.push((n, 0));
            }
        }
        let copies = street.pieces.iter().map(|piece| {
            let shape = workshop.drawing(piece);
            place(piece, shape)
        });
        street.cast.show(&mut commands, &Towns, &matte.0, copies);
        street.buildings = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;
    use crate::scenery::Lot;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn a_home_that_goes_up_a_stage_settles_and_comes_to_rest() {
        assert!(settling(0) < 0.85);
        let most = (0..SETTLES).map(settling).fold(0.0, f32::max);
        assert!((1.01..1.15).contains(&most), "{most}");
        assert_eq!(settling(SETTLES), 1.0);
        assert!((settling(SETTLES - 1) - 1.0).abs() < 0.03);
    }

    #[test]
    fn only_a_finished_and_kept_building_has_something_on_its_roof() {
        let sim = Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let climate = crate::seasons::Climate::of(world);
        let houses = scenery::Houses::of(world);
        let mut halls = 0;
        for town in 0..terrain.towns.len() {
            let tiles = scenery::building_tiles(terrain, &climate, town);
            for building in scenery::buildings(terrain, &climate, &houses, town, &tiles) {
                halls += usize::from(on_the_roof(&building) == Some("prop_flag"));
                let empty = Building {
                    aged: Aged::Left { decay: 1, wear: 1 },
                    ..building
                };
                assert_eq!(on_the_roof(&empty), None);
                let rising = Building {
                    aged: Aged::Kept { part: 2, wear: 0 },
                    ..building
                };
                assert_eq!(on_the_roof(&rising), None);
            }
        }
        assert_eq!(halls, terrain.towns.len());
    }

    #[test]
    fn homes_in_the_same_state_share_a_drawing_and_a_change_touches_one_town() {
        let sim = Sim::new(42);
        let world = sim.world();
        let shown = Shown {
            climate: crate::seasons::Climate::of(world),
            houses: scenery::Houses::of(world),
        };
        let mut app = App::new();
        app.world_mut().spawn(Orbit::new(Vec2::splat(50.0)));
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<crate::look::ToonMaterial>()
            .init_resource::<Library>()
            .insert_resource(sim)
            .insert_resource(shown)
            .insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
                std::time::Duration::from_millis(100),
            ))
            .insert_resource(Paints(Palette::load().unwrap()))
            .insert_resource(Matte(Handle::default()))
            .add_systems(Update, show_towns);
        type Seen = BTreeMap<Entity, (AssetId<Mesh>, Vec3)>;
        let see = |app: &mut App| -> Seen {
            app.update();
            let world = app.world_mut();
            let mut found = world.query_filtered::<(Entity, &Mesh3d, &Transform), With<Towns>>();
            found
                .iter(world)
                .map(|(entity, mesh, place)| (entity, (mesh.0.id(), place.translation)))
                .collect()
        };
        let before = see(&mut app);
        // From the far end of the zoom to the street: other drawings in the same places.
        let world = app.world_mut();
        for mut orbit in world.query::<&mut Orbit>().iter_mut(world) {
            orbit.distance = 5.0;
        }
        // They come a few at a time.
        for _ in 0..30 {
            app.update();
        }
        let near = see(&mut app);
        assert!(near.keys().eq(before.keys()) && near != before);
        assert!(near.iter().all(|(entity, now)| now.1 == before[entity].1));
        let before = near;
        let settled = shown.climate.settled.iter().filter(|&&on| on).count();
        let homes: usize = shown.houses.standing.iter().sum();
        // Every home and every hall, and under each home of the first era its yard.
        assert_eq!(before.len(), 2 * homes + settled);
        let shapes: BTreeSet<_> = before.values().map(|(mesh, _)| *mesh).collect();
        assert!(
            shapes.len() < homes + homes / 2,
            "{} shapes for {homes} homes",
            shapes.len()
        );
        assert_eq!(before, see(&mut app));
        // A house of one town burns down: that house and its own ground change.
        let town = (0..MAX_TOWNS)
            .find(|&town| shown.houses.standing[town] > 3)
            .unwrap();
        app.world_mut().resource_mut::<Shown>().houses.lots[town][1] = Lot::Ruin;
        let after = see(&mut app);
        assert!(before.keys().eq(after.keys()));
        let changed = before
            .iter()
            .filter(|(entity, was)| after[*entity] != **was);
        assert_eq!(changed.count(), 2);
        // A town that is left goes, and only it.
        app.world_mut().resource_mut::<Shown>().climate.settled[town] = false;
        let left = see(&mut app);
        assert_eq!(
            left.len(),
            after.len() - 2 * shown.houses.standing[town] - 1
        );
        assert!(left.iter().all(|(entity, now)| after[entity] == *now));
    }
}
