//! The small movements that make the island look lived in: smoke from the hearths of the homes
//! people live in, the wind (which `woods` bends its plants by), the gulls and what sails. All
//! advance in held drawings, twelve a second, like everything else that moves (ART_BIBLE §07),
//! and all come from what is really there: a home that stands has a hearth, a ruin has none.
use crate::kit::forms::LOOKS;
use crate::renewal::{self, Eras};
use bevy::prelude::*;
use std::collections::BTreeMap;
use strata_sim::campaign::WorkKind;
use strata_sim::terrain::{hex_distance, Terrain};

use crate::camera::Orbit;
use crate::kit::{self, disasters, motion};
use crate::library::{Cast, Copy, Gaze, Library};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Builder, Point};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;
use crate::{Paints, Shown};

/// One wisp of hearth smoke at one drawing of its loop, standing at the origin.
pub fn wisp(palette: &Palette, step: u32) -> ReliefMesh {
    let mut b = Builder::new(palette);
    b.step = Some(step);
    // Pale wood smoke, not the dark pall of a burning house.
    disasters::hearth_smoke(&mut b, [0.0; 3], 5, 0.55);
    b.mesh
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

/// The smoke of one hearth: where it rises, which way it is turned and which drawing of its loop
/// it begins at, so no two neighbours puff together.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wisp {
    pub at: Point,
    pub yaw: f32,
    pub late: u32,
}

/// The smoke of every hearth that is lit this season.
pub fn smoke(hearths: &[(Point, usize)], season: Season) -> Vec<Wisp> {
    hearths
        .iter()
        .filter(|&&(_, home)| lit(home, season))
        .map(|&(at, home)| Wisp {
            at,
            yaw: home as f32 * 0.7,
            late: (home * 5) as u32 % motion::STEPS,
        })
        .collect()
}

/// The hardest the wind blows, one way or the other.
pub const GUST: f32 = 1.3;

/// How hard the wind blows at a moment for a plant at `gust` along the island: a slow swell with
/// a quicker flutter on top, never over `GUST`.
pub fn wind(seconds: f32, gust: f32) -> f32 {
    (seconds * 1.6 + gust).sin() + 0.3 * (seconds * 4.1 + gust * 1.7).sin()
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

/// Something afloat or on the wing: a model of the kit at one drawing of its loop, and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Afloat {
    pub model: &'static str,
    pub step: u32,
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
}

/// The life of the sea and the sky at one moment: gulls over every harbour of a settled town, a
/// ship for every cargo at sea, and a rowing boat off every finished fishery. Each rides the
/// swell in its own time. `harbours` are the towns' (`harbour`).
pub fn ambient(
    terrain: &Terrain,
    harbours: &[Option<Point>],
    climate: &Climate,
    voyages: &[Voyage],
    fisheries: &[usize],
    seconds: f32,
) -> Vec<Afloat> {
    let mut out = Vec::new();
    let step = motion::step_at(seconds);
    // Gulls beat their wings a little out of time with each other.
    for (town, harbour) in harbours.iter().enumerate() {
        let Some(harbour) = harbour.filter(|_| climate.settled.get(town) == Some(&true)) else {
            continue;
        };
        for n in 0..GULLS {
            let (mut at, yaw) = gull_at(harbour, n + town * GULLS, seconds);
            // The model stands on its feet; in the air its body is what is placed.
            at[1] -= 0.012;
            out.push(Afloat {
                model: "nature_gull",
                step: (step + n as u32 * 5) % motion::STEPS,
                at,
                yaw,
                scale: 1.6,
            });
        }
    }
    let swell = |n: usize| 0.008 * (seconds * 1.3 + n as f32 * 2.1).sin();
    // A town's ships are replaced one by one: old and new sail together for a while.
    for (n, voyage) in voyages.iter().enumerate() {
        let (Some(Some(from)), Some(Some(to))) =
            (harbours.get(voyage.from), harbours.get(voyage.to))
        else {
            continue;
        };
        let (mut at, yaw) = ship_at(*from, *to, voyage.done);
        at[1] += swell(n) - 0.01;
        out.push(Afloat {
            model: kit::forms::in_look("prop_fishing_boat", voyage.look.min(LOOKS - 1)),
            step,
            at,
            yaw,
            scale: SHIP,
        });
    }
    for (n, &tile) in fisheries.iter().enumerate() {
        let Some(at) = mooring(terrain, tile) else {
            continue;
        };
        out.push(Afloat {
            model: "prop_rowboat",
            step,
            at: [at[0], at[1] + swell(n + 7) - 0.006, at[2]],
            yaw: n as f32 * 1.3,
            scale: 1.0,
        });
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

/// Marks a gull, a ship or a boat.
#[derive(Component, Clone)]
pub struct Ambient;

/// Marks the smoke of a hearth.
#[derive(Component, Clone)]
pub struct Hearths;

/// What the smoke, the gulls and the boats were last worked out from, and what shows them.
#[derive(Default)]
struct Kept {
    island: Option<u32>,
    shown: Option<Shown>,
    harbours: Vec<Option<Point>>,
    smoke: Vec<Wisp>,
    /// The drawing each wisp is at: it holds still where nobody is looking.
    drawing: Vec<u32>,
    /// The drawings of the loops, kept so that none is made again each time round.
    wisps: Vec<Handle<Mesh>>,
    afloat: BTreeMap<(&'static str, u32), Handle<Mesh>>,
    material: Handle<ToonMaterial>,
    smoking: Cast,
    sailing: Cast,
    step: Option<u32>,
}

pub struct LifePlugin;

impl Plugin for LifePlugin {
    fn build(&self, app: &mut App) {
        // After the island is the one of today.
        app.add_systems(Update, breathe.after(crate::refresh_world));
    }
}

#[allow(clippy::too_many_arguments)]
fn breathe(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    time: Res<Time>,
    paints: Res<Paints>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    cameras: Query<&Orbit>,
    mut kept: Local<Kept>,
) {
    let Some(campaign) = sim.world().campaign() else {
        return;
    };
    let (terrain, palette, kept) = (campaign.terrain(), &paints.0, &mut *kept);
    let climate = &shown.climate;
    if kept.island != Some(sim.generation()) {
        kept.island = Some(sim.generation());
        kept.shown = None;
        kept.harbours = (0..terrain.towns.len())
            .map(|town| harbour(terrain, town))
            .collect();
        kept.smoking.clear(&mut commands);
        kept.sailing.clear(&mut commands);
        let cool = palette.get("muted_blue").unwrap_or(palette.ink);
        let mut material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow();
        material.set_season(climate.season);
        kept.material = materials.add(material);
    }
    let fresh = kept.shown.as_ref() != Some(&*shown);
    if fresh {
        kept.shown = Some(*shown);
        let hearths = scenery::hearths(terrain, palette, climate, &shown.houses);
        kept.smoke = smoke(&hearths, climate.season);
        kept.drawing = kept.smoke.iter().map(|wisp| wisp.late).collect();
    }
    let seconds = crate::people::stepped(time.elapsed_secs());
    let step = motion::step_at(seconds);
    if !fresh && kept.step == Some(step) {
        return;
    }
    kept.step = Some(step);
    // The smoke.
    if kept.wisps.is_empty() {
        kept.wisps = (0..motion::STEPS)
            .filter_map(|n| library.shape(&mut meshes, &format!("wisp/{n}"), || wisp(palette, n)))
            .collect();
    }
    let gaze = cameras.iter().next().map(Gaze::of);
    for (wisp, drawing) in kept.smoke.iter().zip(&mut kept.drawing) {
        if gaze.is_none_or(|gaze| gaze.holds(wisp.at)) {
            *drawing = (step + wisp.late) % motion::STEPS;
        }
    }
    let smoke = kept.smoke.iter().zip(&kept.drawing);
    let smoke = smoke.filter_map(|(wisp, &n)| {
        let shape = kept.wisps.get(n as usize)?.clone();
        Some(Copy::at(shape, wisp.at, wisp.yaw, 1.0))
    });
    kept.smoking
        .show(&mut commands, &Hearths, &kept.material, smoke);
    // The sea and the sky.
    let fisheries: Vec<usize> = campaign
        .works()
        .iter()
        .filter(|work| work.kind == WorkKind::Fishery && work.ready_day <= campaign.day())
        .map(|work| work.tile)
        .collect();
    let voyages = voyages(&sim);
    let mut afloat = Vec::new();
    for thing in ambient(
        terrain,
        &kept.harbours,
        climate,
        &voyages,
        &fisheries,
        seconds,
    ) {
        let key = (thing.model, thing.step);
        let shape = kept.afloat.entry(key).or_insert_with(|| {
            let name = format!("afloat/{}/{}", thing.model, thing.step);
            let made = library.shape(&mut meshes, &name, || {
                kit::find(thing.model)
                    .map(|model| motion::build_at(model, palette, thing.step))
                    .unwrap_or_default()
            });
            made.unwrap_or_default()
        });
        afloat.push(Copy::at(shape.clone(), thing.at, thing.yaw, thing.scale));
    }
    kept.sailing
        .show(&mut commands, &Ambient, &kept.material, afloat);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::bounds;
    use crate::scenery::{home, Home, Houses, HOUSES_PER_TILE};
    use strata_sim::demo_world::MAX_TOWNS;

    fn terrain_of(sim: &Sim) -> Option<&Terrain> {
        sim.world().campaign().map(|campaign| campaign.terrain())
    }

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
        let wisps: Vec<ReliefMesh> = (0..motion::STEPS)
            .map(|step| wisp(&palette, step))
            .collect();
        assert!(
            wisps.windows(2).all(|pair| pair[0] != pair[1]),
            "the smoke rises"
        );
        let cold = smoke(&hearths, Season::Winter);
        let warm = smoke(&hearths, Season::Summer);
        assert!(!warm.is_empty());
        assert!(cold.len() > warm.len());
        // Each wisp is over its hearth and never dips under the roof it rises from, the loop
        // closes, and neighbours are somewhere else in it.
        assert!(cold
            .iter()
            .all(|wisp| hearths.iter().any(|(at, _)| *at == wisp.at)));
        assert!(wisps.iter().all(|drawn| bounds(drawn).0[1] >= -1e-4));
        assert_eq!(wisp(&palette, 0), wisp(&palette, motion::STEPS));
        let late: std::collections::BTreeSet<u32> = cold.iter().map(|wisp| wisp.late).collect();
        assert!(late.len() > 3 && late.iter().all(|&late| late < motion::STEPS));
        assert!(smoke(&[], Season::Winter).is_empty());
    }

    #[test]
    fn the_wind_stays_within_its_bounds_and_changes_with_time_and_place() {
        for k in 0..200 {
            let gust = wind(k as f32 * 0.13, k as f32 * 0.7);
            assert!(gust.abs() <= GUST + 1e-5);
        }
        assert_ne!(wind(0.0, 0.0), wind(0.5, 0.0));
        assert_ne!(wind(1.0, 0.0), wind(1.0, 2.0));
    }

    #[test]
    fn gulls_wheel_over_the_water_of_settled_towns_and_beat_their_wings() {
        let (sim, palette) = island();
        let terrain = terrain_of(&sim).unwrap();
        let climate = Climate::of(sim.world());
        let harbours: Vec<Option<Point>> = (0..terrain.towns.len())
            .map(|town| harbour(terrain, town))
            .collect();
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
        let now = ambient(terrain, &harbours, &climate, &[], &[], 1.0);
        assert!(!now.is_empty());
        assert_ne!(now, ambient(terrain, &harbours, &climate, &[], &[], 1.25));
        assert!(now.iter().all(|gull| gull.at.iter().all(|v| v.is_finite())));
        // An empty island has no gulls: they follow the people.
        let mut empty = climate;
        empty.settled = [false; MAX_TOWNS];
        assert!(ambient(terrain, &harbours, &empty, &[], &[], 1.0).is_empty());
        // The gull itself flaps.
        let gull = kit::find("nature_gull").unwrap();
        assert!(motion::moves(gull, &palette));
    }

    #[test]
    fn a_ship_sails_for_every_cargo_and_a_boat_floats_off_every_fishery() {
        let (sim, _) = island();
        let terrain = terrain_of(&sim).unwrap();
        let climate = Climate::of(sim.world());
        // A new world has nothing at sea.
        assert!(voyages(&sim).is_empty());
        let harbours: Vec<Option<Point>> = (0..terrain.towns.len())
            .map(|town| harbour(terrain, town))
            .collect();
        let coastal: Vec<usize> = (0..harbours.len())
            .filter(|&town| harbours[town].is_some())
            .collect();
        let quiet = ambient(terrain, &harbours, &climate, &[], &[], 2.0);
        if coastal.len() >= 2 {
            let (from, to) = (coastal[0], coastal[1]);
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
            let sailing = ambient(terrain, &harbours, &climate, &[voyage], &[], 2.0);
            assert!(sailing.len() > quiet.len());
            // A cargo to a town with no harbour shows no ship rather than one on land.
            let nowhere = Voyage {
                from,
                to: 99,
                done: 0.4,
                look: 0,
            };
            assert_eq!(
                ambient(terrain, &harbours, &climate, &[nowhere], &[], 2.0),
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
        let fishing = ambient(terrain, &harbours, &climate, &[], &[tile], 2.0);
        assert!(fishing.len() > quiet.len());
        let inland = (0..terrain.tiles.len())
            .find(|&tile| {
                terrain.tiles[tile].elevation > terrain.sea_level
                    && mooring(terrain, tile).is_none()
            })
            .expect("an island has an inland");
        assert_eq!(
            ambient(terrain, &harbours, &climate, &[], &[inland], 2.0),
            quiet
        );
        assert_eq!(mooring(terrain, usize::MAX), None);
    }
}
