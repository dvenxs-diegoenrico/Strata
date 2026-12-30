//! Set dressing: the small things that make a town look lived in. Hens by the doors, washing on
//! the line, flowers or firewood by the wall, a well and a bench on the plaza, sheep at the edge
//! of town, scarecrows and haystacks in the fields. None of it is in the simulation (a decision
//! of 2026-12-25: dressing is allowed), but it is not noise either: what a home shows is fixed by
//! where it stands, it follows the season, and it grows and shrinks with the town.
use bevy::prelude::*;
use strata_sim::campaign::AnimalKind;
use strata_sim::demo_world::MAX_TOWNS;
use strata_sim::terrain::Terrain;

use crate::ground::Shape;
use crate::kit::forms::in_look;
use crate::kit::{self, motion};
use crate::palette::Palette;
use crate::relief::{self, scatter, ReliefMesh};
use crate::scenery::{self, Houses, Point, Stock, HOUSES_PER_TILE};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;

pub mod troupe;
use troupe::{matte, Form, Pose, Stage, Stand, Troupe};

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Coat {
    #[default]
    Grown,
    Chick,
    Grey,
    /// A thing people made, after this many steps of weather (`stages::wear_of` its years).
    Worn(u8),
}

/// The coat of something on a plaza or in a yard that has stood as long as the hall or the
/// house beside it. Only what is made ages this way: animals have their own ages, the dead
/// are not left out for years, and washing is taken in.
pub fn aged(model: &str, wear: u8) -> Coat {
    let made = model.starts_with("prop_") && !matches!(model, "prop_laundry" | "prop_sacks");
    if made && wear > 0 {
        Coat::Worn(wear.min(crate::kit::stages::WORN))
    } else {
        Coat::Grown
    }
}

impl Coat {
    fn key(self) -> &'static str {
        match self {
            Coat::Grown => "",
            Coat::Chick => "chick",
            Coat::Grey => "grey",
            Coat::Worn(_) => "",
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
            Coat::Worn(_) => &[],
        }
    }
}

/// How far to the side of a home its yard things stand: clear of its wall, short of the next
/// home.
pub const YARD: f32 = 0.185;
/// How far from the middle of the plaza its furniture stands: outside the ring people stand on.
pub const PLAZA_EDGE: f32 = 0.43;
/// The most grown sheep drawn in one town's pasture, however big its flock.
pub const MAX_FLOCK: usize = 16;
/// The most dead laid out on one plaza.
pub const MAX_BIERS: usize = 6;

/// Where the `n`th of a town's unburied dead lies: in a row along one side of the plaza.
pub fn bier(site: Point, n: usize) -> Point {
    let angle = 4.35 + n as f32 * 0.17;
    [
        site[0] + (PLAZA_EDGE - 0.05) * angle.cos(),
        site[1],
        site[2] + (PLAZA_EDGE - 0.05) * angle.sin(),
    ]
}

/// What the simulation's scene records say of each town today: its herd, and its dead of
/// disasters who are not yet buried.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scene {
    pub sheep: [u8; MAX_TOWNS],
    pub lambs: [u8; MAX_TOWNS],
    pub hens: [u8; MAX_TOWNS],
    pub chicks: [u8; MAX_TOWNS],
    pub unburied: [u8; MAX_TOWNS],
    /// What the town has learnt that shows in its streets, a bit each (`WEIGHTS`...).
    pub learnt: [u8; MAX_TOWNS],
}

/// The town checks its measures: a public scale on the plaza.
pub const WEIGHTS: u8 = 1;
/// The town writes: an inscribed stone on the plaza.
pub const WRITING: u8 = 2;
/// The town has the heavy plough: ploughs in its fields in spring.
pub const PLOUGH: u8 = 4;
/// The town has electricity: lamps along its streets.
pub const LIGHT: u8 = 8;

/// The technique behind each of those bits.
pub const LEARNT: [(&str, u8); 4] = [
    ("trade.weights", WEIGHTS),
    ("letters.writing", WRITING),
    ("agriculture.heavy_plough", PLOUGH),
    ("craft.electricity", LIGHT),
];

impl Scene {
    pub fn of(world: &strata_sim::demo_world::World) -> Self {
        let mut scene = Self::default();
        let Some(campaign) = world.campaign() else {
            return scene;
        };
        let day = campaign.day();
        let small = |count: usize| count.min(255) as u8;
        for town in 0..world.town_count() {
            let herd = campaign.herd(town);
            let of = |kind: AnimalKind, young: bool| {
                herd.iter()
                    .filter(|animal| animal.kind == kind && animal.young(day) == young)
                    .count()
            };
            scene.sheep[town] = small(of(AnimalKind::Sheep, false));
            scene.lambs[town] = small(of(AnimalKind::Sheep, true));
            scene.hens[town] = small(of(AnimalKind::Hen, false));
            scene.chicks[town] = small(of(AnimalKind::Hen, true));
            scene.unburied[town] = small(campaign.unburied(town).count());
            let held = campaign.techniques(town);
            scene.learnt[town] = LEARNT
                .iter()
                .filter(|(technique, _)| held.contains(technique))
                .fold(0, |bits, (_, bit)| bits | bit);
        }
        scene
    }

    /// Every town with a full yard and nobody to bury: for tests and previews.
    pub fn plenty() -> Self {
        Self {
            sheep: [6; MAX_TOWNS],
            lambs: [2; MAX_TOWNS],
            hens: [20; MAX_TOWNS],
            chicks: [9; MAX_TOWNS],
            unburied: [0; MAX_TOWNS],
            learnt: [0; MAX_TOWNS],
        }
    }
}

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

/// How big the young are by each season. The simulation's herds drop their young in spring:
/// they are under half grown then and nearly grown by winter. How many there are comes from
/// the herd; this is only how big they have got.
pub fn young(season: Season) -> f32 {
    match season {
        Season::Spring => 0.45,
        Season::Summer => 0.62,
        Season::Harvest => 0.8,
        Season::Winter => 0.9,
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

/// The furniture of a plaza this season: (model, angle round the hall).
pub fn plaza_of(season: Season, look: u8) -> Vec<(&'static str, f32)> {
    // Water, a seat, something to buy and a light. A fire to stand round in winter while there
    // are fires; after gas, the lamp stays lit all year. `kit::forms` has each era's own.
    let light = if season == Season::Winter {
        "prop_brazier"
    } else {
        "prop_lamp"
    };
    [
        ("prop_well", 0.6),
        ("prop_bench", 2.4),
        ("prop_stall", 3.9),
        (light, 5.2),
    ]
    .into_iter()
    .map(|(model, angle)| (in_look(model, look), angle))
    .collect()
}

/// Everything set down on the island.
pub fn pieces(terrain: &Terrain, climate: &Climate, houses: &Houses, scene: &Scene) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut done = 0;
    let season = climate.season;
    for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let standing = houses.standing[town];
        let site = scenery::tile_point(terrain, terrain.towns[town].tile);
        for (n, (model, angle)) in plaza_of(season, houses.halls[town].look)
            .into_iter()
            .enumerate()
        {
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
                // The plaza's furniture is as old as the hall.
                coat: aged(model, houses.hall_wear[town]),
            });
        }
        // What the town has learnt stands on its plaza: the scale by the stall, the written
        // stone, and electric lamps once it has the current.
        let learnt = scene.learnt[town];
        let mut furniture: Vec<(&'static str, f32)> = Vec::new();
        if learnt & WEIGHTS != 0 {
            furniture.push(("prop_public_scale", 3.45));
        }
        if learnt & WRITING != 0 {
            furniture.push(("prop_stele", 1.5));
        }
        if learnt & LIGHT != 0 {
            furniture.extend([("prop_streetlamp", 0.05), ("prop_streetlamp", 2.95)]);
        }
        for (n, (model, angle)) in furniture.into_iter().enumerate() {
            let at = [
                site[0] + PLAZA_EDGE * angle.cos(),
                site[1],
                site[2] + PLAZA_EDGE * angle.sin(),
            ];
            out.push(Piece {
                model,
                at,
                yaw: -(site[0] - at[0]).atan2(site[2] - at[2]),
                beat: n as u32 * 4,
                scale: 1.0,
                coat: aged(model, houses.hall_wear[town]),
            });
        }
        restyle(&mut out, &mut done, houses.halls[town].look);
        // The dead of a disaster lie on the plaza until their families bury them.
        for n in 0..usize::from(scene.unburied[town]).min(MAX_BIERS) {
            let at = bier(site, n);
            out.push(Piece {
                model: "disaster_shroud",
                at,
                yaw: -(site[0] - at[0]).atan2(site[2] - at[2]),
                beat: n as u32 * 5,
                scale: 1.0,
                coat: Coat::Grown,
            });
        }
        let tiles = scenery::building_tiles(terrain, climate, town);
        let spots = tiles
            .iter()
            .flat_map(|&index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)));
        // The town's hens and this year's chicks are shared out among the yards that keep them.
        let (mut hens_left, mut chicks_left) = (
            usize::from(scene.hens[town]),
            usize::from(scene.chicks[town]),
        );
        for (n, (index, slot)) in spots.take(standing).enumerate() {
            // Nobody keeps the yard of a house that is going up, fallen or empty.
            if !houses.kept(town, n) {
                continue;
            }
            let spot = index * HOUSES_PER_TILE + slot;
            let (at, yaw) = scenery::house_spot(terrain, index, slot);
            // With the current, every third house has a lamp at its corner.
            if learnt & LIGHT != 0 && n % 3 == 0 {
                out.push(Piece {
                    model: "prop_streetlamp",
                    at: beside(at, yaw, -YARD * 0.95, 0.14),
                    yaw,
                    beat: 0,
                    scale: 1.0,
                    coat: Coat::Grown,
                });
            }
            let mut yard = yard_of(spot, season);
            yard.retain(|(model, _, _)| {
                if *model != "animal_hen" {
                    return true;
                }
                let kept = hens_left > 0;
                hens_left = hens_left.saturating_sub(1);
                kept
            });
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
                    // A pet has its own age; what stands in the yard is as old as the house.
                    coat: if model == "animal_dog" {
                        coat
                    } else {
                        aged(model, houses.wear[town][n.min(scenery::MAX_HOUSES - 1)])
                    },
                });
            }
            restyle(&mut out, &mut done, houses.turn(town, n).look);
            // This year's chicks follow the hens, yellow until they feather.
            if hens {
                let size = young(season);
                let brood = chicks_left.min(3);
                chicks_left -= brood;
                for n in 0..brood {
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
        restyle(&mut out, &mut done, houses.land[town]);
        // The flock grazes on the last of the town's building land, past the houses and yards.
        if let Some(&pasture) = tiles.last() {
            let centre = scenery::tile_point(terrain, pasture);
            let grown = usize::from(scene.sheep[town]).min(MAX_FLOCK);
            let lambs = usize::from(scene.lambs[town]).min(grown);
            for n in 0..grown {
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
                // This year's lambs keep by the ewes, growing till they are counted grown.
                if n < lambs {
                    let size = young(season);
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
        // The town's hamlets: a well in the middle, firewood, and a yard for each home.
        for (aldea, turn) in houses.hamlets.iter().zip(&houses.hamlet_turns) {
            let Some(aldea) = aldea.filter(|a| a.town == town) else {
                continue;
            };
            if aldea.tile >= terrain.tiles.len() || !(0..aldea.shown).any(|n| aldea.lived_in(n)) {
                continue;
            }
            let centre = scenery::tile_point(terrain, aldea.tile);
            let lot = scatter(aldea.tile * 23 + 9);
            out.push(Piece {
                model: "prop_well",
                at: centre,
                yaw: (lot % 6) as f32,
                beat: lot % motion::STEPS,
                scale: 1.0,
                coat: Coat::Grown,
            });
            for slot in (0..aldea.shown).filter(|&slot| turn.stands() && aldea.lived_in(slot)) {
                let spot = aldea.tile * HOUSES_PER_TILE + slot;
                let (at, yaw) = scenery::house_spot(terrain, aldea.tile, slot);
                for (k, (model, side, ahead)) in yard_of(spot, season).into_iter().enumerate() {
                    // The hens are the town's, counted there: a hamlet's yards show the rest.
                    if model == "animal_hen" {
                        continue;
                    }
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
            }
            restyle(&mut out, &mut done, turn.look);
        }
        // The fields: a scarecrow while the crop grows, haystacks once it is in.
        for index in 0..terrain.tiles.len() {
            if relief::is_field(terrain, index, climate) != Some(town) {
                continue;
            }
            let lot = scatter(index * 19 + 5) as usize;
            let [x, y, z] = scenery::tile_point(terrain, index);
            // In spring the heavy plough is out in the fields of a town that has it.
            if season == Season::Spring && learnt & PLOUGH != 0 && lot % 4 == 1 {
                out.push(Piece {
                    model: "prop_plough",
                    at: [x - 0.1, y, z + 0.1],
                    yaw: (lot % 6) as f32,
                    beat: 0,
                    scale: 1.0,
                    coat: Coat::Grown,
                });
            }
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
        restyle(&mut out, &mut done, houses.land[town]);
    }
    out
}

/// Everything is set down under its agrarian name; what has been added since the last call takes
/// the form of the look its own corner of the town has got to.
fn restyle(out: &mut [Piece], done: &mut usize, look: u8) {
    for piece in &mut out[*done..] {
        piece.model = in_look(piece.model, look);
    }
    *done = out.len();
}

/// The pieces as one mesh at one drawing of their loops.
pub fn mesh(palette: &Palette, pieces: &[Piece], step: Option<u32>) -> ReliefMesh {
    mesh_at(palette, pieces, step, 0.0)
}

/// How far an animal strays from where it was set down, by its model: sheep drift as they
/// graze, hens work their way round the yard, a dog does its round before the door and a cat
/// changes the spot it watches from.
pub fn roam(model: &str) -> f32 {
    match model {
        "animal_sheep" => 0.06,
        "animal_hen" => 0.025,
        "animal_dog" => 0.045,
        "animal_cat" => 0.032,
        _ => 0.0,
    }
}

/// Where a wandering animal has got to at a moment and which way it is turned: a slow, closed
/// path of its own round its spot, so a flock is never caught in the same places twice.
pub fn strayed(piece: &Piece, seconds: f32) -> (Point, f32) {
    let reach = roam(piece.model) * piece.scale;
    if reach == 0.0 || seconds == 0.0 {
        return (piece.at, piece.yaw);
    }
    let own = piece.at[0] * 7.3 + piece.at[2] * 3.1 + piece.beat as f32;
    // It goes a stretch of its path and stops, goes and stops: `bout` is how far along its
    // stretches it has got, easing in and out of each.
    let (stretch, part) = bout(piece, seconds);
    let eased = part * part * (3.0 - 2.0 * part);
    let along = (stretch + eased) * BOUT * 0.11;
    let (a, b) = (along + own, along * 0.64 + own * 1.7);
    let at = [
        piece.at[0] + reach * a.sin(),
        piece.at[1],
        piece.at[2] + reach * b.cos(),
    ];
    // It faces the way it is going.
    let (dx, dz) = (0.11 * a.cos(), -0.07 * b.sin());
    (at, (-dx).atan2(dz))
}

/// How long an animal's round of walking and stopping lasts, in seconds, and how much of it
/// is spent on the move.
const BOUT: f32 = 14.0;
const ON_THE_MOVE: f32 = 0.45;

/// Which stretch of its wandering an animal is on, and how far through it (1 once it has
/// stopped to graze or peck).
fn bout(piece: &Piece, seconds: f32) -> (f32, f32) {
    let own = (piece.at[0] * 3.7 + piece.at[2] * 5.3 + piece.beat as f32 * 0.61).rem_euclid(1.0);
    let rounds = seconds / BOUT + own;
    (rounds.floor(), (rounds.fract() / ON_THE_MOVE).min(1.0))
}

/// Whether a wandering animal is walking at this moment, and not stopped where it got to.
pub fn walking(piece: &Piece, seconds: f32) -> bool {
    roam(piece.model) > 0.0 && seconds != 0.0 && bout(piece, seconds).1 < 1.0
}

/// The pieces moved from their flat tiles onto the land as it really lies.
pub fn settled(terrain: &Terrain, pieces: &[Piece]) -> Vec<Piece> {
    settled_on(terrain, &Shape::of(terrain), pieces)
}

fn settled_on(terrain: &Terrain, shape: &Shape, pieces: &[Piece]) -> Vec<Piece> {
    pieces
        .iter()
        .map(|piece| Piece {
            at: shape.settle(terrain, piece.at),
            ..*piece
        })
        .collect()
}

/// The pieces at one drawing of their loops, with the animals where they have wandered to.
pub fn mesh_at(palette: &Palette, pieces: &[Piece], step: Option<u32>, seconds: f32) -> ReliefMesh {
    mesh_on(palette, pieces, step, seconds, None)
}

/// Which drawing of its loop a piece shows at a moment, `step` being the island's.
fn drawing(piece: &Piece, step: u32, seconds: f32) -> u32 {
    // An animal on the move is drawn walking; stopped, at what it does standing.
    let gait = if walking(piece, seconds) {
        motion::WALKING
    } else {
        0
    };
    // Standing, each kind goes through its loop at its own pace (`animals::tempo`).
    let pace = kit::animals::tempo(piece.model);
    let step = if gait == 0 && seconds != 0.0 && pace != 1.0 {
        (seconds * motion::PER_SECOND * pace) as u32
    } else {
        step
    };
    ((step + piece.beat) % motion::STEPS) | gait
}

/// Where a piece is at a moment and how it is turned: an animal that has left its spot stands
/// on the land where it has got to.
fn whereabouts(piece: &Piece, seconds: f32, land: Option<(&Terrain, &Shape)>) -> (Point, f32) {
    let (mut at, yaw) = strayed(piece, seconds);
    if let Some((terrain, shape)) = land.filter(|_| at != piece.at) {
        at = shape.stand(terrain, at);
    }
    (at, yaw)
}

/// `mesh_at`, with the animals that wander walking on the land instead of keeping the height
/// they set out from.
pub fn mesh_on(
    palette: &Palette,
    pieces: &[Piece],
    step: Option<u32>,
    seconds: f32,
    land: Option<&Terrain>,
) -> ReliefMesh {
    let land = land.map(|terrain| (terrain, Shape::of(terrain)));
    let mut stock = Stock::new(palette);
    let mut out = ReliefMesh::default();
    for piece in pieces {
        let step = step.map(|step| drawing(piece, step, seconds));
        let life = match piece.coat {
            Coat::Worn(wear) => (kit::stages::PARTS, wear),
            _ => (kit::stages::PARTS, 0),
        };
        let (key, paints) = (piece.coat.key(), piece.coat.paints());
        let mesh = stock.get_life(piece.model, key, paints, step, life);
        let land = land.as_ref().map(|(terrain, shape)| (*terrain, shape));
        let (at, yaw) = whereabouts(piece, seconds, land);
        kit::place_scaled(&mut out, mesh, at, yaw, piece.scale);
    }
    out
}

/// The pieces of the island on show, each a copy of a shape of the library.
#[derive(Default)]
pub(crate) struct Company {
    troupe: Troupe,
    pieces: Vec<Piece>,
    land: Option<Shape>,
}

impl Company {
    /// Sets down these pieces, as `pieces` gives them, on the land as it really lies.
    pub(crate) fn set(
        &mut self,
        stage: &mut Stage,
        terrain: &Terrain,
        season: Season,
        pieces: &[Piece],
    ) {
        let land = Shape::of(terrain);
        self.pieces = settled_on(terrain, &land, pieces);
        self.land = Some(land);
        self.troupe.dye(stage, season, matte);
        let stand = |piece: &Piece| Stand {
            form: Form::new(piece.model, piece.coat, (kit::stages::PARTS, 0), true),
            at: piece.at,
            yaw: piece.yaw,
            scale: piece.scale,
            beat: piece.beat,
        };
        self.troupe
            .set(stage, self.pieces.iter().map(stand).collect());
    }

    /// Shows them at a moment, with the animals where they have wandered to.
    pub(crate) fn draw<K: Component + Clone>(
        &mut self,
        stage: &mut Stage,
        kind: &K,
        terrain: &Terrain,
        seconds: f32,
    ) {
        let step = motion::step_at(seconds);
        let land = self.land.as_ref().map(|shape| (terrain, shape));
        let pieces = &self.pieces;
        self.troupe.draw(stage, kind, |n, _| {
            let piece = &pieces[n];
            let (at, yaw) = whereabouts(piece, seconds, land);
            Pose {
                step: drawing(piece, step, seconds),
                at,
                yaw,
            }
        });
    }

    /// The work of every frame: `Troupe::work`.
    pub(crate) fn work(&mut self, stage: &mut Stage) {
        self.troupe.work(stage);
    }
}

/// When the view last looked at the island: which game, what day and at which drawing. Between
/// two drawings nothing it shows can change.
pub(crate) type Moment = (u32, u32, u32);

/// Marks each thing of the set dressing.
#[derive(Component, Clone)]
pub struct Dressing;

pub struct DressingPlugin;

impl Plugin for DressingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, dress);
    }
}

#[derive(Default)]
struct Kept {
    /// Where the stallholders have set up, so that no other market table stands there.
    plazas: Vec<Point>,
    moment: Option<Moment>,
    key: Option<(Houses, u32, Climate, Scene)>,
    company: Company,
}

/// Takes the market table of the plaza away where the town's own stallholders set theirs up.
fn without_tables(pieces: &mut Vec<Piece>, plazas: &[Point]) {
    pieces.retain(|piece| {
        let table = crate::kit::forms::FORMS
            .iter()
            .any(|(base, forms)| *base == "prop_stall" && forms.contains(&piece.model));
        let on_one = plazas
            .iter()
            .any(|hall| (piece.at[0] - hall[0]).hypot(piece.at[2] - hall[2]) < PLAZA_EDGE + 0.05);
        !(table && on_one)
    });
}

fn dress(
    mut stage: Stage,
    sim: Res<Sim>,
    folk: Option<Res<crate::people::Folk>>,
    mut kept: Local<Kept>,
) {
    let world = sim.world();
    let (Some(campaign), true) = (world.campaign(), stage.paints.is_some()) else {
        return;
    };
    let kept = &mut *kept;
    kept.company.work(&mut stage);
    let seconds = crate::people::stepped(stage.time.elapsed_secs());
    let moment = (sim.generation(), campaign.day(), motion::step_at(seconds));
    // The plazas where stallholders have their own stalls today (`market`).
    let plazas: Vec<Point> = folk.map_or_else(Vec::new, |folk| {
        folk.lived
            .values()
            .filter(|lived| !lived.spots.stalls.is_empty())
            .map(|lived| lived.spots.hall)
            .collect()
    });
    if kept.moment.replace(moment) == Some(moment) && kept.plazas == plazas {
        return;
    }
    let terrain = campaign.terrain();
    let (houses, climate, scene) = (Houses::of(world), Climate::of(world), Scene::of(world));
    let key = (houses, sim.generation(), climate, scene);
    if kept.key.as_ref() != Some(&key) || kept.plazas != plazas {
        let mut pieces = pieces(terrain, &climate, &houses, &scene);
        without_tables(&mut pieces, &plazas);
        kept.plazas = plazas;
        kept.company
            .set(&mut stage, terrain, climate.season, &pieces);
        kept.key = Some(key);
    }
    kept.company.draw(&mut stage, &Dressing, terrain, seconds);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::{AGRARIAN, LOOKS};
    use crate::kit::{bounds, build, find};
    use crate::scenery::Home;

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
        let sizes: Vec<f32> = [
            Season::Spring,
            Season::Summer,
            Season::Harvest,
            Season::Winter,
        ]
        .into_iter()
        .map(young)
        .collect();
        assert!(sizes.windows(2).all(|pair| pair[0] < pair[1]));
        assert!(sizes.iter().all(|size| (0.4..1.0).contains(size)));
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
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        let small = |pieces: &[Piece], model: &str| {
            pieces
                .iter()
                .filter(|piece| piece.model == model && piece.scale < 1.0)
                .count()
        };
        climate.season = Season::Spring;
        let spring = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert!(small(&spring, "animal_sheep") > 0, "no lambs in spring");
        assert!(small(&spring, "animal_hen") > 0, "no chicks in spring");
        assert!(spring
            .iter()
            .any(|piece| piece.coat == Coat::Chick && piece.scale < 0.5));
        // By winter the lambs are nearly grown and the hens are kept in.
        climate.season = Season::Winter;
        let winter = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert!(small(&winter, "animal_sheep") > 0);
        assert!(winter
            .iter()
            .filter(|piece| piece.model == "animal_sheep")
            .all(|piece| piece.scale >= 0.9));
        assert_eq!(small(&winter, "animal_hen"), 0);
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
        let now = pieces(terrain, &climate, &houses, &Scene::plenty());
        climate.year += 5;
        assert_ne!(now, pieces(terrain, &climate, &houses, &Scene::plenty()));
    }

    #[test]
    fn the_animals_and_the_dead_are_the_ones_the_simulation_records() {
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Summer;
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        let only = |scene: Scene| {
            let mut alone = climate;
            alone.settled = [false; MAX_TOWNS];
            alone.settled[town] = true;
            pieces(terrain, &alone, &houses, &scene)
        };
        let grown = |pieces: &[Piece], model: &str, grown: bool| {
            pieces
                .iter()
                .filter(|piece| piece.model == model && (piece.scale >= 1.0) == grown)
                .count()
        };
        // As many sheep and lambs as the herd has, up to what a pasture is drawn with.
        let mut scene = Scene::default();
        assert_eq!(
            count(&only(scene), "animal_sheep") + count(&only(scene), "animal_hen"),
            0
        );
        scene.sheep[town] = 5;
        scene.lambs[town] = 2;
        let flock = only(scene);
        assert_eq!(grown(&flock, "animal_sheep", true), 5);
        assert_eq!(grown(&flock, "animal_sheep", false), 2);
        scene.sheep[town] = 200;
        scene.lambs[town] = 200;
        let big = only(scene);
        assert_eq!(grown(&big, "animal_sheep", true), MAX_FLOCK);
        assert_eq!(grown(&big, "animal_sheep", false), MAX_FLOCK);
        // A famine that ate the flock leaves the pasture empty; lambs never stand alone.
        scene.sheep[town] = 0;
        assert_eq!(count(&only(scene), "animal_sheep"), 0);
        // No more hens or chicks than the town has, shared among its yards.
        scene.hens[town] = 3;
        scene.chicks[town] = 2;
        let yards = only(scene);
        assert_eq!(grown(&yards, "animal_hen", true), 3);
        assert_eq!(grown(&yards, "animal_hen", false), 2);
        scene.hens[town] = 250;
        scene.chicks[town] = 250;
        let full = only(scene);
        assert!(grown(&full, "animal_hen", true) > 3);
        assert!(grown(&full, "animal_hen", false) <= grown(&full, "animal_hen", true) * 2);
        // The dead of a disaster lie on the plaza until they are buried, a bier each.
        assert_eq!(count(&yards, "disaster_shroud"), 0);
        scene.unburied[town] = 3;
        let mourning = only(scene);
        assert_eq!(count(&mourning, "disaster_shroud"), 3);
        let site = scenery::tile_point(terrain, terrain.towns[town].tile);
        let biers: Vec<&Piece> = mourning
            .iter()
            .filter(|piece| piece.model == "disaster_shroud")
            .collect();
        for bier in &biers {
            let away = (bier.at[0] - site[0]).hypot(bier.at[2] - site[2]);
            assert!(
                away > crate::people::PLAZA && away < 0.5,
                "a bier {away} from the hall"
            );
        }
        assert_ne!(biers[0].at, biers[1].at);
        scene.unburied[town] = 200;
        assert_eq!(count(&only(scene), "disaster_shroud"), MAX_BIERS);
        assert!(crate::kit::find("disaster_shroud").is_some());
        // A new world: the founders' stock in every settled town, and nobody to bury.
        let read = Scene::of(world);
        for town in 0..MAX_TOWNS {
            assert_eq!(read.unburied[town], 0);
            if climate.settled[town] {
                assert!(
                    read.sheep[town] > 0 && read.hens[town] > 0,
                    "town {town} has no stock"
                );
            } else {
                assert_eq!(read.sheep[town] + read.hens[town], 0);
            }
        }
        // A house going up, fallen or empty keeps no yard.
        let all = pieces(terrain, &climate, &houses, &Scene::plenty());
        let mut gone = houses;
        for lot in gone.lots[town].iter_mut() {
            *lot = scenery::Lot::Ruin;
        }
        let fewer = only_with(terrain, &climate, &gone, town);
        assert_eq!(
            count(&fewer, "prop_laundry") + count(&fewer, "animal_hen"),
            0
        );
        assert!(count(&all, "prop_laundry") > 0);
    }

    #[test]
    fn a_hamlet_has_its_well_and_its_yards() {
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Summer;
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        let tile = (0..terrain.tiles.len())
            .find(|&index| {
                terrain.tiles[index].elevation > terrain.sea_level
                    && terrain.towns.iter().all(|site| {
                        strata_sim::terrain::hex_distance(index, site.tile, terrain.width) > 3
                    })
            })
            .unwrap();
        let before = pieces(terrain, &climate, &houses, &Scene::plenty());
        let mut founded = houses;
        let mut aldea = scenery::Aldea {
            town,
            tile,
            shown: 3,
            lots: [scenery::Lot::Standing; HOUSES_PER_TILE],
            left: [(0, 0); HOUSES_PER_TILE],
            blows: Default::default(),
        };
        founded.hamlets[0] = Some(aldea);
        let after = pieces(terrain, &climate, &founded, &Scene::plenty());
        assert_eq!(count(&after, "prop_well"), count(&before, "prop_well") + 1);
        assert_eq!(count(&after, "animal_hen"), count(&before, "animal_hen"));
        let centre = scenery::tile_point(terrain, tile);
        let added: Vec<&Piece> = after
            .iter()
            .filter(|piece| !before.contains(piece))
            .collect();
        assert!(!added.is_empty());
        for piece in added {
            assert!((piece.at[0] - centre[0]).hypot(piece.at[2] - centre[2]) < 0.8);
        }
        // A hamlet still going up, or fallen, has no well in use and no yards.
        aldea.lots = [
            scenery::Lot::Works(1),
            scenery::Lot::Ruin,
            scenery::Lot::Empty,
        ];
        founded.hamlets[0] = Some(aldea);
        assert_eq!(
            pieces(terrain, &climate, &founded, &Scene::plenty()),
            before
        );
    }

    #[test]
    fn sheep_and_hens_wander_round_their_spot_and_the_rest_stay_put() {
        let palette = Palette::load().unwrap();
        let animal = |model| Piece {
            model,
            at: [3.0, 0.5, 4.0],
            yaw: 0.3,
            beat: 2,
            scale: 1.0,
            coat: Coat::Grown,
        };
        for model in ["animal_sheep", "animal_hen", "animal_dog", "animal_cat"] {
            let piece = animal(model);
            assert_eq!(strayed(&piece, 0.0), (piece.at, piece.yaw));
            let mut places = Vec::new();
            for k in 1..200 {
                let (at, yaw) = strayed(&piece, k as f32 * 0.7);
                let away = (at[0] - piece.at[0]).hypot(at[2] - piece.at[2]);
                assert!(away <= roam(model) * 1.42 + 1e-5, "{model} strays {away}");
                assert_eq!(at[1], piece.at[1]);
                assert!(yaw.is_finite());
                places.push(at);
            }
            // It gets about: it is found in many places over the minutes, and it also stops
            // (it walks in bouts now, where it used to drift without ever standing).
            let mut distinct = places.clone();
            distinct.dedup();
            assert!(
                distinct.len() > 40,
                "{model} stands still: {}",
                distinct.len()
            );
            assert!(distinct.len() < places.len(), "{model} never stops");
            // Slowly: between two drawings it moves less than a tenth of its range.
            let (near, _) = strayed(&piece, 10.0);
            let (next, _) = strayed(&piece, 10.0 + 1.0 / 12.0);
            assert!((near[0] - next[0]).hypot(near[2] - next[2]) < roam(model) * 0.1);
        }
        assert!(roam("animal_sheep") > roam("animal_hen"));
        // A lamb keeps closer than a ewe; a well and a scarecrow do not move at all
        // (the dog used to stay at its door too: it has a walk of its own now).
        let lamb = Piece {
            scale: 0.5,
            ..animal("animal_sheep")
        };
        let (at, _) = strayed(&lamb, 33.0);
        assert!(
            (at[0] - lamb.at[0]).hypot(at[2] - lamb.at[2]) <= roam("animal_sheep") * 0.71 + 1e-5
        );
        for model in ["prop_well", "prop_scarecrow"] {
            let piece = animal(model);
            assert_eq!(strayed(&piece, 50.0), (piece.at, piece.yaw));
        }
        // The mesh moves with them.
        let flock = [animal("animal_sheep")];
        assert_eq!(
            mesh(&palette, &flock, Some(3)),
            mesh_at(&palette, &flock, Some(3), 0.0)
        );
        assert_ne!(
            mesh_at(&palette, &flock, Some(3), 5.0),
            mesh_at(&palette, &flock, Some(3), 9.0)
        );
    }

    #[test]
    fn what_a_town_has_learnt_shows_in_its_streets_and_fields() {
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Spring;
        // Each bit answers to a technique the simulation has, and a new island knows none
        // of the late ones.
        for (technique, _) in LEARNT {
            assert!(
                strata_sim::campaign::technique_ids().contains(&technique),
                "{technique}"
            );
        }
        assert!(Scene::of(world).learnt.iter().all(|bits| bits & LIGHT == 0));
        let with = |bits: u8| {
            let mut scene = Scene::plenty();
            scene.learnt = [bits; MAX_TOWNS];
            pieces(terrain, &climate, &houses, &scene)
        };
        let settled = climate.settled.iter().filter(|&&on| on).count();
        let plain = with(0);
        for model in [
            "prop_public_scale",
            "prop_stele",
            "prop_plough",
            "prop_streetlamp",
        ] {
            assert!(crate::kit::find(model).is_some(), "{model}");
            assert_eq!(count(&plain, model), 0, "{model} before it is learnt");
        }
        assert_eq!(count(&with(WEIGHTS), "prop_public_scale"), settled);
        assert_eq!(count(&with(WRITING), "prop_stele"), settled);
        assert_eq!(count(&with(WRITING), "prop_public_scale"), 0);
        // Lamps on the plaza and along the houses once there is current.
        let lit = with(LIGHT);
        assert!(count(&lit, "prop_streetlamp") > settled * 2);
        // The plough is out in spring and put away the rest of the year.
        assert!(count(&with(PLOUGH), "prop_plough") > 0);
        climate.season = Season::Summer;
        let mut scene = Scene::plenty();
        scene.learnt = [PLOUGH; MAX_TOWNS];
        assert_eq!(
            count(&pieces(terrain, &climate, &houses, &scene), "prop_plough"),
            0
        );
    }

    #[test]
    fn the_plaza_is_furnished_as_its_era_makes_things() {
        let palette = Palette::load().unwrap();
        let seasons = [
            Season::Spring,
            Season::Summer,
            Season::Harvest,
            Season::Winter,
        ];
        let mut seen = std::collections::BTreeSet::new();
        for look in 0..LOOKS {
            for season in seasons {
                let things = plaza_of(season, look);
                assert_eq!(things.len(), 4);
                // The same places on the plaza in every era: people still know where to go.
                let angles: Vec<f32> = things.iter().map(|(_, angle)| *angle).collect();
                assert_eq!(angles, [0.6, 2.4, 3.9, 5.2]);
                for (model, _) in &things {
                    assert!(crate::kit::find(model).is_some(), "{model}");
                    seen.insert(*model);
                }
            }
            // Water, a seat and something to buy change with every look.
            let summer = plaza_of(Season::Summer, look);
            if look > 0 {
                let before = plaza_of(Season::Summer, look - 1);
                for n in 0..3 {
                    assert_ne!(summer[n].0, before[n].0, "look {look}");
                }
            }
            // Whatever the bench is made of, its seat is where a figure sits on it.
            let bench = crate::kit::build(crate::kit::find(summer[1].0).unwrap(), &palette).0;
            // A slab's corners are all it has: the seat's top is where the figure sits.
            let seat = bench
                .positions
                .iter()
                .any(|p| (p[1] - 0.026).abs() < 0.002 && p[2].abs() < 0.013 && p[0].abs() < 0.05);
            assert!(seat, "{}: no seat at sitting height", summer[1].0);
            // A brazier is for winters with fires in them.
            let brazier = plaza_of(Season::Winter, look)[3].0 == "prop_brazier";
            assert_eq!(brazier, matches!(look, 1 | 2), "look {look}");
        }
        assert!(seen.len() >= 24, "{seen:?}");
        assert_eq!(
            plaza_of(Season::Summer, 9),
            plaza_of(Season::Summer, LOOKS - 1)
        );
        // The island draws the plaza of the look it is in.
        let (sim, _) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Summer;
        let settled = climate.settled.iter().filter(|&&on| on).count();
        let later = houses.in_look(3);
        let now = pieces(terrain, &climate, &later, &Scene::plenty());
        assert_eq!(count(&now, "prop_fountain"), settled);
        assert_eq!(count(&now, "prop_well"), 0);
    }

    /// The houses of an island drawn as the agrarian era has them, with the kit's own models.
    fn agrarian(world: &strata_sim::demo_world::World) -> Houses {
        Houses::of(world).in_look(AGRARIAN)
    }

    #[test]
    fn animals_that_wander_walk_on_the_land() {
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Summer;
        let all = settled(
            terrain,
            &pieces(terrain, &climate, &houses, &Scene::plenty()),
        );
        let mut walked = 0;
        for piece in all.iter().filter(|piece| roam(piece.model) > 0.0) {
            for seconds in [7.0, 31.0, 90.0] {
                let one = [*piece];
                let (at, _) = strayed(piece, seconds);
                let (low, _) = kit::bounds(&mesh_on(&palette, &one, None, seconds, Some(terrain)));
                let ground = crate::ground::level(terrain, at[0], at[2]);
                // Its feet are on the ground where it now is, not at the height it left from.
                assert!(
                    (low[1] - ground).abs() < 0.004,
                    "{}: {} vs {ground}",
                    piece.model,
                    low[1]
                );
                walked += 1;
            }
            // What stays put is not moved at all.
            let still = mesh_on(&palette, &[*piece], None, 0.0, Some(terrain));
            assert_eq!(still, mesh_at(&palette, &[*piece], None, 0.0));
        }
        assert!(walked > 0, "something wanders");
    }

    #[test]
    fn what_people_made_ages_with_the_house_or_the_hall_beside_it() {
        assert_eq!(aged("prop_well", 0), Coat::Grown);
        assert_eq!(aged("prop_well", 2), Coat::Worn(2));
        assert_eq!(aged("prop_bench", 9), Coat::Worn(3));
        for living in [
            "animal_hen",
            "animal_dog",
            "disaster_shroud",
            "prop_laundry",
        ] {
            assert_eq!(aged(living, 3), Coat::Grown, "{living}");
        }
        let (sim, palette) = island();
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let (mut climate, mut houses) = (Climate::of(world), agrarian(world));
        climate.season = Season::Summer;
        let new = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert!(
            new.iter().all(|piece| !matches!(piece.coat, Coat::Worn(_))),
            "a new island"
        );
        // Seventy years on, the plaza and the yards have weathered; the animals have not.
        houses.hall_wear = [3; MAX_TOWNS];
        houses.wear = [[2; scenery::MAX_HOUSES]; MAX_TOWNS];
        let old = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert_eq!(old.len(), new.len());
        let worn = |wear| {
            old.iter()
                .filter(|piece| piece.coat == Coat::Worn(wear))
                .count()
        };
        assert!(worn(3) > 0, "the plaza is as old as the hall");
        assert!(worn(2) > 0, "the yards are as old as their houses");
        for (was, is) in new.iter().zip(&old) {
            assert_eq!((was.model, was.at, was.yaw), (is.model, is.at, is.yaw));
            if was.model.starts_with("animal_") {
                assert_eq!(was.coat, is.coat);
            }
        }
        // And it shows: an old well is the same well, differently painted.
        let well = old.iter().find(|piece| piece.model == "prop_well").unwrap();
        let fresh = Piece {
            coat: Coat::Grown,
            ..*well
        };
        let (aged, young) = (
            mesh(&palette, &[*well], None),
            mesh(&palette, &[fresh], None),
        );
        assert_ne!(aged, young);
        assert_eq!(kit::bounds(&aged), kit::bounds(&young));
    }

    #[test]
    fn a_wandering_animal_walks_in_bouts_and_steps_while_it_walks() {
        let palette = Palette::load().unwrap();
        let sheep = Piece {
            model: "animal_sheep",
            at: [3.0, 0.2, -2.0],
            yaw: 0.4,
            beat: 5,
            scale: 1.0,
            coat: Coat::Grown,
        };
        // Over a few minutes it is sometimes walking and sometimes stopped, and it only
        // changes place while it walks.
        let (mut walked, mut stood) = (0, 0);
        for tick in 0..600 {
            let seconds = 1.0 + tick as f32 * 0.5;
            let (here, _) = strayed(&sheep, seconds);
            let (next, _) = strayed(&sheep, seconds + 0.25);
            let moved = (next[0] - here[0]).hypot(next[2] - here[2]);
            if walking(&sheep, seconds) && walking(&sheep, seconds + 0.25) {
                walked += 1;
            } else if !walking(&sheep, seconds) && !walking(&sheep, seconds + 0.25) {
                stood += 1;
                assert!(moved < 1e-6, "it slides {moved} while it grazes");
            }
            // Never a jump: the path eases into and out of each stretch.
            assert!(moved < 0.01, "it jumps {moved}");
            assert!(
                (here[0] - sheep.at[0]).hypot(here[2] - sheep.at[2]) <= roam(sheep.model) * 1.5
            );
        }
        assert!(
            walked > 100 && stood > 100,
            "{walked} walking, {stood} stopped"
        );
        // What stays put never walks.
        let well = Piece {
            model: "prop_well",
            ..sheep
        };
        assert!((0..50).all(|k| !walking(&well, k as f32)));
        // Walking is its own drawing: legs apart, head up, and it differs step to step.
        for id in ["animal_sheep", "animal_hen", "animal_dog", "animal_cat"] {
            let model = kit::find(id).unwrap();
            let standing = motion::build_at(model, &palette, 3);
            let stepping = motion::build_at(model, &palette, 3 + motion::WALKING);
            assert_ne!(standing, stepping, "{id} walks as it stands");
            assert_ne!(
                stepping,
                motion::build_at(model, &palette, 6 + motion::WALKING),
                "{id} walks without moving its legs"
            );
            // The walk closes its loop and never sinks a hoof in the ground.
            assert_eq!(
                motion::build_at(model, &palette, motion::WALKING),
                motion::build_at(model, &palette, motion::WALKING + motion::STEPS)
            );
            for step in 0..motion::STEPS {
                let low = kit::bounds(&motion::build_at(model, &palette, step + motion::WALKING)).0;
                assert!(low[1] > -1e-4, "{id} sinks at step {step}: {}", low[1]);
            }
        }
        // The flock's mesh uses it: the same sheep, walking and stopped, is drawn differently.
        let moving = (0..200)
            .map(|k| 1.0 + k as f32 * 0.5)
            .find(|&t| walking(&sheep, t))
            .unwrap();
        let still = (0..200)
            .map(|k| 1.0 + k as f32 * 0.5)
            .find(|&t| !walking(&sheep, t))
            .unwrap();
        let count = |seconds| mesh_at(&palette, &[sheep], Some(2), seconds);
        assert_ne!(
            kit::bounds(&count(moving)).1[1] - strayed(&sheep, moving).0[1],
            0.0
        );
        assert_ne!(count(moving).positions.len(), 0);
        assert_ne!(count(still), count(moving));
    }

    #[test]
    fn a_standing_animal_keeps_its_own_pace_and_a_ewe_lifts_her_head_smoothly() {
        let palette = Palette::load().unwrap();
        let sheep = Piece {
            model: "animal_sheep",
            at: [3.0, 0.2, -2.0],
            yaw: 0.4,
            beat: 0,
            scale: 1.0,
            coat: Coat::Grown,
        };
        // Two moments a second apart while she stands: a one-second loop would show the same
        // drawing twice, hers is somewhere else.
        let t = (0..400)
            .map(|k| 1.0 + k as f32 * 0.25)
            .find(|&t| (0..5).all(|k| !walking(&sheep, t + k as f32 * 0.25)))
            .unwrap();
        let at = |t: f32| mesh_at(&palette, &[sheep], Some(motion::step_at(t)), t);
        assert_ne!(at(t), at(t + 1.0));
        // Her head never goes from the grass to the top in one drawing.
        let model = kit::find("animal_sheep").unwrap();
        let nose = |step| kit::bounds(&motion::build_at(model, &palette, step)).0[1];
        assert!((0..motion::STEPS).all(|step| nose(step) > -1e-4));
        let reach = |step| {
            let mesh = motion::build_at(model, &palette, step);
            let front = mesh.positions.iter().filter(|p| p[2] > 0.024);
            front.map(|p| p[1]).fold(0.0_f32, f32::max)
        };
        let heights: Vec<f32> = (0..motion::STEPS).map(reach).collect();
        let (low, high) = heights
            .iter()
            .fold((1.0_f32, 0.0_f32), |(l, h), &y| (l.min(y), h.max(y)));
        assert!(high - low > 0.012, "she looks up: {heights:?}");
        for step in 0..heights.len() {
            let next = heights[(step + 1) % heights.len()];
            assert!(
                (next - heights[step]).abs() < (high - low) * 0.8,
                "{heights:?}"
            );
        }
    }

    fn only_with(terrain: &Terrain, climate: &Climate, houses: &Houses, town: usize) -> Vec<Piece> {
        let mut alone = *climate;
        alone.settled = [false; MAX_TOWNS];
        alone.settled[town] = true;
        pieces(terrain, &alone, houses, &Scene::plenty())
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
            let things = plaza_of(season, AGRARIAN);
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
        let (mut climate, houses) = (Climate::of(world), agrarian(world));
        let settled = climate.settled.iter().filter(|&&on| on).count();
        assert!(settled > 0);
        climate.season = Season::Summer;
        let summer = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert_eq!(summer, pieces(terrain, &climate, &houses, &Scene::plenty()));
        assert_eq!(count(&summer, "prop_well"), settled);
        assert!(count(&summer, "animal_hen") > 0 && count(&summer, "prop_laundry") > 0);
        assert!(count(&summer, "animal_sheep") >= settled * 6);
        assert_eq!(count(&summer, "prop_haystack"), 0);
        climate.season = Season::Harvest;
        let harvest = pieces(terrain, &climate, &houses, &Scene::plenty());
        assert!(count(&harvest, "prop_haystack") > 0);
        assert_eq!(count(&harvest, "prop_scarecrow"), 0);
        climate.season = Season::Winter;
        let winter = pieces(terrain, &climate, &houses, &Scene::plenty());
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
        empty.settled = [false; MAX_TOWNS];
        assert!(pieces(terrain, &empty, &Houses::default(), &Scene::plenty()).is_empty());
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
        for look in 0..LOOKS {
            // The widest home, centred as the towns set it down, at full size.
            let mut reach: f32 = 0.0;
            for home in [Home::Hut, Home::House, Home::Townhouse] {
                let mut home = build(find(home.in_look(look).model()).unwrap(), &palette).0;
                kit::centre(&mut home);
                let (low, high) = bounds(&home);
                reach = reach.max(low[0].abs().max(high[0]));
            }
            // Things to the side stand past the wall: the yard distance less half their width.
            for (base, side) in [("prop_laundry", YARD), ("prop_logpile", YARD)] {
                let model = in_look(base, look);
                let mut thing = build(find(model).unwrap(), &palette).0;
                kit::centre(&mut thing);
                let (low, high) = bounds(&thing);
                let half = low[2].abs().max(high[2]).min(low[0].abs().max(high[0]));
                assert!(
                    side - half >= reach - 0.03,
                    "look {look}, {model}: {side} - {half} against a wall at {reach}"
                );
            }
        }
        assert_eq!(beside([1.0, 0.5, 2.0], 0.0, 0.2, 0.1), [1.2, 0.5, 2.1]);
    }
}
