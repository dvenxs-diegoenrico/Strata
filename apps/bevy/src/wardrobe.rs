//! What the far-away drawings of people wear in the other eras. The atlas has each character
//! drawn once, in the clothes of the agrarian era; every one of them stands on the same grid, so
//! the other clothes are painted over the drawn ones texel by texel, by the same rules that
//! dress the figure seen up close (`kit::figures::villager`): undyed wool and pelts before it;
//! then waistcoats and long dresses, jackets and ties, hooded tops and jeans, white tabards, and
//! one piece with seams of light. Only cloth and headgear are repainted.
//! Skin, hair, ink and whatever is in the hands stay as drawn.
use crate::kit::callings::{self, Extra};
use crate::kit::figures::{Hat, Trade};
use crate::kit::forms::{AGRARIAN, LOOKS};
use crate::palette::Palette;
use crate::people::{Layer, Pose};

/// Texels per side of a character drawing.
pub const SIDE: usize = 24;

/// What decides the clothes in a drawing, besides the household's dye.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Wear {
    /// `scenery::look_of`; the agrarian one wears the drawing as it is.
    pub look: u8,
    pub trade: Trade,
    /// Children wear no hats or long dresses.
    pub grown: bool,
}

impl Wear {
    /// Every way to dress that the atlas does not draw: in its own era, only the callings.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..LOOKS)
            .flat_map(|look| {
                std::iter::once(Self {
                    look,
                    trade: Trade::None,
                    grown: false,
                })
                .chain(Trade::ALL.into_iter().map(move |trade| Self {
                    look,
                    trade,
                    grown: true,
                }))
            })
            .filter(|wear| !wear.drawn())
    }

    /// Whether the atlas has it as it is.
    pub fn drawn(self) -> bool {
        self.look == AGRARIAN && !self.trade.is_calling()
    }

    fn robe(self, female: bool) -> bool {
        if let Some(dress) = callings::dress(self.trade, self.look) {
            return dress.robe;
        }
        self.trade == Trade::Faith
            || (self.look == 2 && self.trade == Trade::None && self.grown && female)
    }

    /// The color over the top of the head, if this wears anything there.
    fn hat(self, female: bool) -> Option<&'static str> {
        if let Some(dress) = callings::dress(self.trade, self.look) {
            let band = dress.extras.iter().find_map(|extra| match extra {
                Extra::Band(color) => Some(*color),
                _ => None,
            });
            return (dress.hat != Hat::None).then_some(dress.hat_color).or(band);
        }
        match (self.trade, self.look) {
            (Trade::Commerce, 0) => Some("wood_light"),
            (Trade::Faith, 0) => Some("wood_dark"),
            (Trade::Medicine, 0) => Some("cloth_moss"),
            (Trade::None, 2) if self.grown && female => Some("bone"),
            (Trade::None, 2) if self.grown => Some("warm_charcoal"),
            (Trade::Commerce, 2) | (Trade::Faith, 2) => Some("soft_black"),
            (Trade::Craft, 2) => Some("warm_charcoal"),
            (Trade::Craft, 3) => Some("pale_gold"),
            (Trade::Craft, 4 | 5) => Some("bone"),
            (Trade::Medicine, 2 | 5) => Some("bone"),
            _ => None,
        }
    }

    /// What a calling puts on a cloth texel, if it covers it: the same row of `callings` that
    /// dresses the figure seen up close, in the few texels there are.
    fn calling(self, down: usize, col: usize, tone: u8) -> Option<Result<&'static str, u8>> {
        let dress = callings::dress(self.trade, self.look)?;
        let chest = (1..=4).contains(&down);
        let front = (9..=14).contains(&col);
        for extra in dress.extras {
            let color = match *extra {
                Extra::Cloak(color) if down <= 9 && !(9..=14).contains(&col) => color,
                Extra::Cloak(color) if down == 0 => color,
                Extra::Plate(color) if chest => color,
                Extra::Float(color) if chest && !matches!(col, 11 | 12) => color,
                Extra::Sash(color) if down <= 5 && (13..=14).contains(&(col + down)) => color,
                Extra::Belts(color)
                    if chest && (col + down == 14 || col + 5 == down + 14 || col == down + 9) =>
                {
                    color
                }
                Extra::Straps(color) if chest && matches!(col, 10 | 13) => color,
                Extra::Kerchief(color) if down == 0 || (down == 1 && matches!(col, 11 | 12)) => {
                    color
                }
                Extra::Bands if down <= 2 && matches!(col, 11 | 12) => "bone",
                Extra::Collar if down <= 1 && front => "bone",
                Extra::Net if down <= 5 && col <= 10 && (col + down).is_multiple_of(2) => {
                    "thatch_dark"
                }
                Extra::Coil if col + down == 14 && down <= 5 => "thatch_mid",
                Extra::Satchel if col + down == 14 && down <= 5 => "wood_dark",
                Extra::Satchel if (5..=7).contains(&down) && col <= 8 => "wood_mid",
                Extra::Badge if down == 2 && matches!(col, 9 | 10) => "pale_gold",
                Extra::Rosette if (2..=3).contains(&down) && matches!(col, 9 | 10) => {
                    "cloth_madder"
                }
                Extra::Epaulettes if down <= 1 && matches!(col, 7 | 8 | 15 | 16) => "pale_gold",
                Extra::Pass if (2..=3).contains(&down) && matches!(col, 11 | 12) => "bone",
                _ => continue,
            };
            return Some(Ok(color));
        }
        let legs = down >= 7 && !dress.robe;
        if let Some(apron) = dress.apron.filter(|_| front && (1..=6).contains(&down)) {
            return Some(Ok(apron));
        }
        if let Some(color) = dress.legs.filter(|_| legs) {
            return Some(Ok(color));
        }
        if legs && !dress.overall {
            return None;
        }
        // The body of the cloth, where its color is the calling's and not the household's.
        let shades = |family| match family {
            "undyed" => Some(["cloth_undyed_light", "cloth_undyed", "cloth_undyed_dark"]),
            "indigo" => Some(["cloth_indigo_light", "cloth_indigo", "cloth_indigo_dark"]),
            "charcoal" => Some([
                "cloth_charcoal_light",
                "cloth_charcoal",
                "cloth_charcoal_dark",
            ]),
            "madder" => Some(["cloth_madder_light", "cloth_madder", "cloth_madder_dark"]),
            "moss" => Some(["cloth_moss_light", "cloth_moss", "cloth_moss_dark"]),
            _ => None,
        };
        match dress.cloth.and_then(shades) {
            Some(shades) => Some(Ok(shades[usize::from(tone.min(2))])),
            None if dress.overall => Some(Err(tone.max(1))),
            None => None,
        }
    }

    /// What covers the cloth texel `down` rows under the neck in column `col`: a palette color,
    /// or `Err` with a tone of the household's dye.
    fn cloth(self, female: bool, down: usize, col: usize, tone: u8) -> Result<&'static str, u8> {
        let chest = (1..=4).contains(&down);
        let front = (9..=14).contains(&col);
        let legs = down >= 7;
        if let Some(worn) = self.calling(down, col, tone) {
            return worn;
        }
        match (self.trade, self.look) {
            // The priest: a black cassock and a white collar, then the plain robe.
            (Trade::Faith, 2) if down == 0 && (10..=13).contains(&col) => return Ok("bone"),
            (Trade::Faith, 2) => return Ok(["cloth_charcoal", "soft_black"][usize::from(tone > 1)]),
            // In the last look the priest wears undyed cloth, whatever the household's dye.
            (Trade::Faith, 6) if !(chest && matches!(col, 8 | 15)) => {
                return Ok(["cloth_undyed", "cloth_undyed_dark"][usize::from(tone > 1)])
            }
            // Aprons and the white coat.
            (Trade::Craft, 0) if front && (1..=6).contains(&down) => return Ok("wood_mid"),
            (Trade::Medicine, 0) if front && (1..=6).contains(&down) => {
                return Ok("cloth_undyed_light")
            }
            (Trade::Craft, 2) if front && (1..=6).contains(&down) => return Ok("cloth_charcoal"),
            (Trade::Medicine, 2) if front && (1..=6).contains(&down) => return Ok("bone"),
            (Trade::Medicine, 3) if down <= 7 => return Ok("bone"),
            // Overalls are one piece.
            (Trade::Craft, 3) => return Err(tone.max(1)),
            // The network era: a bright vest, the green of a ward, a dark robe.
            (Trade::Craft, 4) if chest => return Ok("pale_gold"),
            (Trade::Medicine, 4) => {
                return Ok(["cloth_moss", "cloth_moss_dark"][usize::from(tone > 1)])
            }
            (Trade::Faith, 4) => return Ok(["cloth_charcoal", "soft_black"][usize::from(tone > 1)]),
            (Trade::Medicine, 5) => return Ok("bone"),
            _ => {}
        }
        match self.look {
            // A pelt over one shoulder, and only the cord in the household's dye.
            0 => match down {
                0..=3 if col <= 11 => Ok(["wood_mid", "wood_light"][usize::from(down == 3)]),
                5 => Err(1),
                _ if legs && !self.robe(female) => Ok("wood_mid"),
                _ => Ok(["cloth_undyed", "cloth_undyed_dark"][usize::from(tone > 1)]),
            },
            2 if self.robe(female) => match down {
                0 | 1 => Ok("cloth_undyed"),
                _ => Err(tone.min(1)),
            },
            2 => match down {
                0 if (10..=13).contains(&col) => Ok("cloth_madder"),
                1..=4 if col <= 9 || col >= 14 => Ok("warm_charcoal"),
                5 | 6 => Err(2),
                _ => Err(tone),
            },
            3 => match down {
                0 => Ok("bone"),
                1..=3 if col == 11 && !female && self.trade != Trade::Faith => Ok("cloth_madder"),
                // The shirt shows light in the open jacket, wide enough to tell it a long way off.
                1..=4 if front => Err(0),
                5 | 6 => Err(2),
                _ if legs && !self.robe(female) => Ok("cloth_charcoal"),
                _ => Err(tone),
            },
            // A hooded top with its cords, over jeans.
            4 => match down {
                0 => Err(0),
                1 | 2 if matches!(col, 10 | 13) => Ok("bone"),
                4 | 5 if front => Err(2),
                _ if legs && !self.robe(female) => Ok("cloth_indigo_dark"),
                _ => Err(tone),
            },
            // A white tabard with its line of light, over dyed sleeves.
            5 => match down {
                0 => Ok("water_shallow"),
                1..=6 if col == 11 => Ok("water_shallow"),
                1..=6 if front => Ok("bone"),
                _ if legs && !self.robe(female) => Ok("plaster_shadow"),
                _ => Err(tone),
            },
            AGRARIAN => Err(tone),
            _ => match (chest, col) {
                (true, 8 | 15) => Ok("water_foam"),
                (true, 10) if down == 1 => Ok("pale_gold"),
                _ => Err(1),
            },
        }
    }
}

/// The drawing of a character in these clothes. `texels` and `layers` are the drawing as the
/// atlas has it and what `people` read in each texel.
pub fn dress(
    palette: &Palette,
    texels: &[[u8; 4]],
    layers: &[Option<Layer>],
    pose: Pose,
    female: bool,
    wear: Wear,
) -> Vec<Option<Layer>> {
    let mut out = layers.to_vec();
    if wear.drawn() || layers.len() != SIDE * SIDE || texels.len() != layers.len() {
        return out;
    }
    // A sleeper is the same drawing lying down, head to the left.
    let lying = pose == Pose::Sleep;
    let at = |row: usize, col: usize| {
        if lying {
            (col + 5) * SIDE + row
        } else {
            row * SIDE + col
        }
    };
    let dyes: Vec<[u8; 3]> = palette
        .names()
        .filter(|name| name.starts_with("cloth_"))
        .filter_map(|name| palette.get(name).map(|swatch| swatch.0))
        .collect();
    let dyed = |i: usize| match layers[i] {
        Some(Layer::Cloth(_)) => true,
        Some(Layer::Fixed(rgb)) => dyes.contains(&rgb),
        _ => false,
    };
    let paint = |name: &str| palette.get(name).map(|swatch| Layer::Fixed(swatch.0));
    // The neck is where cloth first crosses the middle, under the face.
    let neck = (9..=13)
        .find(|&row| (10..=13).filter(|&col| dyed(at(row, col))).count() >= 2)
        .unwrap_or(11);
    let top = (0..neck)
        .find(|&row| (10..=13).any(|col| layers[at(row, col)].is_some()))
        .unwrap_or(0);
    let hat = wear.hat(female).and_then(paint);
    // Raised sleeves pass beside the head, and a sleeper's mattress lies under the body.
    let (left, right) = match pose {
        Pose::Celebrate => (8, 15),
        Pose::Sleep => (7, 14),
        _ => (7, 16),
    };
    for row in top..neck {
        for col in left..=right {
            let i = at(row, col);
            let hair = matches!(layers[i], Some(Layer::Hair(_)));
            if !(hair || dyed(i)) {
                continue;
            }
            // Headgear of the agrarian era comes off; what this era wears goes on.
            out[i] = match hat {
                Some(hat) if row <= top + 2 => Some(hat),
                _ if hair => layers[i],
                _ => Some(Layer::Hair(0)),
            };
        }
    }
    let last = if lying { 14 } else { 17 };
    for row in neck..=21 {
        for col in 6..=last {
            let i = at(row, col);
            // What is carried in front hides the clothes.
            let held = pose == Pose::Carry && (9..=14).contains(&col) && row < 17;
            if held || !dyed(i) {
                continue;
            }
            let tone = match layers[i] {
                Some(Layer::Cloth(tone)) => tone,
                _ => 1,
            };
            out[i] = match wear.cloth(female, row - neck, col, tone) {
                Ok(name) => paint(name).or(layers[i]),
                Err(tone) => Some(Layer::Cloth(tone)),
            };
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::atlas::Atlas;
    use crate::people::{Drawings, Kit};

    fn kit(era: u8, trade: Trade, female: bool, character: usize) -> Kit {
        Kit {
            skin: 1,
            hair: 1,
            cloth: 0,
            female,
            child: false,
            age: 30,
            wounded: false,
            ill: None,
            era,
            character,
            trade,
        }
    }

    #[test]
    fn far_away_people_dress_for_their_era_at_every_size() {
        let palette = Palette::load().unwrap();
        let drawings = Drawings::load(&Atlas::load().unwrap(), &palette);
        for female in [false, true] {
            for character in 0..6 {
                for pose in [Pose::Idle, Pose::Walk, Pose::Social] {
                    let of = |era| {
                        drawings
                            .get(&kit(era, Trade::None, female, character), pose, 0)
                            .unwrap()
                    };
                    for a in 0..LOOKS {
                        for b in a + 1..LOOKS {
                            for size in 0..3 {
                                assert_ne!(
                                    of(a).runs[size],
                                    of(b).runs[size],
                                    "female {female}, {character}, {pose:?}: looks {a} and {b} \
                                     at size {size}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_trade_shows_from_afar_in_the_later_eras() {
        let palette = Palette::load().unwrap();
        let drawings = Drawings::load(&Atlas::load().unwrap(), &palette);
        for look in [0, 2, 3, 4, 5] {
            for female in [false, true] {
                let plain = drawings.get(&kit(look, Trade::None, female, 0), Pose::Idle, 0);
                for trade in [Trade::Craft, Trade::Faith, Trade::Medicine] {
                    let worn = drawings.get(&kit(look, trade, female, 0), Pose::Idle, 0);
                    assert_ne!(worn, plain, "{trade:?} in look {look}");
                }
            }
        }
        // In the agrarian era everyone wears the drawing as it was made.
        assert_eq!(
            drawings.get(&kit(AGRARIAN, Trade::Craft, false, 0), Pose::Idle, 0),
            drawings.get(&kit(AGRARIAN, Trade::None, false, 0), Pose::Idle, 0)
        );
    }

    /// Every calling is told from a neighbour in every era, and from the other callings by what
    /// the drawing has room for.
    #[test]
    fn a_calling_shows_from_afar_in_every_era() {
        let palette = Palette::load().unwrap();
        let drawings = Drawings::load(&Atlas::load().unwrap(), &palette);
        let mut alike = std::collections::BTreeSet::new();
        for look in 0..LOOKS {
            for female in [false, true] {
                let of = |trade| {
                    let runs = drawings.get(&kit(look, trade, female, 0), Pose::Idle, 0);
                    &runs.unwrap().runs[0]
                };
                let callings: Vec<_> = Trade::ALL.into_iter().filter(|t| t.is_calling()).collect();
                for (n, &trade) in callings.iter().enumerate() {
                    if of(trade) == of(Trade::None) {
                        alike.insert(format!("{trade:?} and nobody in look {look}"));
                    }
                    let same = |other: &&Trade| of(**other) == of(trade);
                    if let Some(other) = callings[..n].iter().find(same) {
                        alike.insert(format!("{trade:?} and {other:?} in look {look}"));
                    }
                }
            }
        }
        assert!(alike.is_empty(), "{alike:#?}");
    }

    #[test]
    fn new_clothes_change_the_colors_and_not_the_body() {
        let palette = Palette::load().unwrap();
        let drawings = Drawings::load(&Atlas::load().unwrap(), &palette);
        let covered = |kit: &Kit, pose: Pose, frame: usize| {
            let mut on = [[false; SIDE]; SIDE];
            for run in &drawings.get(kit, pose, frame).unwrap().runs[0] {
                for x in run.from..run.to {
                    on[usize::from(run.row)][usize::from(x)] = true;
                }
                if let Layer::Fixed(rgb) = run.layer {
                    assert!(palette.contains(crate::palette::Swatch(rgb)));
                }
            }
            on
        };
        for character in 0..6 {
            for female in [false, true] {
                for pose in Pose::ALL {
                    let before = covered(&kit(AGRARIAN, Trade::None, female, character), pose, 0);
                    for wear in Wear::all().filter(|wear| wear.grown) {
                        let after = kit(wear.look, wear.trade, female, character);
                        assert_eq!(covered(&after, pose, 0), before, "{wear:?} {pose:?}");
                    }
                }
            }
        }
    }
}
