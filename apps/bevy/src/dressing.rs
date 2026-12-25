//! Set dressing: the small things that make a town look lived in. Hens by the doors, washing on
//! the line, flowers or firewood by the wall, a well and a bench on the plaza, sheep at the edge
//! of town, scarecrows and haystacks in the fields. None of it is in the simulation (a decision
//! of 2026-12-25: dressing is allowed), but it is not noise either: what a home shows is fixed by
//! where it stands, it follows the season, and it grows and shrinks with the town.
use bevy::prelude::*;
use strata_sim::demo_world::TOWN_COUNT;
use strata_sim::terrain::Terrain;

use crate::kit::{self, motion};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::{self, scatter, ReliefMesh};
use crate::scenery::{self, Houses, Point, Stock, HOUSES_PER_TILE};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;
use crate::{relief_mesh, Paints};

/// One thing set down: which model, where, turned how, and where in its loop it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub model: &'static str,
    pub at: Point,
    pub yaw: f32,
    /// Added to the step, so two hens do not peck together.
    pub beat: u32,
    /// Size against a grown animal: the young are small and grow through the year.
    pub scale: f32,
    /// How it is painted: grown, a chick in its yellow down, or an old dog gone grey.
    pub coat: Coat,
}

/// The coat of an animal at its age.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Coat {
    #[default]
    Grown,
    Chick,
    Grey,
}

impl Coat {
    fn key(self) -> &'static str {
        match self {
            Coat::Grown => "",
            Coat::Chick => "chick",
            Coat::Grey => "grey",
        }
    }

    /// The colors it swaps on the grown animal's model.
    fn paints(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Coat::Grown => &[],
            Coat::Chick => &[
                ("bone", "pale_gold"),
                ("plaster_shadow", "brass"),
                ("berry", "pale_gold"),
            ],
            Coat::Grey => &[("wood_light", "hair_white"), ("wood_dark", "rock_mid")],
        }
    }
}

/// How far to the side of a home its yard things stand: clear of its wall, short of the next
/// home.
pub const YARD: f32 = 0.185;
/// How far from the middle of the plaza its furniture stands: outside the ring people stand on.
pub const PLAZA_EDGE: f32 = 0.43;
/// One sheep for every this many people, between `MIN_FLOCK` and `MAX_FLOCK`.
pub const PEOPLE_PER_SHEEP: usize = 40;
pub const MIN_FLOCK: usize = 2;
pub const MAX_FLOCK: usize = 9;

/// A point `side` to the right and `ahead` in front of a home that stands at `at` facing `yaw`.
fn beside(at: Point, yaw: f32, side: f32, ahead: f32) -> Point {
    let (s, c) = yaw.sin_cos();
    [
        at[0] + side * c - ahead * s,
        at[1],
        at[2] + side * s + ahead * c,
    ]
}

/// What stands in the yard of the home on this spot, this season. A home's lot is fixed by its
/// spot, so the hens of one house stay its hens; the season changes what the lot means: washing
/// and flowers in the warm months, firewood in the cold ones.
pub fn yard_of(spot: usize, season: Season) -> Vec<(&'static str, f32, f32)> {
    let lot = scatter(spot * 37 + 11) as usize;
    let cold = season == Season::Winter;
    let warm = matches!(season, Season::Spring | Season::Summer);
    let mut things = Vec::new();
    // (model, to the side, ahead): left of the house, right of it, or by the door.
    if lot.is_multiple_of(5) && !cold {
        things.push(("prop_laundry", -YARD, -0.02));
    }
    if lot % 4 == 1 && !warm {
        things.push(("prop_logpile", YARD, -0.04));
    }
    if lot % 4 == 2 && warm {
        things.push(("nature_flowers", YARD * 0.85, 0.07));
    }
    if lot.is_multiple_of(3) && !cold {
        things.push(("animal_hen", 0.05, 0.16));
        things.push(("animal_hen", 0.09, 0.19));
    }
    if lot % 7 == 3 {
        things.push(("prop_barrel", -0.15, 0.1));
    }
    if lot % 11 == 5 {
        things.push(("animal_dog", -0.06, 0.17));
    }
    if lot % 13 == 6 {
        things.push(("animal_cat", 0.13, 0.12));
    }
    things
}

/// How big the young born this spring are by each season: half grown in spring, nearly grown
/// by winter, and counted with the grown the year after.
pub fn young(season: Season) -> Option<f32> {
    match season {
        Season::Spring => Some(0.45),
        Season::Summer => Some(0.62),
        Season::Harvest => Some(0.8),
        Season::Winter => None,
    }
}

/// A pet at this home this year: its size and coat. A dog or a cat lives twelve years: a
/// pup the first, half grown the second, and grey about the muzzle in its last three.
pub fn pet(spot: usize, year: u32) -> (f32, Coat) {
    let age = (year + scatter(spot * 13 + 2)) % 12;
    match age {
        0 => (0.55, Coat::Grown),
        1 => (0.8, Coat::Grown),
        9.. => (1.0, Coat::Grey),
        _ => (1.0, Coat::Grown),
    }
}

/// How many sheep a town of this many standing homes keeps.
pub fn flock(standing: usize) -> usize {
    if standing == 0 {
        return 0;
    }
    (standing * scenery::PEOPLE_PER_HOUSE as usize / PEOPLE_PER_SHEEP).clamp(MIN_FLOCK, MAX_FLOCK)
}

/// The furniture of a plaza this season: (model, angle round the hall).
pub fn plaza_of(season: Season) -> Vec<(&'static str, f32)> {
    let mut things = vec![("prop_well", 0.6), ("prop_bench", 2.4), ("prop_stall", 3.9)];
    things.push(if season == Season::Winter {
        ("prop_brazier", 5.2)
    } else {
        ("prop_lamp", 5.2)
    });
    things
}

/// Everything set down on the island.
pub fn pieces(terrain: &Terrain, climate: &Climate, houses: &Houses) -> Vec<Piece> {
    let mut out = Vec::new();
    let season = climate.season;
    for town in 0..TOWN_COUNT.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let standing = houses.standing[town];
        let site = scenery::tile_point(terrain, terrain.towns[town].tile);
        for (n, (model, angle)) in plaza_of(season).into_iter().enumerate() {
            let at = [
                site[0] + PLAZA_EDGE * angle.cos(),
                site[1],
                site[2] + PLAZA_EDGE * angle.sin(),
            ];
            out.push(Piece {
                model,
                at,
                // Furniture faces the middle of the plaza.
                yaw: -(site[0] - at[0]).atan2(site[2] - at[2]),
                beat: n as u32 * 3,
                scale: 1.0,
                coat: Coat::Grown,
            });
        }
        let tiles = scenery::building_tiles(terrain, climate, town);
        let spots = tiles
            .iter()
            .flat_map(|&index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)));
        for (index, slot) in spots.take(standing) {
            let spot = index * HOUSES_PER_TILE + slot;
            let (at, yaw) = scenery::house_spot(terrain, index, slot);
            let yard = yard_of(spot, season);
            let hens = yard.iter().any(|(model, _, _)| *model == "animal_hen");
            for (k, (model, side, ahead)) in yard.into_iter().enumerate() {
                let (scale, coat) = match model {
                    "animal_dog" | "animal_cat" => pet(spot, climate.year),
                    _ => (1.0, Coat::Grown),
                };
                out.push(Piece {
                    model,
                    at: beside(at, yaw, side, ahead),
                    yaw: yaw + (scatter(spot + k * 5) % 5) as f32 * 0.5,
                    beat: scatter(spot * 3 + k) % motion::STEPS,
                    scale,
                    coat: if model == "animal_dog" {
                        coat
                    } else {
                        Coat::Grown
                    },
                });
            }
            // This spring's chicks follow the hens, yellow until they feather.
            if let Some(size) = young(season).filter(|_| hens) {
                for n in 0..3 {
                    out.push(Piece {
                        model: "animal_hen",
                        at: beside(
                            at,
                            yaw,
                            0.03 + 0.016 * n as f32,
                            0.2 + 0.012 * (n % 2) as f32,
                        ),
                        yaw: yaw + n as f32 * 1.1,
                        beat: (scatter(spot * 5 + n) + 3) % motion::STEPS,
                        scale: size,
                        coat: if season == Season::Harvest {
                            Coat::Grown
                        } else {
                            Coat::Chick
                        },
                    });
                }
            }
        }
        // The flock grazes on the last of the town's building land, past the houses and yards.
        if let Some(&pasture) = tiles.last() {
            let centre = scenery::tile_point(terrain, pasture);
            for n in 0..flock(standing) {
                let h = scatter(pasture * 7 + n * 13 + 1);
                let angle = (h % 360) as f32 * std::f32::consts::TAU / 360.0;
                let reach = 0.1 + (h % 23) as f32 * 0.012;
                out.push(Piece {
                    model: "animal_sheep",
                    at: [
                        centre[0] + reach * angle.cos(),
                        centre[1],
                        centre[2] + reach * angle.sin(),
                    ],
                    yaw: (h % 628) as f32 * 0.01,
                    beat: h % motion::STEPS,
                    scale: 1.0,
                    coat: Coat::Grown,
                });
                // One ewe in three has a lamb at her side from spring, growing till winter.
                if let Some(size) = young(season).filter(|_| n % 3 == 0) {
                    out.push(Piece {
                        model: "animal_sheep",
                        at: [
                            centre[0] + (reach + 0.035) * angle.cos(),
                            centre[1],
                            centre[2] + (reach + 0.035) * angle.sin(),
                        ],
                        yaw: (h % 628) as f32 * 0.01 + 0.6,
                        beat: (h + 5) % motion::STEPS,
                        scale: size,
                        coat: Coat::Grown,
                    });
                }
            }
        }
        // The fields: a scarecrow while the crop grows, haystacks once it is in.
        for index in 0..terrain.tiles.len() {
            if relief::is_field(terrain, index, climate) != Some(town) {
                continue;
            }
            let lot = scatter(index * 19 + 5) as usize;
            let [x, y, z] = scenery::tile_point(terrain, index);
            if season != Season::Winter && season != Season::Harvest && lot.is_multiple_of(4) {
                out.push(Piece {
                    model: "prop_scarecrow",
                    at: [x + 0.12, y, z - 0.08],
                    yaw: (lot % 6) as f32,
                    beat: (lot % motion::STEPS as usize) as u32,
                    scale: 1.0,
                    coat: Coat::Grown,
                });
            }
            if season == Season::Harvest && lot.is_multiple_of(2) {
                for k in 0..1 + lot % 3 {
                    let a = (lot + k * 97) as f32 * 0.7;
                    out.push(Piece {
                        model: "prop_haystack",
                        at: [x + 0.2 * a.cos(), y, z + 0.2 * a.sin()],
                        yaw: a,
                        beat: 0,
                        scale: 1.0,
                        coat: Coat::Grown,
                    });
                }
            }
        }
    }
    out
}

/// The pieces as one mesh at one drawing of their loops.
pub fn mesh(palette: &Palette, pieces: &[Piece], step: Option<u32>) -> ReliefMesh {
    let mut stock = Stock::new(palette);
    let mut out = ReliefMesh::default();
    for piece in pieces {
        let at_step = step.map(|step| (step + piece.beat) % motion::STEPS);
        let mesh = stock.get_at(piece.model, piece.coat.key(), piece.coat.paints(), at_step);
        kit::place_scaled(&mut out, mesh, piece.at, piece.yaw, piece.scale);
    }
    out
}

/// Marks the mesh of the set dressing.
#[derive(Component)]
pub struct Dressing;

pub struct DressingPlugin;

impl Plugin for DressingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, dress);
    }
}

#[derive(Default)]
struct Kept {
    key: Option<(Houses, u32, Climate)>,
    pieces: Vec<Piece>,
    step: Option<u32>,
}

#[allow(clippy::too_many_arguments)]
fn dress(
    mut commands: Commands,
    sim: Res<Sim>,
    time: Res<Time>,
    paints: Option<Res<Paints>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    dressed: Query<&Mesh3d, With<Dressing>>,
    mut kept: Local<Kept>,
) {
    let Some(paints) = paints else {
        return;
    };
    let world = sim.world();
    let Some(campaign) = world.campaign() else {
        return;
    };
    let (houses, climate) = (Houses::of(world), Climate::of(world));
    let key = (houses, sim.generation(), climate);
    let fresh = kept.key.as_ref() != Some(&key);
    if fresh {
        kept.pieces = pieces(campaign.terrain(), &climate, &houses);
        kept.key = Some(key);
    }
    let step = motion::step_at(crate::people::stepped(time.elapsed_secs()));
    if !fresh && kept.step == Some(step) {
        return;
    }
    kept.step = Some(step);
    let palette = &paints.0;
    let built = mesh(palette, &kept.pieces, Some(step));
    if let Ok(handle) = dressed.single() {
        if let Some(mut mesh) = meshes.get_mut(&handle.0) {
            *mesh = relief_mesh(built);
        }
        return;
    }
    if built.positions.is_empty() {
        return;
    }
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let snow = palette.get("water_foam").unwrap_or(palette.ink);
    let material = ToonMaterial::new(Vec4::ONE, palette.ink, cool).with_snow(snow);
    commands.spawn((
        Dressing,
        Mesh3d(meshes.add(relief_mesh(built))),
        MeshMaterial3d(materials.add(material)),
        Transform::default(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{bounds, build, find};

    fn island() -> (Sim, Palette) {
        (Sim::new(42), Palette::load().unwrap())
    }

    fn count(pieces: &[Piece], model: &str) -> usize {
        pieces.iter().filter(|piece| piece.model == model).count()
    }

    #[test]
    fn a_yard_follows_the_season_and_a_home_keeps_its_lot() {
        let mut models = std::collections::BTreeSet::new();
        for spot in 0..400 {
            for season in [
                Season::Spring,
                Season::Summer,
                Season::Harvest,
                Season::Winter,
            ] {
                let yard = yard_of(spot, season);
                assert_eq!(yard, yard_of(spot, season));
                for (model, side, ahead) in &yard {
                    models.insert(*model);
                    assert!(find(model).is_some(), "{model} is not in the kit");
                    // In the yard: beside or in front of the house, never inside its walls.
                    assert!(
                        side.abs() >= 0.15 || *ahead >= 0.1,
                        "{model} at {side}, {ahead}"
                    );
                    assert!(side.abs() <= YARD + 1e-6 && *ahead <= 0.2);
                }
                let has = |model: &str| yard.iter().any(|(m, _, _)| *m == model);
                // Nobody hangs washing or lets the hens out in the snow.
                if season == Season::Winter {
                    assert!(!has("prop_laundry") && !has("animal_hen"));
                }
                // Flowers are for the warm months and firewood for the cold ones.
                if matches!(season, Season::Spring | Season::Summer) {
                    assert!(!has("prop_logpile"));
                } else {
                    assert!(!has("nature_flowers"));
                }
            }
            // The hens of a house in spring are still its hens in autumn.
            let hens = |season| {
                yard_of(spot, season)
                    .iter()
                    .filter(|(m, _, _)| *m == "animal_hen")
                    .count()
            };
            assert_eq!(hens(Season::Spring), hens(Season::Harvest));
        }
        for model in [
            "prop_laundry",
            "prop_logpile",
            "nature_flowers",
            "animal_hen",
            "prop_barrel",
            "animal_dog",
            "animal_cat",
        ] {
            assert!(models.contains(model), "no yard ever has {model}");
        }
    }

    #[test]
    fn the_young_are_born_in_spring_and_grow_and_pets_age() {
        // Born small in spring, bigger each season, grown by the next year.
        let sizes: Vec<f32> = [Season::Spring, Season::Summer, Season::Harvest]
            .into_iter()
            .filter_map(young)
            .collect();
        assert_eq!(sizes.len(), 3);
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(sizes.iter().all(|size| (0.4..1.0).contains(size)));
        assert_eq!(young(Season::Winter), None);
        // A pet is a pup, grows, is grown most of its life and goes grey at the end; then a
        // new pup takes its place.
        for spot in 0..40 {
            let life: Vec<(f32, Coat)> = (0..24).map(|year| pet(spot, year)).collect();
            assert!(life.iter().any(|(size, _)| *size < 0.6));
            assert!(life.iter().any(|(_, coat)| *coat == Coat::Grey));
            assert!(life
                .iter()
                .all(|(size, coat)| *coat != Coat::Grey || *size == 1.0));
            assert_eq!(life[..12], life[12..], "a pet's life is twelve years");
            assert!(life.iter().filter(|(size, _)| *size == 1.0).count() >= 20);
        }
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), Houses::of(world));
        let small = |pieces: &[Piece], model: &str| {
            pieces
                .iter()
                .filter(|piece| piece.model == model && piece.scale < 1.0)
                .count()
        };
        climate.season = Season::Spring;
        let spring = pieces(terrain, &climate, &houses);
        assert!(small(&spring, "animal_sheep") > 0, "no lambs in spring");
        assert!(small(&spring, "animal_hen") > 0, "no chicks in spring");
        assert!(spring
            .iter()
            .any(|piece| piece.coat == Coat::Chick && piece.scale < 0.5));
        climate.season = Season::Winter;
        let winter = pieces(terrain, &climate, &houses);
        assert_eq!(
            small(&winter, "animal_sheep") + small(&winter, "animal_hen"),
            0
        );
        // The young are drawn smaller and the chicks in their own color.
        let grown = Piece {
            model: "animal_hen",
            at: [0.0; 3],
            yaw: 0.0,
            beat: 0,
            scale: 1.0,
            coat: Coat::Grown,
        };
        let chick = Piece {
            scale: 0.45,
            coat: Coat::Chick,
            ..grown
        };
        let (big, little) = (
            mesh(&palette, &[grown], None),
            mesh(&palette, &[chick], None),
        );
        assert!((bounds(&little).1[1] / bounds(&big).1[1] - 0.45).abs() < 0.01);
        assert_ne!(big.colors, little.colors);
        // The years change the island's pets.
        climate.season = Season::Summer;
        let now = pieces(terrain, &climate, &houses);
        climate.year += 5;
        assert_ne!(now, pieces(terrain, &climate, &houses));
    }

    #[test]
    fn a_bigger_town_keeps_more_sheep_and_an_empty_one_none() {
        assert_eq!(flock(0), 0);
        assert_eq!(flock(1), MIN_FLOCK);
        assert_eq!(flock(200), MAX_FLOCK);
        let sizes: Vec<usize> = (1..60).map(flock).collect();
        assert!(sizes.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(flock(40) > flock(8));
    }

    #[test]
    fn the_plaza_has_its_furniture_outside_the_ring_people_stand_on() {
        const { assert!(PLAZA_EDGE > crate::people::PLAZA + 0.04 * 2.0) };
        const { assert!(PLAZA_EDGE < 0.5) };
        for season in [
            Season::Spring,
            Season::Summer,
            Season::Harvest,
            Season::Winter,
        ] {
            let things = plaza_of(season);
            assert_eq!(things.len(), 4);
            for (model, _) in &things {
                assert!(find(model).is_some(), "{model}");
            }
            // The brazier is lit for the winter and put away for the rest of the year.
            let brazier = things.iter().any(|(model, _)| *model == "prop_brazier");
            assert_eq!(brazier, season == Season::Winter);
        }
    }

    #[test]
    fn the_island_is_dressed_by_town_by_season_and_by_size() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), Houses::of(world));
        let settled = climate.settled.iter().filter(|&&on| on).count();
        assert!(settled > 0);
        climate.season = Season::Summer;
        let summer = pieces(terrain, &climate, &houses);
        assert_eq!(summer, pieces(terrain, &climate, &houses));
        assert_eq!(count(&summer, "prop_well"), settled);
        assert!(count(&summer, "animal_hen") > 0 && count(&summer, "prop_laundry") > 0);
        assert!(count(&summer, "animal_sheep") >= settled * MIN_FLOCK);
        assert_eq!(count(&summer, "prop_haystack"), 0);
        climate.season = Season::Harvest;
        let harvest = pieces(terrain, &climate, &houses);
        assert!(count(&harvest, "prop_haystack") > 0);
        assert_eq!(count(&harvest, "prop_scarecrow"), 0);
        climate.season = Season::Winter;
        let winter = pieces(terrain, &climate, &houses);
        assert_eq!(
            count(&winter, "prop_laundry") + count(&winter, "animal_hen"),
            0
        );
        assert_eq!(count(&winter, "prop_brazier"), settled);
        assert!(count(&winter, "prop_logpile") > 0);
        // Every piece is on the island's ground, near a town, and not at a home's own spot.
        for piece in summer.iter().chain(&harvest).chain(&winter) {
            assert!(piece.at.iter().all(|v| v.is_finite()) && piece.yaw.is_finite());
            assert!(piece.at[1] > 0.0, "{} is at sea level", piece.model);
        }
        // An island with nobody on it is bare.
        let mut empty = climate;
        empty.settled = [false; TOWN_COUNT];
        assert!(pieces(terrain, &empty, &Houses::default()).is_empty());
        // The mesh holds every piece, moves between drawings and closes its loop.
        let rest = mesh(&palette, &summer, None);
        let total: usize = summer
            .iter()
            .map(|piece| {
                build(find(piece.model).unwrap(), &palette)
                    .0
                    .positions
                    .len()
            })
            .sum();
        assert_eq!(rest.positions.len(), total);
        assert_ne!(
            mesh(&palette, &summer, Some(2)),
            mesh(&palette, &summer, Some(7))
        );
        assert_eq!(
            mesh(&palette, &summer, Some(0)),
            mesh(&palette, &summer, Some(motion::STEPS))
        );
        assert!(bounds(&rest).0[1] > 0.0);
    }

    #[test]
    fn yard_things_keep_clear_of_the_house_they_belong_to() {
        let palette = Palette::load().unwrap();
        // The widest home, centred as the towns set it down, at full size.
        let mut reach: f32 = 0.0;
        for id in ["building_hut", "building_house", "building_townhouse"] {
            let mut home = build(find(id).unwrap(), &palette).0;
            kit::centre(&mut home);
            let (low, high) = bounds(&home);
            reach = reach.max(low[0].abs().max(high[0]));
        }
        // Things to the side stand past the wall: the yard distance less half their own width.
        for (model, side) in [("prop_laundry", YARD), ("prop_logpile", YARD)] {
            let mut thing = build(find(model).unwrap(), &palette).0;
            kit::centre(&mut thing);
            let (low, high) = bounds(&thing);
            let half = low[2].abs().max(high[2]).min(low[0].abs().max(high[0]));
            assert!(
                side - half >= reach - 0.03,
                "{model}: {side} - {half} against a wall at {reach}"
            );
        }
        assert_eq!(beside([1.0, 0.5, 2.0], 0.0, 0.2, 0.1), [1.2, 0.5, 2.1]);
    }
}
