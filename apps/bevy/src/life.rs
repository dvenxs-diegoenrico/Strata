//! The small movements that make the island look lived in: smoke from the hearths of the homes
//! people live in, and the wind in its trees, reeds and bushes. Both advance in held drawings,
//! twelve a second, like everything else that moves (ART_BIBLE §07), and both come from what is
//! really there: a home that stands has a hearth, a ruin has none, and only plants bend.
use bevy::prelude::*;
use strata_sim::terrain::Terrain;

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
        let (mesh, bends) = scenery::trees_sway(terrain, palette, &climate);
        kept.base = mesh.positions;
        kept.bends = bends;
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
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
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
    use strata_sim::demo_world::TOWN_COUNT;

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
        for town in (0..TOWN_COUNT).filter(|&town| climate.settled[town]) {
            let spots: Vec<(usize, usize)> = scenery::building_tiles(terrain, &climate, town)
                .into_iter()
                .flat_map(|index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)))
                .take(houses.standing[town])
                .collect();
            for (index, slot) in spots {
                let key = index * HOUSES_PER_TILE + slot;
                let (at, _) = scenery::house_spot(terrain, index, slot);
                let (hearth, _) = found
                    .iter()
                    .find(|(_, k)| *k == key)
                    .expect("a hearth per home");
                let rise = hearth[1] - at[1];
                assert!(
                    (0.15..0.36).contains(&rise),
                    "a hearth {rise} over its floor"
                );
                assert!((hearth[0] - at[0]).hypot(hearth[2] - at[2]) < 0.16);
                assert!(keys.insert(key));
            }
        }
        // Homes lost to a disaster stop smoking: ruins are not counted.
        let town = (0..TOWN_COUNT)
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
            assert!((moved[0] - still[0]).abs() <= bend[0] * 1.3 + 1e-6);
            if bend[0] == 0.0 {
                assert_eq!(still[0], moved[0]);
            }
        }
    }
}
