//! The small movements that make the island look lived in: smoke from the hearths of the homes
//! people live in, and the wind in its trees, reeds and bushes. Both advance in held drawings,
//! twelve a second, like everything else that moves (ART_BIBLE §07), and both come from what is
//! really there: a home that stands has a hearth, a ruin has none, and only plants bend.
use crate::kit::forms::LOOKS;
use crate::renewal::{self, Eras};
use bevy::prelude::*;
use strata_sim::campaign::WorkKind;
use strata_sim::terrain::{hex_distance, Terrain};

use crate::kit::{self, disasters, motion};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Builder, Houses, Point};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;
use crate::{relief_mesh, Paints, Woods};

/// One wisp of hearth smoke at each drawing of its loop, standing at the origin.
pub fn wisps(palette: &Palette) -> Vec<ReliefMesh> {
    (0..motion::STEPS)
        .map(|step| {
            let mut b = Builder::new(palette);
            b.step = Some(step);
            disasters::smoke(&mut b, [0.0; 3], 4, 0.55);
            // Wood smoke from a kitchen fire is pale, not the dark pall of a burning house.
            let mut mesh = b.mesh;
            kit::repaint(
                &mut mesh,
                palette,
                &[("ash_mid", "rock_light"), ("rock_mid", "bone")],
            );
            mesh
        })
        .collect()
}

/// Whether a home's hearth is lit: more of them in winter, when fires burn all day, and each
/// home always the same, so smoke does not jump from roof to roof.
pub fn lit(home: usize, season: Season) -> bool {
    let lot = (home.wrapping_mul(2_654_435_761) >> 7) % 6;
    match season {
        Season::Winter => lot < 5,
        Season::Harvest => lot < 3,
        Season::Spring | Season::Summer => lot < 2,
    }
}

/// The smoke of every lit hearth at one step: each home's wisp is somewhere else in its loop.
pub fn smoke(
    hearths: &[(Point, usize)],
    wisps: &[ReliefMesh],
    season: Season,
    step: u32,
) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    if wisps.is_empty() {
        return out;
    }
    for &(at, home) in hearths {
        if !lit(home, season) {
            continue;
        }
        let drawing = (step as usize + home * 5) % wisps.len();
        kit::place(&mut out, &wisps[drawing], at, home as f32 * 0.7);
    }
    out
}

/// How hard the wind blows at a moment for a plant at `gust` along the island: a slow swell with
/// a quicker flutter on top, between about -1.3 and 1.3.
pub fn wind(seconds: f32, gust: f32) -> f32 {
    (seconds * 1.6 + gust).sin() + 0.3 * (seconds * 4.1 + gust * 1.7).sin()
}

/// The plants' vertices as the wind has them at a moment: pushed along x by each vertex's bend.
pub fn swayed(base: &[Point], bends: &[[f32; 2]], seconds: f32) -> Vec<Point> {
    base.iter()
        .zip(bends)
        .map(|(p, bend)| [p[0] + bend[0] * wind(seconds, bend[1]), p[1], p[2]])
        .collect()
}

/// The middle of the sea tile nearest a town's hall: where its ships put in and its gulls wheel.
/// `None` for a town with no sea within reach.
pub fn harbour(terrain: &Terrain, town: usize) -> Option<Point> {
    let site = terrain.towns.get(town)?.tile;
    (0..terrain.tiles.len())
        .filter(|&index| terrain.tiles[index].elevation <= terrain.sea_level)
        .map(|index| (hex_distance(index, site, terrain.width), index))
        .filter(|&(away, _)| away <= HARBOUR_REACH)
        .min()
        .map(|(_, index)| scenery::tile_point(terrain, index))
}

/// A town farther than this many tiles from the sea has no harbour.
pub const HARBOUR_REACH: i32 = 6;
/// Gulls over each harbour.
pub const GULLS: usize = 5;

/// Where gull `n` of a harbour is at a moment and which way it flies: each wheels on its own
/// circle over the water, at its own height and speed, some one way and some the other.
pub fn gull_at(harbour: Point, n: usize, seconds: f32) -> (Point, f32) {
    let radius = 0.55 + 0.22 * (n % 3) as f32;
    let turn = if n.is_multiple_of(2) { 1.0 } else { -1.0 };
    let speed = turn * (0.55 - 0.07 * (n % 4) as f32);
    let angle = seconds * speed + n as f32 * 1.9;
    let height = 0.55 + 0.12 * (n % 3) as f32 + 0.04 * (seconds * 0.7 + n as f32).sin();
    let at = [
        harbour[0] + radius * angle.cos(),
        harbour[1] + height,
        harbour[2] + radius * angle.sin(),
    ];
    // It faces along its circle: the model's head is toward +z.
    let heading = angle + turn * std::f32::consts::FRAC_PI_2;
    (
        at,
        heading.sin().atan2(heading.cos()) - std::f32::consts::FRAC_PI_2,
    )
}

/// One cargo at sea, as the view shows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voyage {
    pub from: usize,
    pub to: usize,
    /// How far along, 0 leaving to 1 arriving.
    pub done: f32,
    /// How the ship was built: as she was the day she sailed.
    pub look: u8,
}

/// The cargoes the simulation has at sea today.
pub fn voyages(sim: &Sim) -> Vec<Voyage> {
    let Some(campaign) = sim.world().campaign() else {
        return Vec::new();
    };
    let today = campaign.day();
    let eras = Eras::of(campaign);
    campaign
        .sea_cargo()
        .iter()
        .filter(|cargo| cargo.departure <= today && today <= cargo.arrival)
        .map(|cargo| Voyage {
            from: cargo.from,
            to: cargo.to,
            done: (today - cargo.departure) as f32
                / (cargo.arrival - cargo.departure).max(1) as f32,
            look: eras
                .turn(
                    cargo.departure,
                    renewal::ship(cargo.from, cargo.departure),
                    None,
                )
                .look,
        })
        .collect()
}

/// Where a ship is on its way between two harbours, and which way it points. The model lies
/// along x, so that is the way it is turned.
pub fn ship_at(from: Point, to: Point, done: f32) -> (Point, f32) {
    let t = done.clamp(0.0, 1.0);
    let at = [
        from[0] + (to[0] - from[0]) * t,
        from[1],
        from[2] + (to[2] - from[2]) * t,
    ];
    (at, (to[2] - from[2]).atan2(to[0] - from[0]))
}

/// How big a cargo ship is against the kit's fishing boat.
pub const SHIP: f32 = 1.6;

/// The life of the sea and the sky at one moment: gulls over every harbour of a settled town, a
/// ship for every cargo at sea, and a rowing boat off every finished fishery. Each rides the
/// swell in its own time.
pub fn ambient(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    voyages: &[Voyage],
    fisheries: &[usize],
    seconds: f32,
) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    let step = motion::step_at(seconds);
    let model = |id: &str, at_step: u32| {
        kit::find(id)
            .map(|model| motion::build_at(model, palette, at_step))
            .unwrap_or_default()
    };
    let harbours: Vec<Option<Point>> = (0..terrain.towns.len())
        .map(|town| harbour(terrain, town))
        .collect();
    // Gulls beat their wings a little out of time with each other.
    for (town, harbour) in harbours.iter().enumerate() {
        let Some(harbour) = harbour.filter(|_| climate.settled.get(town) == Some(&true)) else {
            continue;
        };
        for n in 0..GULLS {
            let (mut at, yaw) = gull_at(harbour, n + town * GULLS, seconds);
            // The model stands on its feet; in the air its body is what is placed.
            at[1] -= 0.012;
            let gull = model("nature_gull", step + (n as u32 * 5));
            kit::place_scaled(&mut out, &gull, at, yaw, 1.6);
        }
    }
    let swell = |n: usize| 0.008 * (seconds * 1.3 + n as f32 * 2.1).sin();
    // A town's ships are replaced one by one: old and new sail together for a while.
    let fleet: [ReliefMesh; LOOKS as usize] = std::array::from_fn(|look| {
        let look = look as u8;
        if voyages.iter().any(|voyage| voyage.look == look) {
            model(kit::forms::in_look("prop_fishing_boat", look), step)
        } else {
            ReliefMesh::default()
        }
    });
    for (n, voyage) in voyages.iter().enumerate() {
        let (Some(Some(from)), Some(Some(to))) =
            (harbours.get(voyage.from), harbours.get(voyage.to))
        else {
            continue;
        };
        let (mut at, yaw) = ship_at(*from, *to, voyage.done);
        at[1] += swell(n) - 0.01;
        let ship = &fleet[usize::from(voyage.look.min(LOOKS - 1))];
        kit::place_scaled(&mut out, ship, at, yaw, SHIP);
    }
    let boat = model("prop_rowboat", step);
    for (n, &tile) in fisheries.iter().enumerate() {
        let Some(at) = mooring(terrain, tile) else {
            continue;
        };
        kit::place(
            &mut out,
            &boat,
            [at[0], at[1] + swell(n + 7) - 0.006, at[2]],
            n as f32 * 1.3,
        );
    }
    out
}

/// Where a fishery's boat floats: on the nearest water next to its tile, a little off the shore.
pub fn mooring(terrain: &Terrain, tile: usize) -> Option<Point> {
    if tile >= terrain.tiles.len() {
        return None;
    }
    let here = scenery::tile_point(terrain, tile);
    if terrain.tiles[tile].elevation <= terrain.sea_level {
        return Some([here[0] + 0.3, here[1], here[2] + 0.22]);
    }
    let (x, y) = (tile % terrain.width, tile / terrain.width);
    (0..6)
        .filter_map(|edge| crate::relief::neighbour(terrain, x, y, edge))
        .find(|&next| terrain.tiles[next].elevation <= terrain.sea_level)
        .map(|next| {
            let sea = scenery::tile_point(terrain, next);
            [
                here[0] + (sea[0] - here[0]) * 0.8,
                sea[1],
                here[2] + (sea[2] - here[2]) * 0.8,
            ]
        })
}

/// Marks the mesh of the gulls, ships and boats.
#[derive(Component)]
pub struct Ambient;

/// Marks the mesh of the hearth smoke.
#[derive(Component)]
pub struct Hearths;

/// What the smoke and the wind were last worked out from.
#[derive(Default)]
struct Kept {
    key: Option<(Houses, u32, Climate)>,
    hearths: Vec<(Point, usize)>,
    wisps: Vec<ReliefMesh>,
    base: Vec<Point>,
    bends: Vec<[f32; 2]>,
    step: Option<u32>,
}

pub struct LifePlugin;

impl Plugin for LifePlugin {
    fn build(&self, app: &mut App) {
        // After the world has refreshed its meshes, so the wind bends this season's trees.
        app.add_systems(Update, breathe.after(crate::refresh_world));
    }
}

fn terrain_of(sim: &Sim) -> Option<&Terrain> {
    sim.world().campaign().map(|campaign| campaign.terrain())
}

#[allow(clippy::too_many_arguments)]
fn breathe(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    paints: Option<Res<Paints>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    woods: Query<&Mesh3d, With<Woods>>,
    hearths: Query<&Mesh3d, With<Hearths>>,
    ambients: Query<&Mesh3d, With<Ambient>>,
    mut kept: Local<Kept>,
) {
    let (Some(paints), Some(terrain)) = (paints, terrain_of(&sim)) else {
        return;
    };
    let palette = &paints.0;
    let world = sim.world();
    let (houses, climate) = (Houses::of(world), Climate::of(world));
    let key = (houses, sim.generation(), climate);
    let fresh = kept.key.as_ref() != Some(&key);
    if fresh {
        kept.hearths = scenery::hearths(terrain, palette, &climate, &houses);
        if kept.wisps.is_empty() {
            kept.wisps = wisps(palette);
        }
        // The woods do not mind the houses: while a town is rebuilt these change every few days.
        let woods = |(_, island, climate): &(Houses, u32, Climate)| (*island, *climate);
        if kept.key.as_ref().map(woods) != Some(woods(&key)) {
            let (mesh, bends) = scenery::trees_sway(terrain, palette, &climate);
            kept.base = mesh.positions;
            kept.bends = bends;
        }
        kept.key = Some(key);
    }
    let seconds = crate::people::stepped(time.elapsed_secs());
    let step = motion::step_at(seconds);
    if !fresh && kept.step == Some(step) {
        return;
    }
    kept.step = Some(step);
    // The wind: only the positions change, and only if the mesh on screen is this season's.
    for handle in &woods {
        if let Some(mut mesh) = meshes.get_mut(&handle.0) {
            if mesh.count_vertices() == kept.base.len() {
                mesh.insert_attribute(
                    Mesh::ATTRIBUTE_POSITION,
                    swayed(&kept.base, &kept.bends, seconds),
                );
            }
        }
    }
    // The sea and the sky.
    let fisheries: Vec<usize> = world.campaign().map_or(Vec::new(), |campaign| {
        campaign
            .works()
            .iter()
            .filter(|work| work.kind == WorkKind::Fishery && work.ready_day <= campaign.day())
            .map(|work| work.tile)
            .collect()
    });
    let afloat = ambient(
        terrain,
        palette,
        &climate,
        &voyages(&sim),
        &fisheries,
        seconds,
    );
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    if let Ok(handle) = ambients.single() {
        if let Some(mut mesh) = meshes.get_mut(&handle.0) {
            *mesh = relief_mesh(afloat);
        }
    } else if !afloat.positions.is_empty() {
        let material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow();
        commands.spawn((
            Ambient,
            Mesh3d(meshes.add(relief_mesh(afloat))),
            MeshMaterial3d(materials.add(material)),
            Transform::default(),
        ));
    }
    // The smoke.
    let built = smoke(&kept.hearths, &kept.wisps, climate.season, step);
    if let Ok(handle) = hearths.single() {
        if let Some(mut mesh) = meshes.get_mut(&handle.0) {
            *mesh = relief_mesh(built);
        }
        return;
    }
    if built.positions.is_empty() {
        return;
    }
    let material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow();
    commands.spawn((
        Hearths,
        Mesh3d(meshes.add(relief_mesh(built))),
        MeshMaterial3d(materials.add(material)),
        Transform::default(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::bounds;
    use crate::scenery::{home, Home, HOUSES_PER_TILE};
    use strata_sim::demo_world::MAX_TOWNS;

    fn island() -> (Sim, Palette) {
        (Sim::new(42), Palette::load().unwrap())
    }

    #[test]
    fn every_standing_home_has_a_hearth_over_its_own_roof_and_ruins_have_none() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = terrain_of(&sim).unwrap();
        let (climate, mut houses) = (Climate::of(world), Houses::of(world));
        let found = scenery::hearths(terrain, &palette, &climate, &houses);
        assert_eq!(found.len(), houses.standing.iter().sum::<usize>());
        // Each hearth is above the ground of its own house spot, about a roof high, and near it.
        let mut keys = std::collections::BTreeSet::new();
        for town in (0..MAX_TOWNS).filter(|&town| climate.settled[town]) {
            let spots: Vec<(usize, usize)> = scenery::building_tiles(terrain, &climate, town)
                .into_iter()
                .flat_map(|index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)))
                .take(houses.standing[town])
                .collect();
            for (nth, (index, slot)) in spots.into_iter().enumerate() {
                let key = index * HOUSES_PER_TILE + slot;
                let (at, yaw) = scenery::house_spot(terrain, index, slot);
                let size = scenery::home_size(index, slot);
                let mut home =
                    kit::build(kit::find(houses.home(town, nth).model()).unwrap(), &palette).0;
                kit::centre(&mut home);
                // The floor the house itself was given on this slope.
                let floor = crate::ground::floor(terrain, bounds(&home), at, yaw, size);
                let (hearth, _) = found
                    .iter()
                    .find(|(_, k)| *k == key)
                    .expect("a hearth per home");
                let rise = hearth[1] - floor;
                assert!(
                    (0.15..0.36).contains(&rise),
                    "a hearth {rise} over its floor"
                );
                assert!((hearth[0] - at[0]).hypot(hearth[2] - at[2]) < 0.16);
                assert!(keys.insert(key));
            }
        }
        // Homes lost to a disaster stop smoking: ruins are not counted.
        let town = (0..MAX_TOWNS)
            .find(|&town| houses.standing[town] > 2)
            .unwrap();
        houses.standing[town] -= 2;
        houses.ruined[town] += 2;
        let fewer = scenery::hearths(terrain, &palette, &climate, &houses);
        assert_eq!(fewer.len(), found.len() - 2);
        assert_eq!(Home::Ruin.hearth(), None);
        assert_eq!(
            home(houses.standing[town], houses.standing[town], false),
            Home::Ruin
        );
        // Every kind of home's hearth is at the top of its own model.
        for kind in [Home::Hut, Home::House, Home::Townhouse] {
            let mesh = kit::build(kit::find(kind.model()).unwrap(), &palette).0;
            let (_, high) = bounds(&mesh);
            let hearth = kind.hearth().unwrap();
            assert!(
                (hearth[1] - high[1]).abs() < 0.02,
                "{kind:?}: {} vs {}",
                hearth[1],
                high[1]
            );
        }
    }

    #[test]
    fn more_hearths_burn_in_winter_and_a_home_keeps_its_fire() {
        let lit_in = |season| (0..600).filter(|&home| lit(home, season)).count();
        let (summer, harvest, winter) = (
            lit_in(Season::Summer),
            lit_in(Season::Harvest),
            lit_in(Season::Winter),
        );
        assert!(summer > 100 && summer < harvest && harvest < winter && winter < 600);
        // A home lit in summer is lit all year: fires are added in the cold, not moved.
        for home in 0..600 {
            if lit(home, Season::Summer) {
                assert!(lit(home, Season::Harvest) && lit(home, Season::Winter));
            }
        }
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = terrain_of(&sim).unwrap();
        let hearths = scenery::hearths(terrain, &palette, &Climate::of(world), &Houses::of(world));
        let wisps = wisps(&palette);
        assert_eq!(wisps.len(), motion::STEPS as usize);
        assert!(
            wisps.windows(2).any(|pair| pair[0] != pair[1]),
            "the smoke rises"
        );
        let cold = smoke(&hearths, &wisps, Season::Winter, 0);
        let warm = smoke(&hearths, &wisps, Season::Summer, 0);
        assert!(!warm.positions.is_empty());
        assert!(cold.positions.len() > warm.positions.len());
        // The smoke moves, the loop closes, and it never dips under the roofs it rises from.
        assert_ne!(cold, smoke(&hearths, &wisps, Season::Winter, 3));
        assert_eq!(cold, smoke(&hearths, &wisps, Season::Winter, motion::STEPS));
        let lowest = hearths.iter().map(|(at, _)| at[1]).fold(f32::MAX, f32::min);
        assert!(bounds(&cold).0[1] >= lowest - 1e-4);
        assert!(smoke(&[], &wisps, Season::Winter, 0).positions.is_empty());
    }

    #[test]
    fn the_wind_bends_the_tops_of_plants_and_never_their_feet() {
        let (sim, palette) = island();
        let terrain = terrain_of(&sim).unwrap();
        let climate = Climate::of(sim.world());
        let (mesh, bends) = scenery::trees_sway(terrain, &palette, &climate);
        assert_eq!(mesh, scenery::trees(terrain, &palette, &climate));
        assert_eq!(bends.len(), mesh.positions.len());
        assert!(bends
            .iter()
            .all(|bend| bend[0] >= 0.0 && bend[0].is_finite()));
        // Something sways, and nothing is pushed farther than a twentieth of the tallest tree.
        let most = bends.iter().map(|bend| bend[0]).fold(0.0, f32::max);
        let (_, top) = bounds(&mesh);
        assert!(
            most > 0.0 && most <= scenery::SWAY * top[1] + 1e-5,
            "{most}"
        );
        // The wind stays within its bounds and changes with time and place.
        for k in 0..200 {
            let gust = wind(k as f32 * 0.13, k as f32 * 0.7);
            assert!(gust.abs() <= 1.3 + 1e-5);
        }
        assert_ne!(wind(0.0, 0.0), wind(0.5, 0.0));
        assert_ne!(wind(1.0, 0.0), wind(1.0, 2.0));
        let now = swayed(&mesh.positions, &bends, 1.0);
        let later = swayed(&mesh.positions, &bends, 1.5);
        assert_eq!(now.len(), mesh.positions.len());
        assert_ne!(now, later);
        for ((still, moved), bend) in mesh.positions.iter().zip(&now).zip(&bends) {
            // Only sideways, never more than its bend allows, and not at all where it is zero.
            assert_eq!((still[1], still[2]), (moved[1], moved[2]));
            // A float far from the origin cannot hold a millionth: allow what it can resolve.
            let grain = still[0].abs() * 4.0 * f32::EPSILON + 1e-6;
            assert!((moved[0] - still[0]).abs() <= bend[0] * 1.3 + grain);
            if bend[0] == 0.0 {
                assert_eq!(still[0], moved[0]);
            }
        }
    }

    #[test]
    fn gulls_wheel_over_the_water_of_settled_towns_and_beat_their_wings() {
        let (sim, palette) = island();
        let terrain = terrain_of(&sim).unwrap();
        let climate = Climate::of(sim.world());
        let mut coastal = 0;
        for town in 0..terrain.towns.len() {
            let Some(at) = harbour(terrain, town) else {
                continue;
            };
            coastal += 1;
            // A harbour is on the sea, within reach of the hall.
            assert_eq!(at[1], 0.0);
            let hall = scenery::tile_point(terrain, terrain.towns[town].tile);
            assert!((at[0] - hall[0]).hypot(at[2] - hall[2]) < HARBOUR_REACH as f32 * 1.2);
            for n in 0..GULLS {
                for k in 0..40 {
                    let (gull, yaw) = gull_at(at, n, k as f32 * 0.3);
                    assert!(
                        gull[1] > 0.4 && gull[1] < 1.0,
                        "a gull at height {}",
                        gull[1]
                    );
                    assert!((gull[0] - at[0]).hypot(gull[2] - at[2]) < 1.1);
                    assert!(yaw.is_finite());
                }
                // It moves, and no two gulls of a harbour share a place.
                assert_ne!(gull_at(at, n, 0.0).0, gull_at(at, n, 1.0).0);
                assert_ne!(gull_at(at, n, 0.0).0, gull_at(at, (n + 1) % GULLS, 0.0).0);
            }
        }
        assert!(coastal > 0, "an island with no town by the sea");
        let now = ambient(terrain, &palette, &climate, &[], &[], 1.0);
        assert!(!now.positions.is_empty());
        assert_ne!(now, ambient(terrain, &palette, &climate, &[], &[], 1.25));
        assert!(now.positions.iter().flatten().all(|v| v.is_finite()));
        // An empty island has no gulls: they follow the people.
        let mut empty = climate;
        empty.settled = [false; MAX_TOWNS];
        assert!(ambient(terrain, &palette, &empty, &[], &[], 1.0)
            .positions
            .is_empty());
        // The gull itself flaps.
        let gull = kit::find("nature_gull").unwrap();
        assert!(motion::moves(gull, &palette));
    }

    #[test]
    fn a_ship_sails_for_every_cargo_and_a_boat_floats_off_every_fishery() {
        let (sim, palette) = island();
        let terrain = terrain_of(&sim).unwrap();
        let climate = Climate::of(sim.world());
        // A new world has nothing at sea.
        assert!(voyages(&sim).is_empty());
        let harbours: Vec<usize> = (0..terrain.towns.len())
            .filter(|&town| harbour(terrain, town).is_some())
            .collect();
        let quiet = ambient(terrain, &palette, &climate, &[], &[], 2.0);
        if harbours.len() >= 2 {
            let (from, to) = (harbours[0], harbours[1]);
            let (a, b) = (
                harbour(terrain, from).unwrap(),
                harbour(terrain, to).unwrap(),
            );
            // It leaves one harbour, arrives at the other and points the way it goes.
            assert_eq!(ship_at(a, b, 0.0).0, a);
            let (end, yaw) = ship_at(a, b, 1.0);
            assert!((end[0] - b[0]).abs() < 1e-5 && (end[2] - b[2]).abs() < 1e-5);
            assert!((yaw.cos() * (b[0] - a[0]) + yaw.sin() * (b[2] - a[2])) > 0.0);
            let (half, _) = ship_at(a, b, 0.5);
            assert!((half[0] - (a[0] + b[0]) / 2.0).abs() < 1e-5);
            assert_eq!(ship_at(a, b, 7.0).0, end, "a late ship waits in harbour");
            let voyage = Voyage {
                from,
                to,
                done: 0.4,
                look: 0,
            };
            let sailing = ambient(terrain, &palette, &climate, &[voyage], &[], 2.0);
            assert!(sailing.positions.len() > quiet.positions.len());
            // A cargo to a town with no harbour shows no ship rather than one on land.
            let nowhere = Voyage {
                from,
                to: 99,
                done: 0.4,
                look: 0,
            };
            assert_eq!(
                ambient(terrain, &palette, &climate, &[nowhere], &[], 2.0),
                quiet
            );
        }
        // A fishery on the coast has a boat on the water beside it; one inland has none.
        let coast = (0..terrain.tiles.len()).find(|&tile| {
            terrain.tiles[tile].elevation > terrain.sea_level && mooring(terrain, tile).is_some()
        });
        let tile = coast.expect("an island has a coast");
        let moored = mooring(terrain, tile).unwrap();
        assert_eq!(moored[1], 0.0);
        let land = scenery::tile_point(terrain, tile);
        assert!((moored[0] - land[0]).hypot(moored[2] - land[2]) < 1.2);
        let fishing = ambient(terrain, &palette, &climate, &[], &[tile], 2.0);
        assert!(fishing.positions.len() > quiet.positions.len());
        let inland = (0..terrain.tiles.len())
            .find(|&tile| {
                terrain.tiles[tile].elevation > terrain.sea_level
                    && mooring(terrain, tile).is_none()
            })
            .expect("an island has an inland");
        assert_eq!(
            ambient(terrain, &palette, &climate, &[], &[inland], 2.0),
            quiet
        );
        assert_eq!(mooring(terrain, usize::MAX), None);
    }
}
