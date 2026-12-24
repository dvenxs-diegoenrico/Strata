//! The people of the island, in three forms by distance (Biblia de arte v2, §4 and part 4 of
//! docs/BEVY_PORT.md): far away a pixel-art sprite from the atlas standing upright in the 3D,
//! closer a simple block figure with ink, and closest the same figure with more layers (shoes,
//! belt, eyes, long hair). All three share one kit of layers per person (skin, hair, clothes),
//! so a villager keeps their colors from the Pueblo scale down to Persona.
//!
//! What each person does comes from the simulation: their activity of the day, whether they are
//! sick, hungry or just got grain from the ration. The view never writes to the world. Movement
//! and drawings advance in steps of 1/12 s ("animación en dos"), so the motion has the held,
//! drawn feel of the comic layer.
use std::collections::BTreeMap;

use strata_sim::campaign::Activity;
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::terrain::Terrain;

use crate::atlas::Atlas;
use crate::kit;
use crate::kit::figures::{self as cast, Trade, Villager};
use crate::palette::{Palette, Swatch};
use crate::relief::{self, scatter, ReliefMesh};
use crate::scenery::{self, Builder, Houses, Point, HOUSES_PER_TILE};
use crate::seasons::Climate;

/// Height of a grown person, in world units (a house wall is 0.13).
pub const HEIGHT: f32 = 0.075;
/// Children are drawn this much smaller.
pub const CHILD: f32 = 0.7;
/// Steps of the motion per second: everything people do is held for two frames at 24 fps.
pub const STEPS: f32 = 12.0;
/// Drawings of the walk cycle per second.
pub const WALK_DRAWINGS: f32 = 6.0;
/// Walking speed, world units per second.
pub const PACE: f32 = 0.09;
/// Below this many art pixels tall a person is not drawn at all.
pub const MIN_PIXELS: f32 = 1.2;
/// From this many art pixels tall a person is a 3D figure instead of a sprite.
pub const FIGURE_PIXELS: f32 = 14.0;
/// From this many art pixels tall the figure gets its finer layers.
pub const DETAIL_PIXELS: f32 = 24.0;

const WOMEN: [&str; 6] = ["mara", "sela", "nia", "lumi", "yara", "zuri"];
const MEN: [&str; 6] = ["tomas", "iven", "odo", "kerr", "brann", "hale"];
const SKINS: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
/// Hair from dark to light; the last two are for old age.
const HAIRS: [&str; 6] = [
    "hair_black",
    "hair_brown",
    "hair_auburn",
    "hair_blond",
    "hair_gray",
    "hair_white",
];
/// Dyes a household can wear. Families share them, so a house reads as one family.
const CLOTHS: [&str; 8] = [
    "indigo", "madder", "ochre", "moss", "undyed", "berry", "slate", "charcoal",
];

/// What a person is doing, as a drawing. Each has a sprite in the atlas and a figure pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Pose {
    Idle,
    Walk,
    Carry,
    Sleep,
    Ill,
    Social,
    Argue,
    Celebrate,
    Eat,
    Grieve,
}

impl Pose {
    pub const ALL: [Self; 10] = [
        Self::Idle,
        Self::Walk,
        Self::Carry,
        Self::Sleep,
        Self::Ill,
        Self::Social,
        Self::Argue,
        Self::Celebrate,
        Self::Eat,
        Self::Grieve,
    ];

    /// The atlas drawings of this pose, in order (the walk has four).
    fn sprites(self) -> &'static [&'static str] {
        match self {
            Self::Idle => &["idle"],
            Self::Walk => &["walking-a", "walking-b", "walking-c", "walking-d"],
            Self::Carry => &["carrying"],
            Self::Sleep => &["sleeping"],
            Self::Ill => &["illness"],
            Self::Social => &["socializing"],
            Self::Argue => &["arguing"],
            Self::Celebrate => &["celebrating"],
            Self::Eat => &["eating"],
            Self::Grieve => &["grieving"],
        }
    }

    pub fn moving(self) -> bool {
        matches!(self, Self::Walk | Self::Carry)
    }
}

/// One person's layers: the same in every form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kit {
    /// `skin_a` to `skin_f`.
    pub skin: usize,
    /// Index into the hair colors, dark to light, gray and white for the old.
    pub hair: usize,
    /// The household's dye.
    pub cloth: usize,
    pub female: bool,
    pub child: bool,
    /// Which of the six drawn characters of their sex lends the sprite.
    pub character: usize,
    /// The career ladder they are on, if any: it dresses the figure seen up close.
    pub trade: Trade,
}

impl Kit {
    pub fn of(world: &World, id: usize) -> Self {
        let person = world.person(id);
        let age = person.age(world.month());
        let life = world.campaign().and_then(|campaign| campaign.life(id));
        let household = life.map_or(id, |life| life.household);
        // The simulation's genes are abilities, not looks: skin runs in the family (one shade
        // lighter or darker within it) and hair is each person's own.
        let family = scatter(household * 17 + 3) as usize % SKINS.len();
        let skin = (family + scatter(id * 3 + 1) as usize % 3).saturating_sub(1);
        let hair = match age {
            72.. => 5,
            58.. => 4,
            _ => scatter(id * 5 + 1) as usize % 4,
        };
        Self {
            skin: skin.min(SKINS.len() - 1),
            hair,
            cloth: scatter(household * 31 + 7) as usize % CLOTHS.len(),
            female: person.female,
            child: age < 13,
            character: scatter(id) as usize % WOMEN.len(),
            trade: world
                .campaign()
                .and_then(|campaign| campaign.job(id))
                .filter(|_| age >= 13)
                .map_or(Trade::None, |job| {
                    Trade::of_track(strata_sim::campaign::track_name(usize::from(job.track)))
                }),
        }
    }

    fn name(&self) -> &'static str {
        if self.female {
            WOMEN[self.character]
        } else {
            MEN[self.character]
        }
    }

    /// This person as the kit draws them up close. `field` is whether they are at work in one.
    pub fn villager(&self, field: bool) -> Villager {
        Villager {
            skin: SKINS[self.skin.min(SKINS.len() - 1)],
            hair: HAIRS[self.hair.min(HAIRS.len() - 1)],
            cloth: CLOTHS[self.cloth.min(CLOTHS.len() - 1)],
            female: self.female,
            size: if self.child { CHILD } else { 1.0 },
            trade: self.trade,
            field: field && !self.child,
        }
    }

    pub fn height(&self) -> f32 {
        if self.child {
            HEIGHT * CHILD
        } else {
            HEIGHT
        }
    }
}

/// One texel layer of a character drawing: what the person's kit decides, or a fixed color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    /// Light, base or shade of the skin.
    Skin(u8),
    /// Base or shade of the hair.
    Hair(u8),
    /// Light, base or dark of the main garment.
    Cloth(u8),
    Fixed([u8; 3]),
}

/// A row of equal texels in a drawing, at one of the three sizes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub row: u8,
    pub from: u8,
    pub to: u8,
    pub layer: Layer,
}

/// A drawing at full size (24 texels) and at half and quarter, for people far away: the same
/// drawing with each block of texels painted by its most common layer.
#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    /// Texels per side at each size.
    pub sizes: [u8; 3],
    pub runs: [Vec<Run>; 3],
}

/// Every character drawing, by character name and pose.
pub struct Drawings {
    by: BTreeMap<(&'static str, Pose), Vec<Drawing>>,
}

fn swatch_rgb(palette: &Palette, name: &str) -> Option<[u8; 3]> {
    palette.get(name).map(|swatch| swatch.0)
}

fn classify(palette: &Palette, texels: &[[u8; 4]]) -> Vec<Option<Layer>> {
    let mut known: BTreeMap<[u8; 3], Layer> = BTreeMap::new();
    for skin in SKINS {
        for (tone, suffix) in ["_light", "", "_shade"].iter().enumerate() {
            if let Some(rgb) = swatch_rgb(palette, &format!("skin_{skin}{suffix}")) {
                known.insert(rgb, Layer::Skin(tone as u8));
            }
        }
    }
    // The garment is the dyed cloth with the most texels; other cloth (a belt) stays as drawn.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    let mut dye_of: BTreeMap<[u8; 3], (&str, u8)> = BTreeMap::new();
    for cloth in CLOTHS {
        for (tone, suffix) in ["_light", "", "_dark"].iter().enumerate() {
            if let Some(rgb) = swatch_rgb(palette, &format!("cloth_{cloth}{suffix}")) {
                dye_of.entry(rgb).or_insert((cloth, tone as u8));
            }
        }
    }
    for texel in texels.iter().filter(|t| t[3] > 0) {
        if let Some((cloth, _)) = dye_of.get(&[texel[0], texel[1], texel[2]]) {
            *counts.entry(cloth).or_default() += 1;
        }
    }
    let garment = counts
        .iter()
        .max_by_key(|(name, count)| (**count, std::cmp::Reverse(**name)))
        .map(|(name, _)| *name);
    for (rgb, (cloth, tone)) in &dye_of {
        if Some(*cloth) == garment {
            known.entry(*rgb).or_insert(Layer::Cloth(*tone));
        }
    }
    // Hair: the drawn hair colors (gray and white are also paper and dust, so only the dark four),
    // the darkest of them as the shade.
    let mut hair: Vec<[u8; 3]> = HAIRS[..4]
        .iter()
        .filter_map(|name| swatch_rgb(palette, name))
        .filter(|rgb| {
            texels
                .iter()
                .any(|t| t[3] > 0 && [t[0], t[1], t[2]] == *rgb)
        })
        .collect();
    hair.sort_by_key(|rgb| rgb.iter().map(|&c| u32::from(c)).sum::<u32>());
    for (k, rgb) in hair.iter().enumerate() {
        let tone = u8::from(k == 0 && hair.len() > 1);
        known.entry(*rgb).or_insert(Layer::Hair(tone));
    }
    texels
        .iter()
        .map(|t| {
            (t[3] > 0).then(|| {
                let rgb = [t[0], t[1], t[2]];
                known.get(&rgb).copied().unwrap_or(Layer::Fixed(rgb))
            })
        })
        .collect()
}

fn runs(layers: &[Option<Layer>], side: usize) -> Vec<Run> {
    let mut out = Vec::new();
    for row in 0..side {
        let mut x = 0;
        while x < side {
            let Some(layer) = layers[row * side + x] else {
                x += 1;
                continue;
            };
            let start = x;
            while x < side && layers[row * side + x] == Some(layer) {
                x += 1;
            }
            out.push(Run {
                row: row as u8,
                from: start as u8,
                to: x as u8,
                layer,
            });
        }
    }
    out
}

/// The drawing at a coarser size: each `factor`×`factor` block takes its most common layer, if
/// at least a quarter of it is painted (thin limbs survive, stray texels do not).
fn shrink(layers: &[Option<Layer>], side: usize, factor: usize) -> Vec<Option<Layer>> {
    let small = side / factor;
    let mut out = vec![None; small * small];
    for by in 0..small {
        for bx in 0..small {
            let mut tally: Vec<(Layer, usize)> = Vec::new();
            let mut painted = 0;
            for y in by * factor..(by + 1) * factor {
                for x in bx * factor..(bx + 1) * factor {
                    if let Some(layer) = layers[y * side + x] {
                        painted += 1;
                        match tally.iter_mut().find(|(l, _)| *l == layer) {
                            Some((_, n)) => *n += 1,
                            None => tally.push((layer, 1)),
                        }
                    }
                }
            }
            if painted * 4 >= factor * factor {
                out[by * small + bx] = tally.iter().max_by_key(|(_, n)| *n).map(|(l, _)| *l);
            }
        }
    }
    out
}

impl Drawings {
    pub fn load(atlas: &Atlas, palette: &Palette) -> Self {
        let ids: Vec<&str> = atlas.ids().collect();
        let mut by = BTreeMap::new();
        for name in WOMEN.iter().chain(MEN.iter()) {
            for pose in Pose::ALL {
                let mut drawings = Vec::new();
                for drawing in pose.sprites() {
                    let suffix = format!("_{name}-adult_{drawing}");
                    let Some(id) = ids.iter().find(|id| id.ends_with(&suffix)) else {
                        continue;
                    };
                    let Some((w, h, texels)) = atlas.texels(id) else {
                        continue;
                    };
                    if w != h || w % 4 != 0 {
                        continue;
                    }
                    let side = w as usize;
                    let full = classify(palette, &texels);
                    let half = shrink(&full, side, 2);
                    let quarter = shrink(&full, side, 4);
                    drawings.push(Drawing {
                        sizes: [side as u8, (side / 2) as u8, (side / 4) as u8],
                        runs: [
                            runs(&full, side),
                            runs(&half, side / 2),
                            runs(&quarter, side / 4),
                        ],
                    });
                }
                if !drawings.is_empty() {
                    by.insert((*name, pose), drawings);
                }
            }
        }
        Self { by }
    }

    /// The drawing of a pose for a kit, falling back to standing still when the character has no
    /// drawing for it.
    pub fn get(&self, kit: &Kit, pose: Pose, frame: usize) -> Option<&Drawing> {
        let drawings = self
            .by
            .get(&(kit.name(), pose))
            .or_else(|| self.by.get(&(kit.name(), Pose::Idle)))?;
        Some(&drawings[frame % drawings.len()])
    }

    pub fn empty() -> Self {
        Self {
            by: BTreeMap::new(),
        }
    }

    pub fn len(&self) -> usize {
        self.by.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by.is_empty()
    }
}

/// The colors of one kit, resolved from the palette (linear, for vertex colors).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colors {
    pub skin: [[f32; 4]; 3],
    pub hair: [[f32; 4]; 2],
    pub cloth: [[f32; 4]; 3],
    pub shoes: [f32; 4],
    pub ink: [f32; 4],
    pub load: [f32; 4],
}

impl Colors {
    pub fn of(kit: &Kit, palette: &Palette) -> Self {
        let get = |name: &str| palette.get(name).unwrap_or(palette.ink).linear();
        let skin = SKINS[kit.skin];
        let cloth = CLOTHS[kit.cloth];
        let hair_shade = match kit.hair {
            0 => "soft_black",
            k => HAIRS[k - 1],
        };
        Self {
            skin: [
                get(&format!("skin_{skin}_light")),
                get(&format!("skin_{skin}")),
                get(&format!("skin_{skin}_shade")),
            ],
            hair: [get(HAIRS[kit.hair]), get(hair_shade)],
            cloth: [
                get(&format!("cloth_{cloth}_light")),
                get(&format!("cloth_{cloth}")),
                get(&format!("cloth_{cloth}_dark")),
            ],
            shoes: get("wood_dark"),
            ink: get("ink"),
            load: get("thatch_mid"),
        }
    }

    pub fn layer(&self, layer: Layer) -> [f32; 4] {
        match layer {
            Layer::Skin(t) => self.skin[usize::from(t).min(2)],
            Layer::Hair(t) => self.hair[usize::from(t).min(1)],
            Layer::Cloth(t) => self.cloth[usize::from(t).min(2)],
            Layer::Fixed(rgb) => Swatch(rgb).linear(),
        }
    }
}

/// What someone does all day, and where: standing somewhere, walking between two places, or
/// working a field back and forth.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Errand {
    Stay {
        at: Point,
        pose: Pose,
        facing: Point,
    },
    Shuttle {
        from: Point,
        to: Point,
        pose: Pose,
    },
    Rows {
        centre: Point,
        along: Point,
    },
}

/// One visible person and their day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub id: usize,
    pub town: usize,
    pub kit: Kit,
    pub errand: Errand,
}

/// Where a town's people go: their doors, the hall's plaza and the fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    pub hall: [Option<Point>; TOWN_COUNT],
    pub doors: [Vec<Point>; TOWN_COUNT],
    pub fields: [Vec<Point>; TOWN_COUNT],
}

impl Places {
    pub fn of(terrain: &Terrain, climate: &Climate, houses: &Houses) -> Self {
        let mut places = Self::default();
        for town in 0..TOWN_COUNT.min(terrain.towns.len()) {
            if !climate.settled[town] {
                continue;
            }
            places.hall[town] = Some(scenery::tile_point(terrain, terrain.towns[town].tile));
            let tiles = scenery::building_tiles(terrain, climate, town);
            places.doors[town] = tiles
                .iter()
                .flat_map(|&index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)))
                .take(houses.standing[town])
                .map(|(index, slot)| {
                    let (at, yaw) = scenery::house_spot(terrain, index, slot);
                    // A step in front of the door (houses face +z in their own frame).
                    let (s, c) = yaw.sin_cos();
                    let out = 0.09 + 0.03;
                    [at[0] - out * s, at[1], at[2] + out * c]
                })
                .collect();
            places.fields[town] = (0..terrain.tiles.len())
                .filter(|&index| relief::is_field(terrain, index, climate) == Some(town))
                .map(|index| scenery::tile_point(terrain, index))
                .collect();
        }
        places
    }
}

/// The nearest anyone stands to the middle of the plaza: just clear of the hall's corners,
/// so nobody stands inside its walls.
pub const PLAZA: f32 = 0.3;

fn around(centre: Point, radius: f32, angle: f32) -> Point {
    [
        centre[0] + radius * angle.cos(),
        centre[1],
        centre[2] + radius * angle.sin(),
    ]
}

fn angle_of(id: usize) -> f32 {
    (scatter(id * 13 + 5) % 360) as f32 * std::f32::consts::PI / 180.0
}

/// How many people of a town to show at most, by how big one looks on screen (art pixels). A
/// town shows at most one in eight of its people, and at least two.
pub fn allowance(pixels: f32) -> usize {
    if pixels < 3.0 {
        8
    } else if pixels < 8.0 {
        18
    } else {
        32
    }
}

/// The day of everyone shown: who, with which kit, doing what and where. Read from the
/// simulation once a day (or when the shown count changes), never written back.
pub fn plans(world: &World, places: &Places, per_town: usize) -> Vec<Plan> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let mut plans = Vec::new();
    for town in 0..TOWN_COUNT {
        let Some(hall) = places.hall[town] else {
            continue;
        };
        let residents: Vec<usize> = world.residents(town).collect();
        if residents.is_empty() {
            continue;
        }
        let shown = per_town
            .min((residents.len() / 8).max(2))
            .min(residents.len());
        for k in 0..shown {
            // Spread over the whole town, not just its oldest families.
            let id = residents[k * residents.len() / shown];
            let kit = Kit::of(world, id);
            let Some(life) = campaign.life(id) else {
                continue;
            };
            let doors = &places.doors[town];
            let door = if doors.is_empty() {
                around(hall, 0.35, angle_of(id))
            } else {
                doors[life.household % doors.len()]
            };
            let plaza = around(hall, PLAZA + 0.04 * (k % 3) as f32, angle_of(id));
            let facing_hall = hall;
            let errand = if life.condition.is_some() {
                Errand::Stay {
                    at: door,
                    pose: Pose::Ill,
                    facing: hall,
                }
            } else if life.received_ration {
                Errand::Shuttle {
                    from: plaza,
                    to: door,
                    pose: Pose::Carry,
                }
            } else if life.hunger >= 40 {
                Errand::Stay {
                    at: door,
                    pose: Pose::Grieve,
                    facing: hall,
                }
            } else {
                match life.activity {
                    Activity::Work | Activity::Thrift => {
                        let fields = &places.fields[town];
                        if fields.is_empty() {
                            Errand::Shuttle {
                                from: door,
                                to: plaza,
                                pose: Pose::Carry,
                            }
                        } else {
                            let field = fields[id % fields.len()];
                            let a = angle_of(id);
                            let centre = around(field, 0.18, a);
                            Errand::Rows {
                                centre,
                                along: [a.sin() * 0.12, 0.0, -a.cos() * 0.12],
                            }
                        }
                    }
                    Activity::Socialize | Activity::Help => Errand::Stay {
                        at: plaza,
                        pose: if life.mood > 190 {
                            Pose::Celebrate
                        } else {
                            Pose::Social
                        },
                        facing: facing_hall,
                    },
                    Activity::Quarrel => Errand::Stay {
                        at: plaza,
                        pose: Pose::Argue,
                        facing: facing_hall,
                    },
                    Activity::Pray | Activity::Study | Activity::Learn => Errand::Stay {
                        at: around(hall, PLAZA, angle_of(id)),
                        pose: Pose::Idle,
                        facing: hall,
                    },
                    Activity::Rest => Errand::Stay {
                        at: door,
                        pose: Pose::Idle,
                        facing: hall,
                    },
                    Activity::Spend => Errand::Stay {
                        at: plaza,
                        pose: Pose::Eat,
                        facing: hall,
                    },
                    Activity::Play | Activity::Loaf | Activity::Chore => Errand::Shuttle {
                        from: door,
                        to: plaza,
                        pose: Pose::Walk,
                    },
                }
            };
            plans.push(Plan {
                id,
                town,
                kit,
                errand,
            });
        }
    }
    plans
}

/// Where a plan puts its person at a moment, what they are drawn doing and which way they head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub at: Point,
    pub pose: Pose,
    /// The walk drawing (0 to 3) or 0.
    pub frame: usize,
    /// Horizontal heading, not normalized.
    pub heading: Point,
}

/// Time held in steps of 1/`STEPS` s.
pub fn stepped(seconds: f32) -> f32 {
    (seconds * STEPS).floor() / STEPS
}

fn lerp(a: Point, b: Point, t: f32) -> Point {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

/// Back and forth over a segment of `length` at `PACE`, resting `pause` seconds at each end:
/// the fraction along it and whether it is going out.
fn ping_pong(seconds: f32, length: f32, pause: f32) -> (f32, bool, bool) {
    let walk = (length / PACE).max(0.1);
    let cycle = 2.0 * (walk + pause);
    let t = seconds.rem_euclid(cycle);
    if t < walk {
        (t / walk, true, true)
    } else if t < walk + pause {
        (1.0, true, false)
    } else if t < 2.0 * walk + pause {
        (1.0 - (t - walk - pause) / walk, false, true)
    } else {
        (0.0, false, false)
    }
}

impl Plan {
    pub fn at(&self, seconds: f32) -> Moment {
        let seconds = stepped(seconds) + (scatter(self.id) % 997) as f32 * 0.37;
        let walk = ((seconds * WALK_DRAWINGS).floor() as usize + self.id) % 4;
        match self.errand {
            Errand::Stay { at, pose, facing } => Moment {
                at,
                pose,
                frame: 0,
                heading: [facing[0] - at[0], 0.0, facing[2] - at[2]],
            },
            Errand::Shuttle { from, to, pose } => {
                let span = [to[0] - from[0], 0.0, to[2] - from[2]];
                let length = (span[0] * span[0] + span[2] * span[2]).sqrt();
                let (t, out, moving) = ping_pong(seconds, length, 2.5);
                let heading = if out { span } else { span.map(|v| -v) };
                Moment {
                    at: lerp(from, to, t),
                    pose: if moving { pose } else { Pose::Idle },
                    frame: if moving { walk } else { 0 },
                    heading,
                }
            }
            Errand::Rows { centre, along } => {
                let from = [centre[0] - along[0], centre[1], centre[2] - along[2]];
                let to = [centre[0] + along[0], centre[1], centre[2] + along[2]];
                let length = 2.0 * (along[0] * along[0] + along[2] * along[2]).sqrt();
                let (t, out, moving) = ping_pong(seconds * 0.5, length, 1.5);
                let heading = if out { along } else { along.map(|v| -v) };
                Moment {
                    at: lerp(from, to, t),
                    // Out with an empty basket, back carrying the harvest.
                    pose: match (moving, out) {
                        (false, _) => Pose::Idle,
                        (true, true) => Pose::Walk,
                        (true, false) => Pose::Carry,
                    },
                    frame: if moving { walk } else { 0 },
                    heading,
                }
            }
        }
    }
}

/// How the camera sees: for picking each person's form.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eye {
    pub position: Point,
    /// Camera right, flattened onto the ground and normalized.
    pub right: Point,
    /// Art pixels per world unit at one unit of distance.
    pub pixels_per_unit: f32,
}

impl Eye {
    pub fn pixels(&self, at: Point, height: f32) -> f32 {
        let d = scenery::sub(at, self.position);
        let distance = scenery::dot(d, d).sqrt().max(0.01);
        height * self.pixels_per_unit / distance
    }
}

/// Everyone shown, as one mesh: sprites far away, figures close.
pub fn crowd_mesh(
    plans: &[Plan],
    seconds: f32,
    eye: &Eye,
    drawings: &Drawings,
    palette: &Palette,
) -> ReliefMesh {
    let mut b = Builder::new(palette);
    for plan in plans {
        let moment = plan.at(seconds);
        let height = plan.kit.height();
        let pixels = eye.pixels(moment.at, height);
        if pixels < MIN_PIXELS {
            continue;
        }
        let colors = Colors::of(&plan.kit, palette);
        if pixels >= FIGURE_PIXELS {
            let field = matches!(plan.errand, Errand::Rows { .. });
            match villager_pose(&moment, field, seconds, plan.id) {
                // Standing, walking and talking: the kit's figure, dressed by trade and task.
                Some(pose) => {
                    let mut part = Builder::new(palette);
                    cast::villager(&mut part, &plan.kit.villager(field), pose);
                    kit::place(&mut b.mesh, &part.mesh, moment.at, yaw_of(moment.heading));
                }
                // Sleeping, sick, carrying, eating, grieving, arguing, celebrating: the poses
                // the simulation asks for keep their own figure.
                None => figure(
                    &mut b,
                    &colors,
                    &moment,
                    height / HEIGHT,
                    pixels >= DETAIL_PIXELS,
                    plan.kit.female,
                ),
            }
        } else if let Some(drawing) = drawings.get(&plan.kit, moment.pose, moment.frame) {
            // The coarsest size that still has about one texel per art pixel.
            let size = if pixels > 12.0 {
                0
            } else if pixels > 6.0 {
                1
            } else {
                2
            };
            sprite(&mut b.mesh, drawing, size, &colors, &moment, height, eye);
        }
    }
    if b.mesh.positions.is_empty() {
        // An empty mesh has no vertex buffer; keep one invisible point far under the sea.
        b.mesh.positions.extend([[0.0, -50.0, 0.0]; 3]);
        b.mesh.normals.extend([[0.0, 1.0, 0.0]; 3]);
        b.mesh.colors.extend([[0.0, 0.0, 0.0, 1.0]; 3]);
        b.mesh.indices.extend([0, 1, 2]);
    }
    b.mesh
}

/// Which way a figure turns to face along `heading`.
pub fn yaw_of(heading: Point) -> f32 {
    if heading[0].abs() + heading[2].abs() < 1e-6 {
        0.0
    } else {
        (-heading[0]).atan2(heading[2])
    }
}

/// The kit pose of a moment, or `None` when the moment has a pose only the old figure draws.
/// A walker strides on the walk's four drawings; someone standing in their field works their
/// hoe, in held drawings, each person out of step with the next.
pub fn villager_pose(moment: &Moment, field: bool, seconds: f32, id: usize) -> Option<cast::Pose> {
    match moment.pose {
        Pose::Walk => {
            let stride = [1.0, 0.0, -1.0, 0.0][moment.frame % 4];
            Some(cast::Pose {
                stride,
                bob: if stride == 0.0 { 0.35 } else { 0.0 },
                swing: 0.0,
            })
        }
        Pose::Idle if field => {
            let step = (stepped(seconds) * STEPS) as usize + id * 5;
            Some(cast::Pose::at(6 + (step % 6) as u32, true))
        }
        Pose::Idle | Pose::Social => Some(cast::Pose::REST),
        _ => None,
    }
}

/// A drawing standing upright on the ground, facing the camera (turned only around the vertical,
/// so pixel columns stay columns), mirrored when the person heads left on screen.
fn sprite(
    mesh: &mut ReliefMesh,
    drawing: &Drawing,
    size: usize,
    colors: &Colors,
    moment: &Moment,
    height: f32,
    eye: &Eye,
) {
    let side = f32::from(drawing.sizes[size]);
    // The drawings are 24 texels with the feet on the last row and about 20 rows of body.
    let texel = height * 24.0 / 20.0 / side;
    let right = eye.right;
    let flip = scenery::dot(moment.heading, right) < -1e-4 && moment.pose.moving();
    let normal = [-right[2], 0.0, right[0]];
    // Face the camera: the normal points from the person toward the eye.
    let toward = scenery::sub(eye.position, moment.at);
    let normal = if scenery::dot(normal, toward) < 0.0 {
        normal.map(|v| -v)
    } else {
        normal
    };
    let at = moment.at;
    let base = [at[0], at[1] + 0.002, at[2]];
    for run in &drawing.runs[size] {
        let color = colors.layer(run.layer);
        let mut x0 = (f32::from(run.from) - side / 2.0) * texel;
        let mut x1 = (f32::from(run.to) - side / 2.0) * texel;
        if flip {
            (x0, x1) = (-x1, -x0);
        }
        let y0 = (side - f32::from(run.row) - 1.0) * texel;
        let y1 = y0 + texel;
        let corner = |x: f32, y: f32| -> Point {
            [base[0] + right[0] * x, base[1] + y, base[2] + right[2] * x]
        };
        let quad = [
            corner(x0, y0),
            corner(x1, y0),
            corner(x1, y1),
            corner(x0, y1),
        ];
        let first = mesh.positions.len() as u32;
        mesh.positions.extend(quad);
        mesh.normals.extend([normal; 4]);
        mesh.colors.extend([color; 4]);
        // Wind toward the normal.
        let facing = scenery::cross(
            scenery::sub(quad[1], quad[0]),
            scenery::sub(quad[2], quad[0]),
        );
        if scenery::dot(facing, normal) >= 0.0 {
            mesh.indices
                .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        } else {
            mesh.indices
                .extend([first, first + 2, first + 1, first, first + 3, first + 2]);
        }
    }
}

/// A block figure: legs, body, arms, head and hair, posed. `scale` shrinks children; `detail`
/// adds shoes, a belt, eyes and long hair.
pub(crate) fn figure(
    b: &mut Builder,
    colors: &Colors,
    moment: &Moment,
    scale: f32,
    detail: bool,
    female: bool,
) {
    let h = moment.heading;
    let yaw = if h[0].abs() + h[2].abs() < 1e-6 {
        0.0
    } else {
        (-h[0]).atan2(h[2])
    };
    let (s, c) = yaw.sin_cos();
    let at = moment.at;
    let place = |x: f32, y: f32, z: f32| -> Point {
        let (x, y, z) = (x * scale, y * scale, z * scale);
        [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
    };
    let size = |v: Point| v.map(|x| x * scale);
    let skin = colors.skin[1];
    let cloth = colors.cloth[1];
    let legs = colors.cloth[2];
    let hair = colors.hair[0];
    match moment.pose {
        Pose::Sleep => {
            // Lying along the heading, head toward it.
            b.block(
                place(0.0, 0.0, -0.005),
                yaw,
                size([0.026, 0.014, 0.05]),
                cloth,
                Some(cloth),
            );
            b.block(
                place(0.0, 0.0, 0.03),
                yaw,
                size([0.017, 0.014, 0.017]),
                skin,
                Some(hair),
            );
            return;
        }
        Pose::Ill => {
            // Sitting on the doorstep, legs forward, a little pale.
            b.block(
                place(0.0, 0.0, 0.012),
                yaw,
                size([0.022, 0.009, 0.03]),
                legs,
                Some(legs),
            );
            b.block(
                place(0.0, 0.0, -0.004),
                yaw,
                size([0.028, 0.03, 0.016]),
                cloth,
                Some(cloth),
            );
            b.block(
                place(0.0, 0.03, 0.0),
                yaw,
                size([0.018, 0.018, 0.018]),
                colors.skin[0],
                Some(hair),
            );
            return;
        }
        _ => {}
    }
    let swing = if moment.pose.moving() {
        [0.008, 0.0, -0.008, 0.0][moment.frame % 4]
    } else {
        0.0
    };
    // Legs.
    for (side, step) in [(-1.0, swing), (1.0, -swing)] {
        let foot = place(side * 0.006, 0.0, step);
        b.block(foot, yaw, size([0.009, 0.03, 0.011]), legs, None);
        if detail {
            b.block(
                foot,
                yaw,
                size([0.0104, 0.007, 0.0128]),
                colors.shoes,
                Some(colors.shoes),
            );
        }
    }
    // Body.
    let grieve = moment.pose == Pose::Grieve;
    b.block(
        place(0.0, 0.03, 0.0),
        yaw,
        size([0.028, 0.027, 0.016]),
        cloth,
        Some(cloth),
    );
    if detail {
        b.block(
            place(0.0, 0.034, 0.0),
            yaw,
            size([0.0296, 0.004, 0.0176]),
            colors.cloth[2],
            None,
        );
    }
    // Arms: down and swinging, raised, or one raised.
    let (left_up, right_up) = match moment.pose {
        Pose::Celebrate => (true, true),
        Pose::Argue => (false, true),
        Pose::Social => (false, (moment.at[0] * 7.0).sin() > 0.0),
        _ => (false, false),
    };
    for (side, up, step) in [(-1.0, left_up, -swing), (1.0, right_up, swing)] {
        let (y, length) = if up { (0.052, 0.03) } else { (0.031, 0.024) };
        b.block(
            place(side * 0.0185, y, step),
            yaw,
            size([0.007, length, 0.008]),
            cloth,
            Some(if up { skin } else { cloth }),
        );
        if !up {
            // Hands.
            b.block(
                place(side * 0.0185, 0.027, step),
                yaw,
                size([0.0072, 0.005, 0.0082]),
                skin,
                None,
            );
        }
    }
    if matches!(moment.pose, Pose::Carry) {
        b.block(
            place(0.0, 0.04, -0.015),
            yaw,
            size([0.022, 0.02, 0.012]),
            colors.load,
            Some(colors.load),
        );
    }
    if moment.pose == Pose::Eat {
        b.block(
            place(0.008, 0.04, 0.011),
            yaw,
            size([0.008, 0.006, 0.008]),
            colors.load,
            Some(colors.load),
        );
    }
    // Head and hair.
    let (nod, head_y) = if grieve { (0.004, 0.052) } else { (0.0, 0.057) };
    b.block(
        place(0.0, head_y, nod),
        yaw,
        size([0.018, 0.018, 0.018]),
        skin,
        Some(hair),
    );
    let long = female && detail;
    let (hair_from, hair_len) = if long {
        (0.045, 0.031)
    } else {
        (head_y + 0.006, 0.012)
    };
    b.block(
        place(0.0, hair_from, nod - 0.0095),
        yaw,
        size([0.0196, hair_len, 0.003]),
        hair,
        Some(hair),
    );
    if detail {
        // Two eyes, a hair in front of the face.
        for side in [-1.0, 1.0] {
            let eye = |x: f32, y: f32| place(side * 0.004 + x, head_y + 0.009 + y, nod + 0.0092);
            let quad = [
                eye(-0.0015, -0.0015),
                eye(0.0015, -0.0015),
                eye(0.0015, 0.0015),
                eye(-0.0015, 0.0015),
            ];
            b.face(&quad, colors.ink, place(0.0, head_y + 0.009, nod));
        }
    }
}

// --- In the app -------------------------------------------------------------------------------

use bevy::prelude::{
    Assets, Camera, Commands, Component, Mesh, Mesh3d, Query, Res, ResMut, Resource, Single, Time,
    Window, With,
};

/// Marks the one mesh that holds everyone shown.
#[derive(Component)]
pub struct Crowd;

/// What the crowd is drawn from: the drawings, the places and today's plans.
#[derive(Resource)]
pub struct Folk {
    pub drawings: Drawings,
    pub places: Places,
    pub plans: Vec<Plan>,
    /// The day, the shown towns and the allowance the plans were made for.
    made_for: Option<(u32, crate::Shown, usize)>,
    /// The held moment and the eye the mesh was last built for.
    drawn_at: Option<(i64, [i32; 4])>,
}

impl Folk {
    pub fn new(drawings: Drawings) -> Self {
        Self {
            drawings,
            places: Places::default(),
            plans: Vec::new(),
            made_for: None,
            drawn_at: None,
        }
    }

    /// Drop the places and plans of the last world, so a new one is read from scratch.
    pub fn forget(&mut self) {
        self.places = Places::default();
        self.plans.clear();
        self.made_for = None;
        self.drawn_at = None;
    }
}

/// The eye of a camera, for a window of `height` screen pixels.
pub fn eye_of(camera: &bevy::prelude::Transform, height: f32) -> Eye {
    let right = camera.right();
    let flat = scenery::normalize([right.x, 0.0, right.z]);
    let art_rows = height / crate::look::PIXEL as f32;
    Eye {
        position: camera.translation.to_array(),
        right: flat,
        pixels_per_unit: art_rows / (2.0 * (crate::camera::FIELD_OF_VIEW / 2.0).tan()),
    }
}

/// Rebuilds the crowd: new plans when a day passes or the camera comes closer or farther, and a
/// new mesh on every held step of the motion (12 per second) or when the eye moves.
#[allow(clippy::too_many_arguments)]
pub fn show_people(
    time: Res<Time>,
    sim: Res<crate::sim::Sim>,
    paints: Res<crate::Paints>,
    shown: Res<crate::Shown>,
    mut folk: ResMut<Folk>,
    mut meshes: ResMut<Assets<Mesh>>,
    camera: Single<(&bevy::prelude::Transform, &crate::camera::Orbit), With<Camera>>,
    windows: Query<&Window>,
    crowd: Query<&Mesh3d, With<Crowd>>,
) {
    let world = sim.world();
    let Some(campaign) = world.campaign() else {
        return;
    };
    let (transform, orbit) = *camera;
    let height = windows
        .iter()
        .next()
        .map_or(720.0, |window| window.resolution.height());
    let eye = eye_of(transform, height);
    let focus_pixels = HEIGHT * eye.pixels_per_unit / orbit.distance.max(0.01);
    let per_town = allowance(focus_pixels);
    let day = sim.calendar().day_index;
    let key = (day, *shown, per_town);
    let folk = &mut *folk;
    if folk.made_for != Some(key) {
        if folk.made_for.is_none_or(|(_, before, _)| before != *shown) {
            folk.places = Places::of(campaign.terrain(), &shown.climate, &shown.houses);
        }
        folk.plans = plans(world, &folk.places, per_town);
        folk.made_for = Some(key);
        folk.drawn_at = None;
    }
    let seconds = time.elapsed_secs();
    let step = (seconds * STEPS).floor() as i64;
    let p = eye.position;
    let at = [p[0], p[1], p[2], orbit.yaw].map(|v| (v * 200.0).round() as i32);
    if folk.drawn_at == Some((step, at)) {
        return;
    }
    folk.drawn_at = Some((step, at));
    let data = crowd_mesh(&folk.plans, seconds, &eye, &folk.drawings, &paints.0);
    for target in &crowd {
        if let Some(mut mesh) = meshes.get_mut(&target.0) {
            *mesh = crate::relief_mesh(data.clone());
        }
    }
}

/// Spawns the empty crowd; `show_people` fills it.
pub fn spawn_crowd(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: bevy::prelude::MeshMaterial3d<crate::look::ToonMaterial>,
    palette: &Palette,
) {
    let empty = crowd_mesh(&[], 0.0, &Eye::default(), &Drawings::empty(), palette);
    commands.spawn((
        crate::WorldPart,
        Crowd,
        Mesh3d(meshes.add(crate::relief_mesh(empty))),
        material,
        bevy::prelude::Transform::default(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn setup() -> (World, Palette, Atlas) {
        (
            World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME),
            Palette::load().unwrap(),
            Atlas::load().unwrap(),
        )
    }

    fn places(world: &World) -> Places {
        let terrain = world.campaign().unwrap().terrain();
        Places::of(terrain, &Climate::of(world), &Houses::of(world))
    }

    #[test]
    fn every_character_has_every_pose_at_three_sizes() {
        let (_, palette, atlas) = setup();
        let drawings = Drawings::load(&atlas, &palette);
        assert_eq!(drawings.len(), 12 * Pose::ALL.len());
        for female in [true, false] {
            for character in 0..6 {
                let kit = Kit {
                    skin: 0,
                    hair: 0,
                    cloth: 0,
                    female,
                    child: false,
                    character,
                    trade: Trade::None,
                };
                for pose in Pose::ALL {
                    let drawing = drawings.get(&kit, pose, 0).unwrap();
                    assert_eq!(drawing.sizes, [24, 12, 6]);
                    for runs in &drawing.runs {
                        assert!(!runs.is_empty(), "{} {pose:?}", kit.name());
                    }
                }
                assert_eq!(drawings.by[&(kit.name(), Pose::Walk)].len(), 4);
            }
        }
    }

    #[test]
    fn drawings_take_skin_hair_and_clothes_from_the_kit() {
        let (_, palette, atlas) = setup();
        let drawings = Drawings::load(&atlas, &palette);
        let mut layers = [false; 3];
        for drawing in drawings.by.values().flatten() {
            for run in &drawing.runs[0] {
                match run.layer {
                    Layer::Skin(_) => layers[0] = true,
                    Layer::Hair(_) => layers[1] = true,
                    Layer::Cloth(_) => layers[2] = true,
                    Layer::Fixed(rgb) => {
                        assert!(
                            palette.contains(Swatch(rgb)),
                            "{rgb:?} is not in the palette"
                        )
                    }
                }
            }
        }
        assert_eq!(layers, [true; 3]);
        // Every kit color is a palette color.
        for skin in 0..6 {
            for hair in 0..6 {
                for cloth in 0..8 {
                    let kit = Kit {
                        skin,
                        hair,
                        cloth,
                        female: true,
                        child: false,
                        character: 0,
                        trade: Trade::None,
                    };
                    let colors = Colors::of(&kit, &palette);
                    assert_ne!(colors.skin[1], palette.ink.linear());
                    assert_ne!(colors.cloth[1], palette.ink.linear());
                }
            }
        }
    }

    #[test]
    fn kits_follow_the_people() {
        let (world, _, _) = setup();
        let mut skins = [0; 6];
        let mut cloths = [0; 8];
        for (id, person) in world.people().filter(|(_, p)| p.died.is_none()) {
            let kit = Kit::of(&world, id);
            assert_eq!(kit.female, person.female);
            let age = person.age(world.month());
            assert_eq!(kit.child, age < 13);
            if age >= 72 {
                assert_eq!(HAIRS[kit.hair], "hair_white");
            }
            assert_eq!(kit, Kit::of(&world, id), "a kit is the same every time");
            skins[kit.skin] += 1;
            cloths[kit.cloth] += 1;
        }
        assert!(skins.iter().filter(|&&n| n > 0).count() >= 5, "{skins:?}");
        assert!(cloths.iter().all(|&n| n > 0), "{cloths:?}");
        // A household dresses alike.
        let campaign = world.campaign().unwrap();
        let mut by_home: BTreeMap<usize, usize> = BTreeMap::new();
        for id in world.residents(0) {
            let home = campaign.life(id).unwrap().household;
            let cloth = Kit::of(&world, id).cloth;
            assert_eq!(*by_home.entry(home).or_insert(cloth), cloth);
        }
    }

    #[test]
    fn plans_put_people_in_their_own_town_doing_what_the_simulation_says() {
        let (world, _, _) = setup();
        let places = places(&world);
        let plans = plans(&world, &places, 32);
        assert!(plans.len() > 40);
        let campaign = world.campaign().unwrap();
        for plan in &plans {
            assert_eq!(world.person(plan.id).town, plan.town);
            let hall = places.hall[plan.town].unwrap();
            let life = campaign.life(plan.id).unwrap();
            let moment = plan.at(3.0);
            // Everyone stays within reach of their town.
            let d = scenery::sub(moment.at, hall);
            assert!((d[0] * d[0] + d[2] * d[2]).sqrt() < 6.0);
            if life.condition.is_some() {
                assert!(matches!(
                    plan.errand,
                    Errand::Stay {
                        pose: Pose::Ill,
                        ..
                    }
                ));
            }
            if matches!(life.activity, Activity::Work | Activity::Thrift)
                && life.condition.is_none()
                && !life.received_ration
                && life.hunger < 40
                && !places.fields[plan.town].is_empty()
            {
                assert!(matches!(plan.errand, Errand::Rows { .. }));
            }
        }
        assert!(plans
            .iter()
            .any(|p| matches!(p.errand, Errand::Rows { .. })));
        assert_eq!(
            plans,
            super::plans(&world, &places, 32),
            "plans are deterministic"
        );
    }

    #[test]
    fn motion_moves_in_held_steps_and_walkers_really_walk() {
        let (world, _, _) = setup();
        let plans = plans(&world, &places(&world), 32);
        let walker = plans
            .iter()
            .find(|p| matches!(p.errand, Errand::Shuttle { .. } | Errand::Rows { .. }))
            .unwrap();
        // Within one step of 1/12 s nothing changes.
        assert_eq!(walker.at(10.0), walker.at(10.0 + 0.5 / STEPS));
        let mut seen = Vec::new();
        let mut moved = false;
        for k in 0..240 {
            let moment = walker.at(k as f32 * 0.25);
            if let Some(last) = seen.last() {
                moved |= moment.at != *last;
            }
            seen.push(moment.at);
        }
        assert!(moved);
    }

    #[test]
    fn far_people_are_sprites_near_people_are_figures_and_too_far_is_nothing() {
        let (world, palette, atlas) = setup();
        let drawings = Drawings::load(&atlas, &palette);
        let plans = plans(&world, &places(&world), 32);
        let plan = plans[0];
        let at = plan.at(0.0).at;
        let eye_at = |distance: f32| Eye {
            position: [at[0], at[1] + distance, at[2] + distance],
            right: [1.0, 0.0, 0.0],
            pixels_per_unit: 340.0 / (2.0 * (0.25_f32).tan()),
        };
        let one = [plan];
        let near = crowd_mesh(&one, 0.0, &eye_at(0.4), &drawings, &palette);
        let mid = crowd_mesh(&one, 0.0, &eye_at(2.0), &drawings, &palette);
        let far = crowd_mesh(&one, 0.0, &eye_at(400.0), &drawings, &palette);
        assert!(near.positions.iter().any(|p| p[1] > at[1]));
        assert!(mid.positions.iter().any(|p| p[1] > at[1]));
        assert!(
            far.positions.iter().all(|p| p[1] < -10.0),
            "too far: nothing drawn"
        );
        // The sprite is flat (all its normals equal and level), the figure is not.
        let flat = |m: &ReliefMesh| m.normals.iter().all(|n| *n == m.normals[0] && n[1] == 0.0);
        assert!(flat(&mid));
        assert!(!flat(&near));
        for mesh in [&near, &mid] {
            assert_eq!(mesh.positions.len(), mesh.normals.len());
            assert_eq!(mesh.positions.len(), mesh.colors.len());
            for tri in mesh.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize]);
                let facing = scenery::cross(scenery::sub(b, a), scenery::sub(c, a));
                assert!(scenery::dot(facing, mesh.normals[tri[0] as usize]) > 0.0);
            }
        }
    }

    #[test]
    fn the_sick_sit_and_sleepers_lie_lower_than_walkers_stand() {
        let (_, palette, _) = setup();
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            character: 0,
            trade: Trade::None,
        };
        let colors = Colors::of(&kit, &palette);
        let top = |pose: Pose| {
            let mut b = Builder::new(&palette);
            let moment = Moment {
                at: [0.0; 3],
                pose,
                frame: 1,
                heading: [1.0, 0.0, 0.0],
            };
            figure(&mut b, &colors, &moment, 1.0, true, false);
            b.mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::MIN, f32::max)
        };
        let standing = top(Pose::Walk);
        assert!((standing - HEIGHT).abs() < 0.005, "{standing}");
        assert!(top(Pose::Ill) < standing * 0.75);
        assert!(top(Pose::Sleep) < standing * 0.3);
        assert!(top(Pose::Celebrate) > standing);
    }

    #[test]
    fn villagers_dress_by_trade_and_task_and_stand_as_tall_as_people() {
        let palette = Palette::load().unwrap();
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            character: 0,
            trade: Trade::None,
        };
        let build = |who: &Villager, pose: cast::Pose| {
            let mut b = Builder::new(&palette);
            cast::villager(&mut b, who, pose);
            assert!(b.missing.borrow().is_empty(), "{:?}", b.missing.borrow());
            b.mesh
        };
        let plain = build(&kit.villager(false), cast::Pose::REST);
        // A villager is a person: as tall as the crowd's figures, on the ground.
        let (low, high) = kit::bounds(&plain);
        assert!(low[1].abs() < 1e-4);
        assert!(
            (high[1] - HEIGHT).abs() < HEIGHT * 0.12,
            "{} against {HEIGHT}",
            high[1]
        );
        // Every trade looks different from no trade and from each other.
        let mut looks = vec![plain.clone()];
        for trade in [Trade::Commerce, Trade::Craft, Trade::Faith, Trade::Medicine] {
            let mesh = build(&Kit { trade, ..kit }.villager(false), cast::Pose::REST);
            assert!(
                looks.iter().all(|other| other != &mesh),
                "{trade:?} looks like another"
            );
            looks.push(mesh);
        }
        // In the field the hoe and the straw hat win over the trade.
        let smith = Kit {
            trade: Trade::Craft,
            ..kit
        };
        let at_field = build(&smith.villager(true), cast::Pose::REST);
        assert_eq!(at_field, build(&kit.villager(true), cast::Pose::REST));
        assert_ne!(at_field, build(&smith.villager(false), cast::Pose::REST));
        // Children are smaller and do not work the fields.
        let child = Kit { child: true, ..kit };
        assert!(!child.villager(true).field);
        let small = build(&child.villager(false), cast::Pose::REST);
        let (_, top) = kit::bounds(&small);
        assert!((top[1] / high[1] - CHILD).abs() < 0.05);
        // The household's dye and the person's skin are the kit's own.
        let who = kit.villager(false);
        assert_eq!(
            (who.skin, who.hair, who.cloth),
            (SKINS[2], HAIRS[1], CLOTHS[3])
        );
        // The career ladders the trades are read from exist in the simulation.
        for (name, trade) in [
            ("Comercio", Trade::Commerce),
            ("Artesanía", Trade::Craft),
            ("Fe", Trade::Faith),
            ("Medicina", Trade::Medicine),
        ] {
            assert_eq!(Trade::of_track(name), trade);
            let tracks = strata_sim::campaign::track_count();
            assert!((0..tracks).any(|track| strata_sim::campaign::track_name(track) == name));
        }
        assert_eq!(Trade::of_track("Pesca"), Trade::None);
    }

    #[test]
    fn the_kit_draws_walkers_and_field_hands_and_leaves_the_other_poses_alone() {
        let moment = |pose, frame| Moment {
            at: [0.0; 3],
            pose,
            frame,
            heading: [0.0, 0.0, 1.0],
        };
        // The walk's four drawings: a stride, passing, the other stride, passing.
        let strides: Vec<f32> = (0..4)
            .map(|frame| {
                villager_pose(&moment(Pose::Walk, frame), false, 0.0, 1)
                    .unwrap()
                    .stride
            })
            .collect();
        assert_eq!(strides, [1.0, 0.0, -1.0, 0.0]);
        assert_eq!(
            villager_pose(&moment(Pose::Idle, 0), false, 3.0, 1),
            Some(cast::Pose::REST)
        );
        assert_eq!(
            villager_pose(&moment(Pose::Social, 0), false, 3.0, 1),
            Some(cast::Pose::REST)
        );
        // Standing in the field, the hoe goes up and comes down over time, in held drawings.
        let swings: Vec<f32> = (0..12)
            .map(|k| {
                villager_pose(&moment(Pose::Idle, 0), true, k as f32 / STEPS, 1)
                    .unwrap()
                    .swing
            })
            .collect();
        assert!(
            swings.iter().any(|&s| s > 0.5) && swings.iter().any(|&s| s < -0.5),
            "{swings:?}"
        );
        assert_eq!(
            villager_pose(&moment(Pose::Idle, 0), true, 0.51, 1),
            villager_pose(&moment(Pose::Idle, 0), true, 0.53, 1),
            "a drawing is held for a twelfth of a second"
        );
        // Two neighbours do not swing together.
        assert_ne!(
            villager_pose(&moment(Pose::Idle, 0), true, 0.0, 1),
            villager_pose(&moment(Pose::Idle, 0), true, 0.0, 2)
        );
        // What the simulation says a person is going through keeps its own figure.
        for pose in [
            Pose::Carry,
            Pose::Sleep,
            Pose::Ill,
            Pose::Argue,
            Pose::Celebrate,
            Pose::Eat,
            Pose::Grieve,
        ] {
            assert_eq!(
                villager_pose(&moment(pose, 0), true, 0.0, 1),
                None,
                "{pose:?}"
            );
        }
        // A figure turns to face where it heads.
        assert_eq!(yaw_of([0.0, 0.0, 1.0]), 0.0);
        assert_eq!(yaw_of([0.0; 3]), 0.0);
        assert!((yaw_of([-1.0, 0.0, 0.0]) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    #[test]
    fn the_plaza_ring_clears_the_hall_and_stays_on_its_tile() {
        let palette = Palette::load().unwrap();
        // The hall as `scenery::towns` sets it down: centred on its footprint, at full size.
        let mut hall = kit::build(kit::find("building_civic").unwrap(), &palette).0;
        kit::centre(&mut hall);
        let (low, high) = kit::bounds(&hall);
        let corner = low[0].abs().max(high[0]).hypot(low[2].abs().max(high[2]));
        // A person is about 0.03 wide: the ring leaves room for them outside the farthest corner.
        assert!(
            PLAZA >= corner + 0.015,
            "the ring ({PLAZA}) is inside the hall ({corner})"
        );
        // And the widest ring is still on the plaza's own hex (0.5 to its nearest edge).
        const { assert!(PLAZA + 0.04 * 2.0 + 0.015 < 0.5) };
        // Everyone the island shows who stands still stands clear of their hall.
        let (world, _, _) = setup();
        let campaign = world.campaign().unwrap();
        let terrain = campaign.terrain();
        let (climate, houses) = (Climate::of(&world), Houses::of(&world));
        let places = Places::of(terrain, &climate, &houses);
        for plan in plans(&world, &places, 40) {
            let Some(centre) = places.hall[plan.town] else {
                continue;
            };
            if let Errand::Stay { at, .. } = plan.errand {
                let away = (at[0] - centre[0]).hypot(at[2] - centre[2]);
                // Doors are far from the hall; the plaza ring is the closest anyone stands.
                assert!(
                    away >= PLAZA - 1e-4,
                    "person {} stands {away} from the hall",
                    plan.id
                );
            }
        }
    }
}
