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
use std::sync::OnceLock;

use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::Activity;
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::{Freshwater, Terrain};

use crate::atlas::Atlas;
use crate::kit;
use crate::kit::ailments::Ailment;
use crate::kit::figures::{self as cast, Trade, Villager};
use crate::kit::forms::LOOKS;
use crate::kit::{gestures, labors, motion};
use crate::palette::{Palette, Swatch};
use crate::relief::{self, scatter, ReliefMesh};
use crate::renewal::{self, Eras};
use crate::scenery::{self, Builder, Houses, Point, HOUSES_PER_TILE};
use crate::seasons::Climate;
use crate::wardrobe::{dress, Wear};

pub mod living;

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
    /// Years lived: the figure's height and build follow them.
    pub age: u8,
    /// Carrying a wound from an accident.
    pub wounded: bool,
    /// Ill, and of what: something of their own or what goes about the town.
    pub ill: Option<Ailment>,
    /// The era whose clothes they wear (`scenery::look_of`): the island's, once they have
    /// changed into them (`renewal::clothes`).
    pub era: u8,
    /// Which of the six drawn characters of their sex lends the sprite.
    pub character: usize,
    /// The career ladder they are on, if any: it dresses the figure seen up close.
    pub trade: Trade,
}

/// How tall a person of this age stands against a grown adult, in hundredths. A toddler
/// reaches a hip; a child grows every year until eighteen; the old lose a little after seventy.
pub fn stature(age: u32) -> u8 {
    let grown = match age {
        0..=17 => 45 + age * 55 / 18,
        18..=69 => 100,
        _ => 100 - ((age - 70) / 2).min(6),
    };
    grown as u8
}

impl Kit {
    pub fn of(world: &World, id: usize) -> Self {
        let today = world.campaign().map_or(0, |campaign| campaign.day());
        Self::on(world, id, today)
    }

    /// The person as they were on a day gone by: their age, their hair and the clothes of the era
    /// they lived in then. The home and the trade are the last they are known to have had.
    pub fn on(world: &World, id: usize, day: u32) -> Self {
        let person = world.person(id);
        let past = world
            .campaign()
            .is_some_and(|campaign| day < campaign.day());
        let age = person.age(if past {
            day / DAYS_PER_MONTH
        } else {
            world.month()
        });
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
            age: age.min(120) as u8,
            // Nobody changes clothes the day an era begins: each does in their own time, and who
            // is born in it wears nothing older.
            era: world.campaign().map_or(0, |campaign| {
                let born = u32::try_from(person.born)
                    .ok()
                    .map(|month| month * DAYS_PER_MONTH);
                // Who has the coins dresses in the new fashion first, and the old hold on to theirs.
                Eras::of(campaign).worn(
                    if past { day } else { campaign.day() },
                    born,
                    |change, began| {
                        let purse = campaign.purse_at_era(change, id).unwrap_or(0);
                        let years = (began / DAYS_PER_MONTH) as i32 - person.born;
                        renewal::clothes(id, purse, (years.max(0) / 12) as u32)
                    },
                )
            }),
            wounded: !past
                && life.is_some_and(|life| {
                    matches!(life.condition, Some(strata_sim::campaign::Condition::Wound))
                }),
            ill: world
                .campaign()
                .filter(|_| !past)
                .and_then(|campaign| Ailment::of(campaign, id)),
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

    /// Whether they are too ill, or too hurt, to be about.
    pub fn poorly(&self) -> bool {
        self.ill.is_some() || self.wounded
    }

    fn name(&self) -> &'static str {
        if self.female {
            WOMEN[self.character]
        } else {
            MEN[self.character]
        }
    }

    /// What they wear in the drawing seen from afar.
    fn wear(&self) -> Wear {
        let grown = stature(u32::from(self.age)) > 90;
        Wear {
            look: self.era.min(LOOKS - 1),
            trade: if grown { self.trade } else { Trade::None },
            grown,
        }
    }

    /// This person as the kit draws them up close. `field` is whether they are at work in one.
    pub fn villager(&self, field: bool) -> Villager {
        Villager {
            skin: SKINS[self.skin.min(SKINS.len() - 1)],
            hair: HAIRS[self.hair.min(HAIRS.len() - 1)],
            cloth: CLOTHS[self.cloth.min(CLOTHS.len() - 1)],
            female: self.female,
            size: f32::from(stature(u32::from(self.age))) / 100.0,
            trade: self.trade,
            field: field && !self.child,
            holds: cast::Hold::Own,
            era: self.era,
            age: u32::from(self.age),
            wounded: self.wounded,
            ill: self.ill,
            rules: false,
        }
    }

    pub fn height(&self) -> f32 {
        HEIGHT * f32::from(stature(u32::from(self.age))) / 100.0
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

impl Drawing {
    fn of(layers: &[Option<Layer>], side: usize) -> Self {
        Self {
            sizes: [side as u8, (side / 2) as u8, (side / 4) as u8],
            runs: [
                runs(layers, side),
                runs(&shrink(layers, side, 2), side / 2),
                runs(&shrink(layers, side, 4), side / 4),
            ],
        }
    }
}

/// Every character drawing, by character name and pose.
#[derive(PartialEq)]
pub struct Drawings {
    by: BTreeMap<(&'static str, Pose), Vec<Drawing>>,
    /// What each was read from, to dress it in other clothes.
    plain: BTreeMap<(&'static str, Pose), Vec<Plain>>,
    /// The same drawings in the clothes of the other eras and of the callings (`wardrobe`), each
    /// made the first time somebody is seen in it: an island lives one era at a time, and all of
    /// them together would take many times the memory.
    worn: BTreeMap<(&'static str, Pose, Wear), OnceLock<Vec<Drawing>>>,
    palette: Option<Palette>,
}

/// A character of the atlas, and what `classify` read in each of its texels.
#[derive(PartialEq)]
struct Plain {
    texels: Vec<[u8; 4]>,
    layers: Vec<Option<Layer>>,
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
        let mut plain = BTreeMap::new();
        for name in WOMEN.iter().chain(MEN.iter()) {
            for pose in Pose::ALL {
                let (mut drawings, mut read) = (Vec::new(), Vec::new());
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
                    drawings.push(Drawing::of(&full, side));
                    read.push(Plain {
                        texels,
                        layers: full,
                    });
                }
                if !drawings.is_empty() {
                    by.insert((*name, pose), drawings);
                    plain.insert((*name, pose), read);
                }
            }
        }
        let worn = Wear::all()
            .flat_map(|wear| {
                plain
                    .keys()
                    .map(move |&(name, pose)| ((name, pose, wear), OnceLock::new()))
            })
            .collect();
        Self {
            by,
            plain,
            worn,
            palette: Some(palette.clone()),
        }
    }

    /// The drawing of a pose for a kit, falling back to standing still when the character has no
    /// drawing for it.
    pub fn get(&self, kit: &Kit, pose: Pose, frame: usize) -> Option<&Drawing> {
        let name = kit.name();
        let wear = kit.wear();
        let of = |pose: Pose| {
            if wear.drawn() {
                return self.by.get(&(name, pose));
            }
            let (plain, palette) = (self.plain.get(&(name, pose))?, self.palette.as_ref()?);
            let worn = self.worn.get(&(name, pose, wear))?;
            Some(worn.get_or_init(|| {
                let dressed = |plain: &Plain| {
                    let Plain { texels, layers } = plain;
                    let dressed = dress(palette, texels, layers, pose, kit.female, wear);
                    Drawing::of(&dressed, layers.len().isqrt())
                };
                plain.iter().map(dressed).collect()
            }))
        };
        let drawings = of(pose).or_else(|| of(Pose::Idle))?;
        Some(&drawings[frame % drawings.len()])
    }

    pub fn empty() -> Self {
        Self {
            by: BTreeMap::new(),
            plain: BTreeMap::new(),
            worn: BTreeMap::new(),
            palette: None,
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
    /// On the road to another town: where they are now, already on the ground or on a bridge
    /// (`journeys`).
    Walks {
        at: Point,
        heading: Point,
    },
    /// On their way through the town at this very moment (`living`): where they are and which
    /// way they go. Their feet follow the land.
    Goes {
        at: Point,
        heading: Point,
        pose: Pose,
    },
    /// Round and round a point: children at play, a ring of dancers. `pace` is how fast
    /// against a walk, and its sign which way round.
    Circle {
        centre: Point,
        radius: f32,
        pace: f32,
    },
}

/// What a person is seen doing up close, beyond where they stand and whether they walk: the
/// gesture of the activity the simulation gives them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Act {
    #[default]
    Plain,
    /// Talking with the neighbour they face: they take turns.
    Converse,
    /// Quarrelling with the one they face.
    Quarrel,
    /// At the stall with a coin held out.
    Buy,
    /// Behind the stall, offering their goods.
    Sell,
    /// To the well and back with a bucket.
    Fetch,
    /// Running: a child at play.
    Run,
    /// On their knees, hands together.
    Kneel,
    /// Sitting with an open book.
    Read,
    /// Sitting down to rest.
    Sit,
    /// Sitting on the plaza's bench.
    Perch,
    /// Working with the tool of their trade.
    Craft,
    /// Speaking to the plaza with both arms.
    Preach,
    /// In the ring of dancers, arms in the air.
    Dance,
    /// A neighbour of a hamlet, gathered at its well.
    Gather,
    /// With something of the day's plan in their hands: fish, a sack, bread, books. `carried.rs`
    /// draws the thing; here it only frees their hands and their back.
    Bears(crate::kit::carry::Good),
}

/// One visible person and their day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub id: usize,
    pub town: usize,
    pub kit: Kit,
    pub errand: Errand,
    pub act: Act,
}

/// Where a town's people go: their doors, the hall's plaza and the fields.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Places {
    pub hall: [Option<Point>; MAX_TOWNS],
    pub doors: [Vec<Point>; MAX_TOWNS],
    pub fields: [Vec<Point>; MAX_TOWNS],
    /// Where a smith stands at the forge of the town's smithy, and the forge they face.
    pub forge: [Option<(Point, Point)>; MAX_TOWNS],
    /// The doors of the town's hamlets, each with the well of its hamlet.
    pub outlying: [Vec<(Point, Point)>; MAX_TOWNS],
    pub country: [Country; MAX_TOWNS],
}

/// Where those who live off the land of a town go: each a place to stand and what they face.
/// None where the town has nothing of the kind within reach.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Country {
    pub shore: Option<(Point, Point)>,
    pub woods: Option<(Point, Point)>,
    pub rock: Option<(Point, Point)>,
    pub grass: Option<(Point, Point)>,
}

/// How far from its hall a town's people are shown at work on the land, in tiles.
const COUNTRY: i32 = 6;

impl Country {
    fn of(terrain: &Terrain, climate: &Climate, town: usize) -> Self {
        let hall = terrain.towns[town].tile;
        let built = scenery::building_tiles(terrain, climate, town);
        let mut near: Vec<(i32, usize)> = (0..terrain.tiles.len())
            .map(|tile| {
                let steps = strata_sim::terrain::hex_distance(hall, tile, terrain.width);
                (steps, tile)
            })
            .filter(|&(steps, tile)| {
                (1..=COUNTRY).contains(&steps)
                    && terrain.tiles[tile].biome != 0
                    && terrain.tiles[tile].freshwater == Freshwater::None
                    && !built.contains(&tile)
                    && relief::is_field(terrain, tile, climate).is_none()
            })
            .collect();
        near.sort_unstable();
        let point = |tile| scenery::tile_point(terrain, tile);
        let part = |a: Point, b: Point, t: f32| {
            std::array::from_fn(|k| {
                if k == 1 {
                    a[1]
                } else {
                    a[k] + (b[k] - a[k]) * t
                }
            })
        };
        // On the town's side of the tile, looking into it.
        let inside = |is: &dyn Fn(usize) -> bool| {
            let &(_, tile) = near.iter().find(|&&(_, tile)| is(tile))?;
            let (at, home) = (point(tile), point(hall));
            let away = (home[0] - at[0]).hypot(home[2] - at[2]).max(1e-3);
            Some((part(at, home, 0.2 / away), at))
        };
        let yields = |tile: usize| terrain.tiles[tile].yields();
        let shore = near.iter().find_map(|&(_, tile)| {
            let (x, y) = (tile % terrain.width, tile / terrain.width);
            let sea = (0..6)
                .filter_map(|edge| relief::neighbour(terrain, x, y, edge))
                .find(|&next| terrain.tiles[next].is_sea())?;
            Some((part(point(tile), point(sea), 0.3), point(sea)))
        });
        Self {
            shore,
            woods: inside(&|tile| yields(tile).wood > 0),
            rock: inside(&|tile| yields(tile).metal > 0)
                .or_else(|| inside(&|tile| yields(tile).stone > 0)),
            grass: inside(&|tile| yields(tile).food > 0 && yields(tile).wood == 0),
        }
    }
}

/// A calling at its work: on the land of the town, or about its hall. The others keep the errand
/// they had.
fn posted(
    errand: Errand,
    trade: Trade,
    id: usize,
    hall: Point,
    door: Point,
    land: &Country,
) -> (Errand, Act) {
    // Several at one place stand in a line across what they face.
    let stand = |(at, facing): (Point, Point)| {
        let (x, z) = (facing[0] - at[0], facing[2] - at[2]);
        let long = x.hypot(z).max(1e-3);
        let side = 0.07 * ((id % 5) as f32 - 2.0);
        let shift = |p: Point| [p[0] - z / long * side, p[1], p[2] + x / long * side];
        Errand::Stay {
            at: shift(at),
            pose: Pose::Idle,
            facing: shift(facing),
        }
    };
    let on_the_land = |place: Option<(Point, Point)>, act| match place {
        Some(place) => (stand(place), act),
        None => (errand, Act::Plain),
    };
    let angle = angle_of(id);
    let edge = crate::dressing::PLAZA_EDGE;
    let by_the_hall = |facing| Errand::Stay {
        at: around(hall, PLAZA + 0.02, angle),
        pose: Pose::Idle,
        facing,
    };
    let round = |radius, pace| Errand::Circle {
        centre: hall,
        radius,
        pace,
    };
    match trade {
        Trade::Herd => on_the_land(land.grass, Act::Craft),
        Trade::Fish => on_the_land(land.shore, Act::Craft),
        Trade::Sailor => on_the_land(land.shore, Act::Craft),
        Trade::Forest => on_the_land(land.woods, Act::Craft),
        Trade::Mine => on_the_land(land.rock, Act::Craft),
        Trade::Clerk | Trade::Judge => (by_the_hall(hall), Act::Read),
        Trade::Politics => (by_the_hall(around(hall, edge, angle)), Act::Preach),
        // From door to door with the town's business.
        Trade::Envoy | Trade::Tax => (
            Errand::Shuttle {
                from: around(hall, PLAZA + 0.02, angle),
                to: door,
                pose: Pose::Walk,
            },
            Act::Plain,
        ),
        // The watch goes round at a stroll; the militia, the other way and in step.
        Trade::Guard => (round(edge + 0.03, 0.7), Act::Plain),
        Trade::Soldier => (round(PLAZA + 0.05, -1.0), Act::Plain),
        Trade::Mercenary => (by_the_hall(around(hall, edge, angle)), Act::Craft),
        // By the stall, where people talk.
        Trade::Spy => (
            Errand::Stay {
                at: around(hall, edge - 0.03, STALL + 0.3),
                pose: Pose::Idle,
                facing: around(hall, edge - 0.09, STALL),
            },
            Act::Plain,
        ),
        _ => (errand, Act::Plain),
    }
}

impl Places {
    /// The same places with the smithy of each town that has one, where the yards drew it.
    pub fn with_yards(
        mut self,
        terrain: &Terrain,
        climate: &Climate,
        houses: &Houses,
        yards: &crate::yard::Yards,
    ) -> Self {
        for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
            self.forge[town] =
                crate::yard::stand(terrain, climate, houses, yards, town, "building_workshop").map(
                    |(at, yaw)| {
                        // The forge is under the lean-to at the smithy's side; the smith works
                        // in front of it, facing the fire.
                        let (s, c) = yaw.sin_cos();
                        let out =
                            |x: f32, z: f32| [at[0] + x * c - z * s, at[1], at[2] + x * s + z * c];
                        (out(0.075, 0.14), out(0.075, 0.03))
                    },
                );
        }
        self
    }

    pub fn of(terrain: &Terrain, climate: &Climate, houses: &Houses) -> Self {
        let mut places = Self::default();
        for town in 0..terrain.towns.len().min(MAX_TOWNS) {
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
            places.outlying[town] = houses
                .hamlets
                .iter()
                .flatten()
                .filter(|aldea| aldea.town == town && aldea.tile < terrain.tiles.len())
                .flat_map(|aldea| {
                    let well = scenery::tile_point(terrain, aldea.tile);
                    (0..aldea.shown)
                        .filter(|&slot| aldea.lived_in(slot))
                        .map(move |slot| {
                            let (at, yaw) = scenery::house_spot(terrain, aldea.tile, slot);
                            let (s, c) = yaw.sin_cos();
                            ([at[0] - 0.12 * s, at[1], at[2] + 0.12 * c], well)
                        })
                })
                .collect();
            places.country[town] = Country::of(terrain, climate, town);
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
    for town in 0..world.town_count() {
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
            // A household lives behind one door: of the town, or of one of its hamlets.
            let outlying = &places.outlying[town];
            let home = life.household % (doors.len() + outlying.len()).max(1);
            if let Some(&(door, well)) = home.checked_sub(doors.len()).and_then(|n| outlying.get(n))
            {
                let (errand, act) = hamlet_day(life, kit.poorly(), id, door, well);
                plans.push(Plan {
                    id,
                    town,
                    kit,
                    errand,
                    act,
                });
                continue;
            }
            let door = if doors.is_empty() {
                around(hall, 0.35, angle_of(id))
            } else {
                doors[home.min(doors.len() - 1)]
            };
            let plaza = around(hall, PLAZA + 0.04 * (k % 3) as f32, angle_of(id));
            let facing_hall = hall;
            let errand = if kit.poorly() {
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
            // Someone well and fed is seen at what they are doing, with whom or at what.
            let ordinary = life.condition.is_none() && !life.received_ration && life.hunger < 40;
            let at_work = matches!(life.activity, Activity::Work | Activity::Thrift);
            let (errand, act) = if ordinary && at_work && kit.trade.is_calling() {
                posted(errand, kit.trade, id, hall, door, &places.country[town])
            } else if ordinary {
                enliven(
                    errand,
                    life.activity,
                    &kit,
                    id,
                    hall,
                    door,
                    places.forge[town],
                )
            } else {
                (errand, Act::Plain)
            };
            plans.push(Plan {
                id,
                town,
                kit,
                errand,
                act,
            });
        }
        // The dead of a disaster are not left alone: those of their house who live stand by
        // the bier until the burial.
        let biers: Vec<usize> = campaign
            .unburied(town)
            .take(crate::dressing::MAX_BIERS)
            .map(|casualty| casualty.person)
            .collect();
        for (n, dead) in biers.into_iter().enumerate() {
            let Some(house) = campaign.life(dead).map(|life| life.household) else {
                continue;
            };
            let bier = crate::dressing::bier(hall, n);
            let kin = residents
                .iter()
                .copied()
                .filter(|&id| {
                    campaign
                        .life(id)
                        .is_some_and(|life| life.household == house)
                })
                .take(MOURNERS);
            for (k, id) in kin.enumerate() {
                // Just inside the row of biers, one at the head and one at the foot.
                let toward = [hall[0] - bier[0], 0.0, hall[2] - bier[2]];
                let length = (toward[0] * toward[0] + toward[2] * toward[2])
                    .sqrt()
                    .max(1e-4);
                let aside = (k as f32 - 0.5) * 0.05;
                let at = [
                    bier[0] + toward[0] / length * 0.07 - toward[2] / length * aside,
                    bier[1],
                    bier[2] + toward[2] / length * 0.07 + toward[0] / length * aside,
                ];
                let errand = Errand::Stay {
                    at,
                    pose: Pose::Grieve,
                    facing: bier,
                };
                match plans.iter_mut().find(|plan| plan.id == id) {
                    Some(plan) => {
                        plan.errand = errand;
                        plan.act = Act::Plain;
                    }
                    None => plans.push(Plan {
                        id,
                        town,
                        kit: Kit::of(world, id),
                        errand,
                        act: Act::Plain,
                    }),
                }
            }
        }
    }
    plans
}

/// How many of a dead person's household stand by their bier.
pub const MOURNERS: usize = 2;

/// The day of someone who lives in a hamlet: it is spent there. They work the cleared land
/// beside it, fetch water from its well, gather at the well to talk, and rest, pray and read
/// at their own door.
pub fn hamlet_day(
    life: &strata_sim::campaign::Life,
    poorly: bool,
    id: usize,
    door: Point,
    well: Point,
) -> (Errand, Act) {
    let at_door = |pose| Errand::Stay {
        at: door,
        pose,
        facing: well,
    };
    if poorly {
        return (at_door(Pose::Ill), Act::Plain);
    }
    if life.hunger >= 40 {
        return (at_door(Pose::Grieve), Act::Plain);
    }
    let by_well = Errand::Stay {
        at: around(well, 0.075 + 0.02 * (id % 2) as f32, angle_of(id)),
        pose: Pose::Social,
        facing: well,
    };
    match life.activity {
        Activity::Work | Activity::Thrift => {
            let a = angle_of(id);
            (
                Errand::Rows {
                    centre: around(well, 0.4, a),
                    along: [-a.sin() * 0.09, 0.0, a.cos() * 0.09],
                },
                Act::Plain,
            )
        }
        Activity::Chore => (
            Errand::Shuttle {
                from: door,
                to: around(well, 0.06, angle_of(id)),
                pose: Pose::Walk,
            },
            Act::Fetch,
        ),
        Activity::Rest | Activity::Loaf => (at_door(Pose::Idle), Act::Sit),
        Activity::Pray => (at_door(Pose::Idle), Act::Kneel),
        Activity::Study | Activity::Learn => (at_door(Pose::Idle), Act::Read),
        Activity::Quarrel => (
            match by_well {
                Errand::Stay { at, facing, .. } => Errand::Stay {
                    at,
                    pose: Pose::Argue,
                    facing,
                },
                other => other,
            },
            Act::Plain,
        ),
        _ => (by_well, Act::Gather),
    }
}

/// Where the plaza's furniture stands round the hall (`dressing::plaza_of`): the well, the
/// bench and the market stall.
const WELL: f32 = 0.6;
const BENCH: f32 = 2.4;
const STALL: f32 = 3.9;
/// Where on the plaza the ring of dancers turns: clear of the well, the bench and the stall.
const DANCE: f32 = 5.4;

/// Gives an ordinary errand its company and its object: talkers and quarrellers stand in
/// pairs facing each other, buyers go to the stall, chores go to the well, children run,
/// the idle sit by the bench, and those with a trade work at it instead of in the fields.
pub fn enliven(
    errand: Errand,
    activity: Activity,
    kit: &Kit,
    id: usize,
    hall: Point,
    door: Point,
    forge: Option<(Point, Point)>,
) -> (Errand, Act) {
    let edge = crate::dressing::PLAZA_EDGE;
    let pose = match errand {
        Errand::Stay { pose, .. } => pose,
        _ => Pose::Idle,
    };
    match activity {
        // Joy is danced: everyone in high spirits joins one ring on the plaza, going the same
        // way round, each at their own place in it.
        Activity::Socialize | Activity::Help if pose == Pose::Celebrate => (
            Errand::Circle {
                centre: around(hall, PLAZA + 0.04, DANCE),
                radius: 0.075,
                pace: 0.7,
            },
            Act::Dance,
        ),
        Activity::Socialize | Activity::Help | Activity::Quarrel => {
            // Neighbours in the count stand as a pair: two steps apart, each facing the other.
            let angle = angle_of(id / 2 * 2);
            let centre = around(hall, PLAZA + 0.02, angle);
            let side = if id.is_multiple_of(2) { -0.032 } else { 0.032 };
            let along = [-angle.sin() * side, 0.0, angle.cos() * side];
            let at = [centre[0] + along[0], centre[1], centre[2] + along[2]];
            let partner = [centre[0] - along[0], centre[1], centre[2] - along[2]];
            let act = if activity == Activity::Quarrel {
                Act::Quarrel
            } else {
                Act::Converse
            };
            (
                Errand::Stay {
                    at,
                    pose,
                    facing: partner,
                },
                act,
            )
        }
        Activity::Spend => (
            Errand::Stay {
                at: around(hall, edge - 0.09, STALL + 0.12 * ((id % 3) as f32 - 1.0)),
                pose: Pose::Eat,
                facing: around(hall, edge, STALL),
            },
            Act::Buy,
        ),
        Activity::Chore => (
            Errand::Shuttle {
                from: door,
                to: around(hall, edge - 0.07, WELL),
                pose: Pose::Walk,
            },
            Act::Fetch,
        ),
        Activity::Play if kit.child => (
            Errand::Circle {
                centre: around(hall, PLAZA + 0.03, angle_of(id / 3 * 3)),
                radius: 0.05 + 0.012 * (id % 3) as f32,
                // At a run, one way round or the other.
                pace: if id.is_multiple_of(2) { 2.0 } else { -2.0 },
            },
            Act::Run,
        ),
        // Two fit on the bench, side by side; a third sits on the ground beside it.
        Activity::Loaf if id % 3 < 2 => {
            let seat = around(hall, edge, BENCH);
            let side = if id.is_multiple_of(3) { -0.022 } else { 0.022 };
            (
                Errand::Stay {
                    at: [
                        seat[0] - BENCH.sin() * side,
                        seat[1],
                        seat[2] + BENCH.cos() * side,
                    ],
                    pose: Pose::Idle,
                    facing: hall,
                },
                Act::Perch,
            )
        }
        Activity::Loaf => (
            Errand::Stay {
                at: around(hall, edge - 0.05, BENCH + 0.25),
                pose: Pose::Idle,
                facing: hall,
            },
            Act::Sit,
        ),
        Activity::Rest => (errand, Act::Sit),
        Activity::Pray => (errand, Act::Kneel),
        Activity::Study | Activity::Learn => (errand, Act::Read),
        Activity::Work | Activity::Thrift => match kit.trade {
            // A smith works at the forge when the town has a smithy, at home when it has not.
            Trade::Craft => {
                let (at, facing) = forge.unwrap_or((door, hall));
                (
                    Errand::Stay {
                        at,
                        pose: Pose::Idle,
                        facing,
                    },
                    Act::Craft,
                )
            }
            Trade::Medicine => (
                Errand::Stay {
                    at: door,
                    pose: Pose::Idle,
                    facing: hall,
                },
                Act::Craft,
            ),
            Trade::Commerce => (
                Errand::Stay {
                    at: around(hall, edge + 0.07, STALL),
                    pose: Pose::Idle,
                    facing: hall,
                },
                Act::Sell,
            ),
            Trade::Faith => (
                Errand::Stay {
                    at: around(hall, PLAZA, angle_of(id)),
                    pose: Pose::Idle,
                    facing: around(hall, edge, angle_of(id)),
                },
                Act::Preach,
            ),
            // A labourer keeps to the fields; the callings have gone to their own (`posted`).
            _ => (errand, Act::Plain),
        },
        _ => (errand, Act::Plain),
    }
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
            Errand::Walks { at, heading } => Moment {
                at,
                pose: Pose::Walk,
                frame: walk,
                heading,
            },
            Errand::Goes { at, heading, pose } => Moment {
                at,
                pose,
                frame: walk,
                heading,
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
            Errand::Circle {
                centre,
                radius,
                pace,
            } => {
                let turn = pace.signum();
                let angle = seconds * PACE * pace / radius.max(0.01);
                Moment {
                    at: around(centre, radius, angle),
                    pose: Pose::Walk,
                    frame: ((seconds * WALK_DRAWINGS * pace.abs()).floor() as usize + self.id) % 4,
                    heading: [-angle.sin() * turn, 0.0, angle.cos() * turn],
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
    land: Option<&Terrain>,
) -> ReliefMesh {
    let mut b = Builder::new(palette);
    let land = land.map(|terrain| (terrain, crate::ground::Shape::of(terrain)));
    for plan in plans {
        let mut moment = plan.at(seconds);
        // Their path is planned tile to tile; their feet follow the land between.
        let on_the_road = matches!(plan.errand, Errand::Walks { .. });
        if let Some((terrain, shape)) = land.as_ref().filter(|_| !on_the_road) {
            moment.at = shape.stand(terrain, moment.at);
        }
        let height = plan.kit.height();
        let pixels = eye.pixels(moment.at, height);
        if pixels < MIN_PIXELS {
            continue;
        }
        let colors = Colors::of(&plan.kit, palette);
        if pixels >= FIGURE_PIXELS {
            let field = matches!(plan.errand, Errand::Rows { .. });
            // The kit's figure, with their own skin, hair and dye, dressed by trade and task
            // and posed by what the simulation says they are doing.
            let pose = match moment.pose {
                // Each illness has its own way of sitting on a doorstep.
                Pose::Ill => gestures::ill_with(beat(seconds, plan.id, 3.0), plan.kit.ill),
                // At their own trade, with its tool and at its pace.
                Pose::Idle if plan.act == Act::Craft => {
                    let labor = labors::labor(plan.kit.trade, plan.kit.era);
                    labor.pose(beat(seconds, plan.id, labor.rate()))
                }
                _ => villager_pose(&moment, field, seconds, plan.id, plan.act),
            };
            let mut part = Builder::new(palette);
            let mut who = plan.kit.villager(field);
            who.holds = match plan.act {
                Act::Fetch => cast::Hold::Bucket,
                // The load itself hangs beside them (`carried.rs`): their hands are free of tools.
                Act::Bears(_) => cast::Hold::Nothing,
                Act::Run | Act::Buy | Act::Dance => cast::Hold::Nothing,
                _ => cast::Hold::Own,
            };
            cast::villager(&mut part, &who, pose);
            kit::place(&mut b.mesh, &part.mesh, moment.at, yaw_of(moment.heading));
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

/// How far a person's chest rises as they breathe, in figure units: a slow rise and fall in held
/// drawings, each person at their own point in the breath.
pub fn breath(seconds: f32, id: usize) -> f32 {
    let beat = ((stepped(seconds) * 1.5) as usize + id * 3) % 6;
    [0.0, 0.07, 0.14, 0.14, 0.07, 0.0][beat]
}

/// Whether someone in conversation is making a point with their hand right now: about a third
/// of the time, in spells of a second or so.
pub fn talking(seconds: f32, id: usize) -> bool {
    ((stepped(seconds) * 0.8) as usize + id * 7).is_multiple_of(3)
}

/// Whose turn it is in a pair: the two of a pair never speak at once, and they change over
/// every second or so.
pub fn speaking(seconds: f32, id: usize) -> bool {
    ((stepped(seconds) * 0.9) as usize + id / 2).is_multiple_of(2) == id.is_multiple_of(2)
}

/// The drawing of a gesture's loop that person `id` is on, `rate` drawings a second: each at
/// their own point of it, so a crowd never moves as one.
fn beat(seconds: f32, id: usize, rate: f32) -> u32 {
    ((stepped(seconds) * rate) as usize + id * 5) as u32 % motion::STEPS
}

/// Where a person with nothing in hand looks, in radians: ahead most of the time, and now and
/// then to one side for a second or two, at whoever goes by.
fn glance(seconds: f32, id: usize) -> f32 {
    [0.0, 0.0, 0.4, 0.4, 0.0, 0.0, 0.0, -0.45, 0.0]
        [((stepped(seconds) * 0.8) as usize + id * 4) % 9]
}

/// Whether the eyes are shut in this drawing: a blink of a twelfth of a second every four or so.
fn blink(seconds: f32, id: usize) -> bool {
    ((stepped(seconds) * STEPS) as usize + id * 17).is_multiple_of(47)
}

/// The kit pose of a moment. A walker strides on the walk's four drawings; someone standing in
/// their field works their hoe, in held drawings, each person out of step with the next; and
/// what the simulation says a person is going through has its own pose.
pub fn villager_pose(
    moment: &Moment,
    field: bool,
    seconds: f32,
    id: usize,
    act: Act,
) -> cast::Pose {
    // The far drawings have four frames of walk; a figure seen close takes eight steps to the
    // same cycle, in time with them, so its legs swing instead of switching.
    let eighth = (stepped(seconds) * WALK_DRAWINGS * 2.0).floor() as usize % 2;
    let turn = (moment.frame % 4) as f32 / 4.0 + eighth as f32 / 8.0 + 0.25;
    let walking = cast::Pose::walking(turn);
    let stride = walking.stride;
    let still = !matches!(moment.pose, Pose::Walk | Pose::Carry);
    let breathing = cast::Pose {
        bob: breath(seconds, id),
        look: glance(seconds, id),
        shut: blink(seconds, id),
        ..cast::Pose::REST
    };
    // The hand that speaks marks the words, and the head goes with it.
    let word = [0.0, 0.6, 0.2, 1.0, 0.4, 0.0][beat(seconds, id, 5.0) as usize / 2];
    let speech = cast::Pose {
        arms: cast::Arms::Gesture,
        swing: word,
        nod: 0.1 * word,
        turn: 0.08,
        look: 0.0,
        ..breathing
    };
    // What they are doing, where the activity has a gesture of its own.
    match act {
        Act::Converse if still && moment.pose != Pose::Celebrate => {
            return if speaking(seconds, id) {
                speech
            } else {
                // The listener nods.
                cast::Pose {
                    nod: 0.16 * ((stepped(seconds) * 3.0) as usize % 2) as f32,
                    look: 0.0,
                    ..breathing
                }
            };
        }
        Act::Quarrel if still => {
            return if speaking(seconds * 1.6, id) {
                gestures::arguing(beat(seconds, id, 9.0))
            } else {
                // The other draws back and spreads a hand: what are you telling me.
                cast::Pose {
                    bow: -0.1,
                    ..speech
                }
            };
        }
        Act::Buy if still => {
            // The coin out, then a bite of what it bought.
            let eating = ((stepped(seconds) * 0.5) as usize + id).is_multiple_of(3);
            return if eating {
                gestures::eating(beat(seconds, id, 5.0))
            } else {
                gestures::buying(beat(seconds, id, 5.0))
            };
        }
        Act::Sell if still => {
            return if talking(seconds, id) {
                cast::Pose {
                    arms: cast::Arms::Offer,
                    bow: 0.12,
                    ..breathing
                }
            } else {
                speech
            };
        }
        Act::Dance if !still => {
            // A skipping step, arms up, and a turn of the body on the beat.
            return cast::Pose {
                stride: stride * 0.6,
                bob: if stride == 0.0 { 0.6 } else { 0.1 },
                arms: cast::Arms::BothUp,
                // The arms and the shoulders go from side to side with the feet.
                swing: 0.35 * stride.abs(),
                turn: 0.3 * stride,
                nod: -0.1,
                ..cast::Pose::REST
            };
        }
        Act::Gather if still => {
            return if talking(seconds, id) {
                speech
            } else {
                breathing
            };
        }
        Act::Run if !still => {
            return cast::Pose {
                stride,
                bob: if stride == 0.0 { 0.7 } else { 0.15 },
                // Running, the body goes ahead of the feet.
                bow: 0.24,
                nod: -0.12,
                turn: 0.2 * stride,
                ..cast::Pose::REST
            };
        }
        Act::Kneel if still => {
            return gestures::praying(beat(seconds, id, 2.0));
        }
        Act::Read if still => {
            return gestures::reading(beat(seconds, id, 2.0));
        }
        Act::Perch if still => {
            return cast::Pose {
                perch: true,
                bob: 1.0 + breath(seconds, id),
                ..breathing
            };
        }
        Act::Sit if still && moment.pose == Pose::Idle => {
            return gestures::resting(beat(seconds, id, 1.5));
        }
        Act::Craft if still => {
            let step = (stepped(seconds) * STEPS) as usize + id * 5;
            return cast::Pose::at(6 + (step % 6) as u32, true);
        }
        Act::Preach if still => {
            return if talking(seconds, id) {
                cast::Pose {
                    arms: cast::Arms::BothUp,
                    swing: 0.5 * word,
                    nod: -0.2,
                    ..breathing
                }
            } else {
                speech
            };
        }
        _ => {}
    }
    match moment.pose {
        Pose::Walk => cast::Pose {
            shut: blink(seconds, id),
            ..walking
        },
        // What is held in the hand brings no sack on the back.
        Pose::Carry if matches!(act, Act::Bears(_)) => cast::Pose {
            shut: blink(seconds, id),
            ..walking
        },
        Pose::Carry => gestures::laden(walking),
        Pose::Idle if field => {
            let step = (stepped(seconds) * STEPS) as usize + id * 5;
            cast::Pose::at(6 + (step % 6) as u32, true)
        }
        // Nobody stands like a statue: a person at rest breathes, blinks and looks about, and
        // one in conversation speaks with a hand, every so often and never in time with their
        // neighbour.
        Pose::Idle => breathing,
        Pose::Social if talking(seconds, id) => speech,
        Pose::Social => breathing,
        Pose::Argue => gestures::arguing(beat(seconds, id, 9.0)),
        Pose::Celebrate => gestures::celebrating(beat(seconds, id, 12.0)),
        Pose::Grieve => gestures::grieving(beat(seconds, id, 4.0)),
        Pose::Eat => gestures::eating(beat(seconds, id, 5.0)),
        Pose::Ill => gestures::ailing(beat(seconds, id, 3.0)),
        Pose::Sleep => gestures::asleep(beat(seconds, id, 3.0)),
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
    /// The plans of the day as they were before anybody had an hour: one errand each, for the
    /// towns seen from afar.
    base: Vec<Plan>,
    /// The living day of the towns near the camera, by town (`living`): the plan of the day
    /// the game has just lived, where its places stand and who is shown. Read-only for whoever
    /// draws the places and answers a click.
    pub lived: BTreeMap<usize, living::Lived>,
    /// When the living days were last planned, in seconds of the app, and for how many shown.
    planned: Option<(f32, usize)>,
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
            base: Vec::new(),
            lived: BTreeMap::new(),
            planned: None,
            made_for: None,
            drawn_at: None,
        }
    }

    /// Drop the places and plans of the last world, so a new one is read from scratch.
    pub fn forget(&mut self) {
        self.places = Places::default();
        self.plans.clear();
        self.base.clear();
        self.lived.clear();
        self.planned = None;
        self.made_for = None;
        self.drawn_at = None;
    }
}

/// From how many people shown a town a town lives its day by the hour, how many towns at once,
/// and how many of one are shown from close by.
const LIVED_FROM: usize = 18;
const LIVED_TOWNS: usize = 2;
const LIVED_CLOSE: usize = 40;
/// How long one day is watched at the faster speeds before a later one is taken, in seconds.
const GLIMPSE: f32 = 20.0;
/// The minute people are seen at where nothing keeps the hour.
const NOON: f32 = 600.0;

/// `STRATA_UN_RECADO=1` leaves every town with one errand a person, as before the living day:
/// for measuring what the day costs (`examples/medir.rs`).
fn one_errand() -> bool {
    static OFF: OnceLock<bool> = OnceLock::new();
    *OFF.get_or_init(|| std::env::var_os("STRATA_UN_RECADO").is_some())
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
    clock: Option<Res<crate::sim::SimClock>>,
    journeys: Option<Res<crate::journeys::Journeys>>,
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
    let seconds = time.elapsed_secs();
    if folk.made_for != Some(key) {
        if folk.made_for.is_none_or(|(_, before, _)| before != *shown) {
            folk.places = Places::of(campaign.terrain(), &shown.climate, &shown.houses).with_yards(
                campaign.terrain(),
                &shown.climate,
                &shown.houses,
                &crate::yard::Yards::of(world),
            );
            folk.lived.clear();
        }
        folk.base = plans(world, &folk.places, per_town);
        if let Some(journeys) = &journeys {
            folk.base.retain(|plan| !journeys.is_away(plan.id));
        }
        folk.made_for = Some(key);
        folk.drawn_at = None;
    }
    // The towns under the eye live their day by the hour; the rest keep one errand each.
    let gaze = crate::library::Gaze::of(orbit);
    let near: Vec<usize> = (0..world.town_count())
        .filter(|_| per_town >= LIVED_FROM && !one_errand())
        .filter(|&town| folk.places.hall[town].is_some_and(|hall| gaze.holds(hall)))
        .take(LIVED_TOWNS)
        .collect();
    folk.lived.retain(|town, _| near.contains(town));
    let living = clock.as_deref().is_some_and(|clock| clock.living());
    let missing = near.iter().any(|town| !folk.lived.contains_key(town));
    let stale = near.iter().any(|town| {
        let lived = folk.lived.get(town);
        lived.is_none_or(|lived| lived.plan.day != campaign.day())
    });
    // At the faster speeds days go by many a second and each plan would last a blink: one day
    // is held for a while and lived at the sky's hour, then a later one is taken. A glimpse.
    let due = living
        || missing
        || folk
            .planned
            .is_none_or(|(at, shown)| seconds - at >= GLIMPSE || seconds < at || shown != per_town);
    if stale && due {
        let yards = crate::yard::Yards::of(world);
        let land = (campaign.terrain(), &shown.climate, &shown.houses);
        let limit = if per_town >= 32 {
            LIVED_CLOSE
        } else {
            per_town
        };
        for &town in &near {
            match living::Lived::of(world, &folk.places, land, &yards, town, limit) {
                Some(lived) => folk.lived.insert(town, lived),
                None => folk.lived.remove(&town),
            };
        }
        folk.planned = Some((seconds, per_town));
        folk.drawn_at = None;
        if std::env::var_os("STRATA_DIA").is_some() {
            let minute = clock.as_deref().map_or(NOON, |clock| clock.hour * 60.0);
            for lived in folk.lived.values() {
                println!("{}", lived.told(world, minute));
            }
        }
    }
    let step = (seconds * STEPS).floor() as i64;
    let p = eye.position;
    let at = [p[0], p[1], p[2], orbit.yaw].map(|v| (v * 200.0).round() as i32);
    if folk.drawn_at == Some((step, at)) {
        return;
    }
    folk.drawn_at = Some((step, at));
    let minute = clock.as_deref().map_or(NOON, |clock| clock.hour * 60.0);
    let lived = &folk.lived;
    folk.plans.clear();
    folk.plans.extend(
        folk.base
            .iter()
            .filter(|plan| !lived.contains_key(&plan.town))
            .copied(),
    );
    for lived in lived.values() {
        let away = |id| {
            journeys
                .as_ref()
                .is_some_and(|journeys| journeys.is_away(id))
        };
        folk.plans
            .extend(lived.plans(minute).filter(|plan| !away(plan.id)));
    }
    // Those on the road go after those in town, where they are at this moment.
    if let Some(journeys) = &journeys {
        let now = crate::journeys::moment(campaign.day(), clock.as_deref());
        let walkers = journeys.walkers(campaign.terrain(), now);
        folk.plans.extend(walkers);
    }
    let data = crowd_mesh(
        &folk.plans,
        seconds,
        &eye,
        &folk.drawings,
        &paints.0,
        sim.world().campaign().map(|campaign| campaign.terrain()),
    );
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
    let empty = crowd_mesh(&[], 0.0, &Eye::default(), &Drawings::empty(), palette, None);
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
    use crate::kit::forms::AGRARIAN;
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
                    age: 30,
                    wounded: false,
                    ill: None,
                    era: AGRARIAN,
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
                        age: 30,
                        wounded: false,
                        ill: None,
                        era: AGRARIAN,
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
            assert_eq!(u32::from(kit.age), age.min(120));
            assert!(kit.height() <= HEIGHT + 1e-6 && kit.height() >= HEIGHT * 0.44);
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
            if plan.kit.poorly() {
                assert!(matches!(
                    plan.errand,
                    Errand::Stay {
                        pose: Pose::Ill,
                        ..
                    }
                ));
            }
            if matches!(life.activity, Activity::Work | Activity::Thrift)
                && !plan.kit.poorly()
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
        let near = crowd_mesh(&one, 0.0, &eye_at(0.4), &drawings, &palette, None);
        let mid = crowd_mesh(&one, 0.0, &eye_at(2.0), &drawings, &palette, None);
        let far = crowd_mesh(&one, 0.0, &eye_at(400.0), &drawings, &palette, None);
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
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::None,
        };
        let top = |pose: Pose| {
            let moment = Moment {
                at: [0.0; 3],
                pose,
                frame: 1,
                heading: [1.0, 0.0, 0.0],
            };
            let mut b = Builder::new(&palette);
            cast::villager(
                &mut b,
                &kit.villager(false),
                villager_pose(&moment, false, 0.0, 1, Act::Plain),
            );
            // Whatever the pose, the figure is whole: every triangle faces out of its normal.
            for tri in b.mesh.indices.chunks(3) {
                let [p, q, r] = [0, 1, 2].map(|i| b.mesh.positions[tri[i] as usize]);
                let facing = scenery::cross(scenery::sub(q, p), scenery::sub(r, p));
                let normal = b.mesh.normals[tri[0] as usize];
                assert!(
                    scenery::dot(facing, normal) > 0.0,
                    "{pose:?} has a face inside out"
                );
            }
            let low = b
                .mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::MAX, f32::min);
            assert!(low > -0.002, "{pose:?} sinks to {low}");
            b.mesh
                .positions
                .iter()
                .map(|p| p[1])
                .fold(f32::MIN, f32::max)
        };
        let standing = top(Pose::Walk);
        assert!((standing - HEIGHT).abs() < HEIGHT * 0.12, "{standing}");
        assert!(top(Pose::Ill) < standing * 0.75);
        // Lying down, the kit's figure is as thick as its head, about a third of its height.
        assert!(top(Pose::Sleep) < standing * 0.4);
        assert!(top(Pose::Sleep) < top(Pose::Ill));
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
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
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
        let child = Kit {
            child: true,
            age: 8,
            ..kit
        };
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
        // A ladder that is not there dresses nobody.
        assert_eq!(Trade::of_track("Pesca"), Trade::Fish);
        assert_eq!(Trade::of_track("Alquimia"), Trade::None);
    }

    /// Whoever lives off the land is on it, and nobody at work stands in the water or on the hall.
    #[test]
    fn the_callings_go_to_their_own_places() {
        let world = World::new_seeded_campaign(
            42,
            1_100,
            Difficulty::Gentle,
            CampaignOptions {
                land: true,
                offices: true,
                ..CampaignOptions::GAME
            },
        );
        let terrain = world.campaign().unwrap().terrain();
        let climate = Climate::of(&world);
        let mut shores = 0;
        for town in 0..world.town_count() {
            let country = Country::of(terrain, &climate, town);
            let hall = scenery::tile_point(terrain, terrain.towns[town].tile);
            let places = [country.shore, country.woods, country.rock, country.grass];
            shores += usize::from(country.shore.is_some());
            for (at, facing) in places.into_iter().flatten() {
                assert!((at[0] - facing[0]).hypot(at[2] - facing[2]) > 0.05);
                assert!((at[0] - hall[0]).hypot(at[2] - hall[2]) > PLAZA);
            }
            let door = around(hall, 0.35, 1.0);
            let home = Errand::Stay {
                at: door,
                pose: Pose::Idle,
                facing: hall,
            };
            for trade in Trade::ALL
                .into_iter()
                .filter(|t| t.is_calling() && *t != Trade::Farm)
            {
                let (errand, _) = posted(home, trade, 7, hall, door, &country);
                let on_the_land = matches!(
                    trade,
                    Trade::Herd | Trade::Fish | Trade::Forest | Trade::Mine | Trade::Sailor
                );
                assert!(errand != home || on_the_land, "{trade:?} stays at the door");
            }
        }
        assert!(shores > 0);
    }

    #[test]
    fn the_kit_poses_walkers_field_hands_and_everything_the_simulation_asks_for() {
        let moment = |pose, frame| Moment {
            at: [0.0; 3],
            pose,
            frame,
            heading: [0.0, 0.0, 1.0],
        };
        let pose =
            |p, field, seconds, id| villager_pose(&moment(p, 0), field, seconds, id, Act::Plain);
        // The walk's four drawings: a stride, passing, the other stride, passing.
        let strides: Vec<f32> = (0..4)
            .map(|frame| {
                villager_pose(&moment(Pose::Walk, frame), false, 0.0, 1, Act::Plain).stride
            })
            .collect();
        assert_eq!(strides, [1.0, 0.0, -1.0, 0.0]);
        // At rest a person only breathes: feet together, arms down, the chest rising and falling.
        let breaths: Vec<f32> = (0..60)
            .map(|k| pose(Pose::Idle, false, k as f32 * 0.1, 1).bob)
            .collect();
        assert!(breaths.iter().all(|&bob| (0.0..=0.14).contains(&bob)));
        assert!(breaths.contains(&0.0) && breaths.iter().any(|&bob| bob > 0.1));
        for k in 0..60 {
            let resting = pose(Pose::Idle, false, k as f32 * 0.1, 1);
            assert_eq!((resting.stride, resting.arms), (0.0, cast::Arms::Swing));
        }
        // Two people side by side do not breathe as one.
        assert!((0..60).any(|k| breath(k as f32 * 0.1, 1) != breath(k as f32 * 0.1, 2)));
        // In conversation the hand comes out now and then, not always and not never.
        let gestures = (0..120)
            .filter(|&k| pose(Pose::Social, false, k as f32 * 0.25, 1).arms == cast::Arms::Gesture)
            .count();
        assert!(gestures > 15 && gestures < 80, "{gestures} of 120");
        // Standing in the field, the hoe goes up and comes down over time, in held drawings.
        let swings: Vec<f32> = (0..12)
            .map(|k| pose(Pose::Idle, true, k as f32 / STEPS, 1).swing)
            .collect();
        assert!(
            swings.iter().any(|&s| s > 0.5) && swings.iter().any(|&s| s < -0.5),
            "{swings:?}"
        );
        assert_eq!(
            pose(Pose::Idle, true, 0.51, 1),
            pose(Pose::Idle, true, 0.53, 1),
            "a drawing is held for a twelfth of a second"
        );
        // Two neighbours do not swing together.
        assert_ne!(
            pose(Pose::Idle, true, 0.0, 1),
            pose(Pose::Idle, true, 0.0, 2)
        );
        // What the simulation says a person is going through has its own pose.
        assert!(pose(Pose::Carry, false, 0.0, 1).load);
        assert!(pose(Pose::Ill, false, 0.0, 1).sit);
        assert!(pose(Pose::Sleep, false, 0.0, 1).lie);
        assert_eq!(pose(Pose::Argue, false, 0.0, 1).arms, cast::Arms::RightUp);
        assert_eq!(
            pose(Pose::Celebrate, false, 0.0, 1).arms,
            cast::Arms::BothUp
        );
        assert_eq!(pose(Pose::Grieve, false, 0.0, 1).arms, cast::Arms::Face);
        assert_eq!(pose(Pose::Eat, false, 0.0, 1).arms, cast::Arms::Mouth);
        // Every pose of the crowd draws something different from a person at rest.
        let palette = Palette::load().unwrap();
        let kit = Kit {
            skin: 0,
            hair: 0,
            cloth: 0,
            female: true,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::Craft,
        };
        let draw = |p: cast::Pose| {
            let mut b = Builder::new(&palette);
            cast::villager(&mut b, &kit.villager(false), p);
            b.mesh
        };
        let rest = draw(cast::Pose::REST);
        for p in [
            Pose::Walk,
            Pose::Carry,
            Pose::Sleep,
            Pose::Ill,
            Pose::Argue,
            Pose::Celebrate,
            Pose::Eat,
            Pose::Grieve,
        ] {
            assert_ne!(
                draw(pose(p, false, 0.0, 1)),
                rest,
                "{p:?} looks like standing still"
            );
        }
        // A smith who argues raises the hammer; one who sits has put it down.
        let seated = draw(pose(Pose::Ill, false, 0.0, 1));
        let plain = Kit {
            trade: Trade::None,
            ..kit
        };
        let mut b = Builder::new(&palette);
        cast::villager(
            &mut b,
            &plain.villager(false),
            pose(Pose::Ill, false, 0.0, 1),
        );
        assert!(seated.positions.len() < rest.positions.len() + 40);
        assert!(
            b.mesh.positions.len() < seated.positions.len(),
            "the apron stays, the hammer goes"
        );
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

    #[test]
    fn a_body_changes_with_the_years() {
        let heights: Vec<u8> = (0..=18).map(stature).collect();
        assert!(
            heights.windows(2).all(|pair| pair[0] < pair[1]),
            "{heights:?}"
        );
        assert_eq!((stature(18), stature(40)), (100, 100));
        // A toddler reaches an adult's hip, a twelve-year-old their shoulder.
        assert!((40..=50).contains(&stature(0)));
        assert!((78..=86).contains(&stature(12)));
        assert!(stature(80) < 100 && stature(80) >= 94);
        assert_eq!(stature(95), stature(120));
        let palette = Palette::load().unwrap();
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::None,
        };
        let build = |kit: &Kit| {
            let mut b = scenery::Builder::new(&palette);
            cast::villager(&mut b, &kit.villager(false), cast::Pose::REST);
            b.mesh
        };
        let at = |age: u8| Kit {
            child: age < 13,
            age,
            ..kit
        };
        let size = |kit: &Kit| {
            let (low, high) = kit::bounds(&build(kit));
            (high[1], high[0] - low[0], high[2])
        };
        let (grown, wide, _) = size(&kit);
        // Taller every few years until grown, and never sunk into the ground.
        let mut last = 0.0;
        for age in [1, 5, 9, 13, 17] {
            let (tall, _, _) = size(&at(age));
            assert!(tall > last && tall < grown, "age {age}: {tall}");
            last = tall;
            assert!(kit::bounds(&build(&at(age))).0[1] > -0.002);
        }
        // A child's head is big for its body: a child is taller against an adult than its
        // legs alone would make it.
        let (child, _, _) = size(&at(6));
        assert!(child / grown > f32::from(stature(6)) / 100.0 + 0.01);
        // The middle years are broader than youth, and reach farther forward at the belly.
        let (_, middle, _) = size(&at(55));
        let (_, _, flat) = size(&kit);
        assert!(middle > wide * 1.03, "{middle} against {wide}");
        assert!(build(&at(55)).positions.len() > build(&kit).positions.len());
        let (_, lanky, _) = size(&at(15));
        assert!(lanky / f32::from(stature(15)) < wide / 100.0);
        // The old stoop: lower than their stature alone, the head carried forward, on a stick.
        let old = at(80);
        let (bent, _, forward) = size(&old);
        assert!(bent < grown * f32::from(stature(80)) / 100.0);
        assert!(forward > flat);
        assert!(kit::bounds(&build(&old)).0[1] > -0.002, "the stick sinks");
        assert!(build(&old).positions.len() != build(&at(60)).positions.len());
        // Old men are bald on top: less is drawn than for an old woman's head of hair.
        let woman = Kit {
            female: true,
            ..at(64)
        };
        assert!(build(&at(64)).positions.len() < build(&woman).positions.len());
        // A wound shows.
        let hurt = Kit {
            wounded: true,
            ill: None,
            ..kit
        };
        assert!(build(&hurt).positions.len() > build(&kit).positions.len());
        assert_eq!(size(&hurt).0, grown);
    }

    #[test]
    fn people_are_seen_at_what_they_do_and_with_whom() {
        let hall = [10.0, 0.5, 20.0];
        let door = [10.4, 0.5, 20.3];
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::None,
        };
        let stay = |pose| Errand::Stay {
            at: door,
            pose,
            facing: hall,
        };
        let from_hall = |p: Point| (p[0] - hall[0]).hypot(p[2] - hall[2]);
        // Two neighbours in the count talk as a pair: apart, facing each other, on the plaza.
        let pair: Vec<(Errand, Act)> = [8, 9]
            .into_iter()
            .map(|id| {
                enliven(
                    stay(Pose::Social),
                    Activity::Socialize,
                    &kit,
                    id,
                    hall,
                    door,
                    None,
                )
            })
            .collect();
        let (
            Errand::Stay {
                at: a, facing: fa, ..
            },
            Errand::Stay {
                at: b, facing: fb, ..
            },
        ) = (pair[0].0, pair[1].0)
        else {
            panic!("talkers stand");
        };
        assert_eq!((pair[0].1, pair[1].1), (Act::Converse, Act::Converse));
        assert!(a != b && (a[0] - b[0]).hypot(a[2] - b[2]) < 0.1);
        assert_eq!((fa, fb), (b, a), "each faces the other");
        assert!(from_hall(a) < crate::dressing::PLAZA_EDGE);
        // They take turns: never both speaking, and the turn passes.
        let mut turns = std::collections::BTreeSet::new();
        for k in 0..60 {
            let t = k as f32 * 0.25;
            assert_ne!(speaking(t, 8), speaking(t, 9));
            turns.insert(speaking(t, 8));
        }
        assert_eq!(turns.len(), 2);
        let quarrel = enliven(
            stay(Pose::Argue),
            Activity::Quarrel,
            &kit,
            8,
            hall,
            door,
            None,
        );
        assert_eq!(quarrel.1, Act::Quarrel);
        // Buyers go to the stall, chores to the well, the idle to the bench.
        let (buy, act) = enliven(stay(Pose::Eat), Activity::Spend, &kit, 5, hall, door, None);
        let Errand::Stay { at, facing, .. } = buy else {
            panic!("a buyer stands");
        };
        assert_eq!(act, Act::Buy);
        assert!(
            from_hall(facing) > from_hall(at),
            "the buyer faces out, at the stall"
        );
        let (chore, act) = enliven(stay(Pose::Walk), Activity::Chore, &kit, 5, hall, door, None);
        assert_eq!(act, Act::Fetch);
        let Errand::Shuttle { from, to, .. } = chore else {
            panic!("a chore walks");
        };
        assert_eq!(from, door);
        assert!(from_hall(to) < crate::dressing::PLAZA_EDGE);
        // Two sit on the bench, side by side and apart; the third sits on the ground by it.
        let seats: Vec<(Errand, Act)> = [3, 4, 5]
            .into_iter()
            .map(|id| enliven(stay(Pose::Idle), Activity::Loaf, &kit, id, hall, door, None))
            .collect();
        assert_eq!(
            [seats[0].1, seats[1].1, seats[2].1],
            [Act::Perch, Act::Perch, Act::Sit]
        );
        let (Errand::Stay { at: left, .. }, Errand::Stay { at: right, .. }) =
            (seats[0].0, seats[1].0)
        else {
            panic!("sitters stay");
        };
        let apart = (left[0] - right[0]).hypot(left[2] - right[2]);
        assert!(
            apart > 0.03 && apart < 0.085,
            "two on a bench {apart} apart"
        );
        for seat in [left, right] {
            assert!((from_hall(seat) - crate::dressing::PLAZA_EDGE).abs() < 0.01);
        }
        // A smith works at the forge when the town has a smithy, facing the fire.
        let forge = ([11.0, 0.5, 21.0], [11.0, 0.5, 20.9]);
        let smith = Kit {
            trade: Trade::Craft,
            ..kit
        };
        let (at_forge, act) = enliven(
            stay(Pose::Idle),
            Activity::Work,
            &smith,
            4,
            hall,
            door,
            Some(forge),
        );
        assert_eq!(act, Act::Craft);
        assert_eq!(
            at_forge,
            Errand::Stay {
                at: forge.0,
                pose: Pose::Idle,
                facing: forge.1
            }
        );
        // A child at play runs round; a grown one does not.
        let child = Kit {
            child: true,
            age: 8,
            ..kit
        };
        let (play, act) = enliven(
            stay(Pose::Walk),
            Activity::Play,
            &child,
            6,
            hall,
            door,
            None,
        );
        assert_eq!(act, Act::Run);
        assert!(matches!(play, Errand::Circle { .. }));
        assert_eq!(
            enliven(stay(Pose::Walk), Activity::Play, &kit, 6, hall, door, None).1,
            Act::Plain
        );
        let running = Plan {
            id: 6,
            town: 0,
            kit: child,
            errand: play,
            act,
        };
        let Errand::Circle { centre, radius, .. } = play else {
            unreachable!();
        };
        let (first, later) = (running.at(0.0), running.at(1.0));
        for moment in [first, later] {
            let away = (moment.at[0] - centre[0]).hypot(moment.at[2] - centre[2]);
            assert!((away - radius).abs() < 1e-4);
            assert_eq!(moment.pose, Pose::Walk);
        }
        assert_ne!(first.at, later.at);
        // Those with a trade work at it; a labourer keeps to the fields.
        let rows = Errand::Rows {
            centre: door,
            along: [0.1, 0.0, 0.0],
        };
        for (trade, expected) in [
            (Trade::Craft, Act::Craft),
            (Trade::Medicine, Act::Craft),
            (Trade::Commerce, Act::Sell),
            (Trade::Faith, Act::Preach),
        ] {
            let (errand, act) = enliven(
                rows,
                Activity::Work,
                &Kit { trade, ..kit },
                4,
                hall,
                door,
                None,
            );
            assert_eq!(act, expected);
            assert!(matches!(errand, Errand::Stay { .. }));
        }
        assert_eq!(
            enliven(rows, Activity::Work, &kit, 4, hall, door, None),
            (rows, Act::Plain)
        );
        // Each act has its own drawing, and none sinks into the ground.
        let palette = Palette::load().unwrap();
        let standing = Moment {
            at: door,
            pose: Pose::Idle,
            frame: 0,
            heading: [0.0, 0.0, 1.0],
        };
        let draw = |act: Act, seconds: f32| {
            let mut b = scenery::Builder::new(&palette);
            let pose = villager_pose(&standing, false, seconds, 3, act);
            let mut who = Kit {
                trade: Trade::Craft,
                ..kit
            }
            .villager(false);
            if act == Act::Fetch {
                who.holds = cast::Hold::Bucket;
            }
            cast::villager(&mut b, &who, pose);
            b.mesh
        };
        let plain = draw(Act::Plain, 0.0);
        let top = |mesh: &crate::relief::ReliefMesh| kit::bounds(mesh).1[1];
        for act in [
            Act::Kneel,
            Act::Read,
            Act::Sit,
            Act::Perch,
            Act::Buy,
            Act::Sell,
            Act::Preach,
            Act::Fetch,
        ] {
            let mesh = draw(act, 0.0);
            assert_ne!(mesh, plain, "{act:?} looks like standing");
            assert!(kit::bounds(&mesh).0[1] > -0.002, "{act:?} sinks");
        }
        // Kneeling and sitting are lower than standing, and kneeling higher than sitting.
        let (kneel, sit) = (top(&draw(Act::Kneel, 0.0)), top(&draw(Act::Sit, 0.0)));
        assert!(kneel < top(&plain) && sit < kneel);
        // On the bench a person sits higher than on the ground, about as tall as standing.
        let perched = top(&draw(Act::Perch, 0.0));
        assert!(perched > kneel && perched < top(&plain) * 1.15);
        // Working, the tool goes up and comes down; speaking, the arms move.
        let frames: std::collections::BTreeSet<u32> = (0..12)
            .map(|k| (top(&draw(Act::Craft, k as f32 / 12.0)) * 1e5) as u32)
            .collect();
        assert!(frames.len() > 1, "the smith does not move");
        assert_ne!(draw(Act::Preach, 0.0), draw(Act::Preach, 1.3));
        // Walking, an act does not freeze the legs.
        let walking = Moment {
            pose: Pose::Walk,
            frame: 0,
            ..standing
        };
        assert_eq!(
            villager_pose(&walking, false, 0.0, 3, Act::Kneel).stride,
            1.0
        );
        assert!(villager_pose(&walking, false, 0.0, 3, Act::Run).bob > 0.0);
    }

    #[test]
    fn joy_is_danced_in_one_ring_and_hamlet_folk_live_at_their_hamlet() {
        let hall = [10.0, 0.5, 20.0];
        let door = [10.4, 0.5, 20.3];
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::None,
        };
        let merry = Errand::Stay {
            at: door,
            pose: Pose::Celebrate,
            facing: hall,
        };
        // Everyone in high spirits joins the same ring, going the same way round.
        let ring: Vec<(Errand, Act)> = [3, 4, 9]
            .into_iter()
            .map(|id| enliven(merry, Activity::Socialize, &kit, id, hall, door, None))
            .collect();
        assert!(ring
            .iter()
            .all(|(errand, act)| *errand == ring[0].0 && *act == Act::Dance));
        let Errand::Circle {
            centre,
            radius,
            pace,
        } = ring[0].0
        else {
            panic!("dancers go round");
        };
        assert!(pace > 0.0 && pace < 1.0, "a dance is slower than a walk");
        let away = (centre[0] - hall[0]).hypot(centre[2] - hall[2]);
        assert!(
            away + radius < crate::dressing::PLAZA_EDGE,
            "the ring fits on the plaza"
        );
        // Each dancer has their own place in the ring, and they all turn the same way.
        let dancers: Vec<Plan> = [3, 4, 9]
            .into_iter()
            .map(|id| Plan {
                id,
                town: 0,
                kit,
                errand: ring[0].0,
                act: Act::Dance,
            })
            .collect();
        let spots: Vec<Point> = dancers.iter().map(|plan| plan.at(2.0).at).collect();
        assert!(spots[0] != spots[1] && spots[1] != spots[2]);
        for plan in &dancers {
            let (now, soon) = (plan.at(2.0), plan.at(2.5));
            let turn = (now.at[0] - centre[0]) * (soon.at[2] - centre[2])
                - (now.at[2] - centre[2]) * (soon.at[0] - centre[0]);
            assert!(turn > 0.0, "a dancer goes against the ring");
            let pose = villager_pose(&now, false, 2.0, plan.id, Act::Dance);
            assert_eq!(pose.arms, cast::Arms::BothUp);
        }
        // A child still runs the faster, and either way round.
        let child = Kit {
            child: true,
            age: 8,
            ..kit
        };
        let walk = Errand::Stay {
            at: door,
            pose: Pose::Walk,
            facing: hall,
        };
        let paces: Vec<f32> = [6, 7]
            .into_iter()
            .filter_map(
                |id| match enliven(walk, Activity::Play, &child, id, hall, door, None).0 {
                    Errand::Circle { pace, .. } => Some(pace),
                    _ => None,
                },
            )
            .collect();
        assert_eq!(paces, [2.0, -2.0]);
        // A hamlet's people spend their day at the hamlet.
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        let well = [30.0, 0.7, 40.0];
        let home = [30.2, 0.7, 40.2];
        let near = |p: Point| (p[0] - well[0]).hypot(p[2] - well[2]) < 0.6;
        let mut seen = std::collections::BTreeSet::new();
        for id in world.residents(0).take(200) {
            let Some(life) = campaign.life(id) else {
                continue;
            };
            let (errand, act) = hamlet_day(life, life.condition.is_some(), id, home, well);
            seen.insert(format!("{act:?}"));
            match errand {
                Errand::Stay { at, .. } => assert!(near(at)),
                Errand::Shuttle { from, to, .. } => assert!(near(from) && near(to)),
                Errand::Rows { centre, .. } => assert!(near(centre)),
                Errand::Circle { centre, .. } => assert!(near(centre)),
                Errand::Walks { .. } => panic!("the hamlet's own are not on the road"),
                Errand::Goes { .. } => panic!("this day has no hour to walk by"),
            }
        }
        assert!(
            seen.len() > 1,
            "everyone in the hamlet does the same: {seen:?}"
        );
        // With a hamlet, some households of the town live behind its doors.
        let terrain = campaign.terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let town = (0..MAX_TOWNS).find(|&town| climate.settled[town]).unwrap();
        let tile = (0..terrain.tiles.len())
            .find(|&index| {
                terrain.tiles[index].elevation > terrain.sea_level
                    && terrain.towns.iter().all(|site| {
                        strata_sim::terrain::hex_distance(index, site.tile, terrain.width) > 3
                    })
            })
            .unwrap();
        let mut founded = houses;
        founded.hamlets[0] = Some(scenery::Aldea {
            town,
            tile,
            shown: 3,
            lots: [
                scenery::Lot::Standing,
                scenery::Lot::Standing,
                scenery::Lot::Ruin,
            ],
            left: [(0, 0); HOUSES_PER_TILE],
            blows: Default::default(),
        });
        let before = Places::of(terrain, &climate, &houses);
        let after = Places::of(terrain, &climate, &founded);
        assert!(before.outlying[town].is_empty());
        assert_eq!(
            after.outlying[town].len(),
            2,
            "a door for each lived-in house"
        );
        let centre = scenery::tile_point(terrain, tile);
        let at_hamlet = |p: Point| (p[0] - centre[0]).hypot(p[2] - centre[2]) < 0.7;
        assert!(after.outlying[town]
            .iter()
            .all(|(door, well)| at_hamlet(*door) && *well == centre));
        let folk = plans(world, &after, 400);
        let out_there = folk
            .iter()
            .filter(|plan| plan.town == town && at_hamlet(plan.at(1.0).at))
            .count();
        assert!(out_there > 0, "nobody lives in the hamlet");
        assert!(plans(world, &before, 400)
            .iter()
            .all(|plan| !at_hamlet(plan.at(1.0).at)));
    }

    #[test]
    fn the_household_of_the_dead_stands_by_the_bier_until_the_burial() {
        // Let an island run until a disaster kills someone, a day at a time.
        let mut found = None;
        'islands: for seed in [42, 7, 3] {
            let mut sim = crate::sim::Sim::new(seed);
            for _ in 0..(12 * 336) {
                sim.skip_days(1);
                let campaign = sim.world().campaign().unwrap();
                if (0..MAX_TOWNS).any(|town| campaign.unburied(town).next().is_some()) {
                    found = Some(sim);
                    break 'islands;
                }
            }
        }
        let sim = found.expect("no disaster killed anyone on three islands in twelve years");
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        let terrain = campaign.terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let places = Places::of(terrain, &climate, &houses);
        let folk = plans(world, &places, 8);
        let mut mourned = 0;
        for town in 0..MAX_TOWNS {
            let Some(hall) = places.hall[town] else {
                continue;
            };
            let dead: Vec<usize> = campaign
                .unburied(town)
                .take(crate::dressing::MAX_BIERS)
                .map(|casualty| casualty.person)
                .collect();
            for (n, person) in dead.into_iter().enumerate() {
                let bier = crate::dressing::bier(hall, n);
                let house = campaign.life(person).unwrap().household;
                let kin: Vec<&Plan> = folk
                    .iter()
                    .filter(|plan| {
                        plan.town == town
                            && campaign.life(plan.id).is_some_and(|life| life.household == house)
                            && matches!(plan.errand, Errand::Stay { pose: Pose::Grieve, facing, .. } if facing == bier)
                    })
                    .collect();
                // Whoever of the house still lives in the town is there, two at most.
                let living = world
                    .residents(town)
                    .filter(|&id| {
                        campaign
                            .life(id)
                            .is_some_and(|life| life.household == house)
                    })
                    .count();
                assert_eq!(kin.len(), living.min(MOURNERS));
                for plan in &kin {
                    let Errand::Stay { at, .. } = plan.errand else {
                        unreachable!();
                    };
                    let away = (at[0] - bier[0]).hypot(at[2] - bier[2]);
                    assert!(away > 0.03 && away < 0.12, "a mourner {away} from the bier");
                    assert_eq!(plan.act, Act::Plain);
                }
                mourned += kin.len();
            }
        }
        // Nobody is planned twice, mourner or not.
        let mut ids: Vec<usize> = folk.iter().map(|plan| plan.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), folk.len());
        println!("mourners at the biers: {mourned}");
    }

    #[test]
    fn clothes_change_with_the_era() {
        let palette = Palette::load().unwrap();
        let kit = Kit {
            skin: 2,
            hair: 1,
            cloth: 3,
            female: false,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era: AGRARIAN,
            character: 0,
            trade: Trade::None,
        };
        let draw = |kit: &Kit| {
            let mut b = scenery::Builder::new(&palette);
            cast::villager(&mut b, &kit.villager(false), cast::Pose::REST);
            b.mesh
        };
        // Each look dresses a man and a woman in its own way, and none sinks or grows a head.
        let mut drawn = Vec::new();
        for female in [false, true] {
            for era in 0..LOOKS {
                let mesh = draw(&Kit { era, female, ..kit });
                let (low, high) = kit::bounds(&mesh);
                assert!(low[1] > -0.002, "era {era} sinks");
                assert!(
                    (high[1] - HEIGHT).abs() < HEIGHT * 0.12,
                    "era {era}: {}",
                    high[1]
                );
                drawn.push(mesh);
            }
        }
        for a in 0..drawn.len() {
            for b in a + 1..drawn.len() {
                assert_ne!(drawn[a], drawn[b], "two looks dress alike");
            }
        }
        // A trade still dresses its own: the smith's apron in every era.
        let smith = |era| {
            draw(&Kit {
                era,
                trade: Trade::Craft,
                ..kit
            })
        };
        for era in 0..LOOKS {
            assert_ne!(smith(era), draw(&Kit { era, ..kit }), "look {era}");
        }
        // The kit reads the island's era, and a new island is in the first.
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let id = world.residents(0).next().unwrap();
        assert_eq!(Kit::of(world, id).era, 0);
    }
}
