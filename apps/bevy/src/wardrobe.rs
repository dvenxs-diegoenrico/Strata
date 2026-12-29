//! What the far-away drawings of people wear in the other eras. The atlas has each character
//! drawn once, in the clothes of the agrarian era; every one of them stands on the same grid, so
//! the other clothes are painted over the drawn ones texel by texel, by the same rules that
//! dress the figure seen up close (`kit::figures::villager`): undyed wool and pelts before it;
//! then waistcoats and long dresses, jackets and ties, hooded tops and jeans, white tabards, and
//! one piece with seams of light. Only cloth and headgear are repainted.
//! Skin, hair, ink and whatever is in the hands stay as drawn.
use crate::kit::figures::Trade;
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
    /// Every way to dress in the looks the atlas does not draw.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..LOOKS)
            .filter(|&look| look != AGRARIAN)
            .flat_map(|look| {
                [
                    (Trade::None, true),
                    (Trade::None, false),
                    (Trade::Commerce, true),
                    (Trade::Craft, true),
                    (Trade::Faith, true),
                    (Trade::Medicine, true),
                ]
                .into_iter()
                .map(move |(trade, grown)| Self { look, trade, grown })
            })
    }

    fn robe(self, female: bool) -> bool {
        self.trade == Trade::Faith
            || (self.look == 2 && self.trade == Trade::None && self.grown && female)
    }

    /// The color over the top of the head, if this wears anything there.
    fn hat(self, female: bool) -> Option<&'static str> {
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

    /// What covers the cloth texel `down` rows under the neck in column `col`: a palette color,
    /// or `Err` with a tone of the household's dye.
    fn cloth(self, female: bool, down: usize, col: usize, tone: u8) -> Result<&'static str, u8> {
        let chest = (1..=4).contains(&down);
        let front = (9..=14).contains(&col);
        let legs = down >= 7;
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
    if wear.look == AGRARIAN || layers.len() != SIDE * SIDE || texels.len() != layers.len() {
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
