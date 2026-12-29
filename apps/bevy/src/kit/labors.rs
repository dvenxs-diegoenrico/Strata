//! How each trade works. A loop is a few drawings of the hands, the tool and the back, and what
//! lies between them; `labor` says which one a trade does with the tool of its era: a scythe is
//! swept, a fork dug in and lifted, a rod cast and waited on, a rope hauled hand over hand.
//! The catalog, the map and the stage all ask here, so work looks the same wherever it is seen.
use super::figures::{Arms, Hold, Pose, Trade, Villager};
use super::motion::STEPS;

/// Where the hand that works holds the tool, and how the tool lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wield {
    /// The hand, in figure units.
    pub hand: [f32; 3],
    /// How far the tool leans forward, in radians: a quarter turn is level.
    pub lean: f32,
    /// How far along the handle the other hand holds it too, if it does.
    pub other: Option<f32>,
}

/// A way of working.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Labor {
    /// Up and down on the work: hoe, axe, pick, hammer.
    Strike,
    /// Swept from side to side over the ground: a scythe.
    Mow,
    /// Driven in, lifted and thrown aside: a fork or a shovel.
    Dig,
    /// Thrown back and out, and then waited on: a rod.
    Cast,
    /// Held high and struck down into the water: a fishing spear.
    Spear,
    /// Pulled in hand over hand: a rope.
    Haul,
    /// A saw with a motor, held level.
    Saw,
    /// A drill leant on with both arms.
    Bore,
    /// One hand holds, the other writes or taps.
    Write,
    /// At the eye, going along the horizon.
    Scan,
    /// Lifted to see who goes there.
    Watch,
    /// The militia's exercise: shoulder, level, thrust.
    Exercise,
    /// Cut, turn and guard with a blade.
    Fence,
    /// The crook held out to turn a flock.
    Tend,
    /// Words to a crowd, with what one holds.
    Orate,
    /// A gavel: three short blows, and silence.
    Rule,
    /// What is in the hand weighed up: a purse, a pair of scales, a case.
    Weigh,
    /// A short tool turned on the work: a spanner, a pestle.
    Turn,
    /// Both bare hands on the work: dough, a wash, a load of sacks.
    Knead,
}

/// One drawing: hand, lean, then the back (bow, turn) and the head (nod).
struct Key([f32; 3], f32, f32, f32, f32);

impl Labor {
    pub const ALL: [Self; 19] = [
        Self::Strike,
        Self::Mow,
        Self::Dig,
        Self::Cast,
        Self::Spear,
        Self::Haul,
        Self::Saw,
        Self::Bore,
        Self::Write,
        Self::Scan,
        Self::Watch,
        Self::Exercise,
        Self::Fence,
        Self::Tend,
        Self::Orate,
        Self::Rule,
        Self::Weigh,
        Self::Turn,
        Self::Knead,
    ];

    /// Drawings a second.
    pub fn rate(self) -> f32 {
        match self {
            Self::Saw | Self::Bore => 12.0,
            Self::Strike => 10.0,
            Self::Mow | Self::Fence | Self::Turn | Self::Knead => 8.0,
            Self::Dig | Self::Haul | Self::Orate | Self::Rule => 6.0,
            Self::Spear | Self::Exercise | Self::Write => 5.0,
            Self::Cast | Self::Tend | Self::Weigh => 3.0,
            Self::Scan | Self::Watch => 2.0,
        }
    }

    /// How far from the first hand, along the handle, the other one holds.
    fn other(self) -> Option<f32> {
        match self {
            Self::Mow | Self::Dig => Some(3.4),
            Self::Exercise => Some(3.0),
            Self::Spear => Some(-2.4),
            Self::Bore => Some(1.8),
            Self::Saw => Some(1.0),
            Self::Haul | Self::Knead => Some(0.0),
            _ => None,
        }
    }

    fn keys(self) -> &'static [Key] {
        match self {
            Self::Strike => &[],
            Self::Mow => &[
                Key([2.2, 5.0, 2.8], 2.05, 0.22, 0.75, 0.10),
                Key([1.6, 5.4, 3.2], 2.08, 0.26, 0.25, 0.14),
                Key([0.9, 5.4, 3.2], 2.08, 0.26, -0.35, 0.14),
                Key([0.6, 5.0, 2.8], 2.05, 0.22, -0.75, 0.10),
                Key([1.0, 5.6, 2.9], 1.90, 0.12, -0.35, 0.04),
                Key([1.8, 5.6, 2.9], 1.90, 0.12, 0.35, 0.04),
            ],
            Self::Dig => &[
                Key([1.6, 5.8, 2.0], 1.75, 0.10, 0.0, 0.08),
                Key([1.6, 5.2, 3.2], 2.05, 0.42, 0.0, 0.05),
                Key([1.6, 5.1, 3.3], 2.06, 0.46, 0.0, 0.05),
                Key([1.6, 5.6, 2.7], 1.45, 0.16, 0.0, 0.0),
                Key([1.6, 6.4, 2.6], 1.20, 0.0, 0.65, -0.05),
                Key([1.6, 6.0, 2.4], 1.55, 0.05, 0.35, 0.0),
            ],
            Self::Cast => &[
                Key([3.2, 6.4, 2.6], 0.75, 0.04, 0.0, 0.10),
                Key([3.6, 8.6, 0.6], -0.60, -0.12, -0.25, -0.05),
                Key([3.0, 7.8, 3.4], 1.10, 0.14, 0.15, 0.0),
                Key([3.0, 6.6, 3.0], 0.90, 0.06, 0.05, 0.10),
                Key([3.0, 6.5, 2.9], 0.85, 0.05, 0.0, 0.14),
                Key([3.0, 6.6, 2.9], 0.90, 0.05, 0.0, 0.14),
                Key([3.0, 6.5, 2.9], 0.85, 0.05, 0.0, 0.14),
                Key([3.2, 7.2, 2.4], 0.55, -0.04, 0.0, 0.04),
            ],
            Self::Spear => &[
                Key([3.4, 9.4, 1.0], 1.95, 0.06, -0.15, 0.24),
                Key([3.4, 9.6, 0.8], 1.95, 0.04, -0.20, 0.24),
                Key([3.4, 9.6, 0.8], 1.95, 0.04, -0.20, 0.24),
                Key([3.0, 7.2, 2.8], 1.90, 0.30, 0.20, 0.10),
                Key([3.0, 7.0, 2.9], 1.90, 0.32, 0.20, 0.10),
                Key([3.3, 8.4, 1.7], 1.93, 0.14, 0.0, 0.18),
            ],
            Self::Haul => &[
                Key([1.4, 6.4, 4.2], 0.30, 0.26, 0.30, 0.0),
                Key([1.4, 6.6, 3.2], 0.20, 0.06, 0.12, 0.0),
                Key([1.4, 6.6, 2.4], 0.10, -0.14, -0.10, 0.0),
                Key([1.4, 6.4, 3.4], 0.20, 0.08, -0.30, 0.0),
            ],
            Self::Saw => &[
                Key([2.0, 6.0, 2.2], 0.10, 0.18, 0.10, 0.12),
                Key([2.0, 5.8, 2.3], 0.14, 0.19, 0.10, 0.12),
                Key([2.0, 5.9, 2.2], 0.16, 0.20, 0.06, 0.12),
                Key([2.0, 5.6, 2.3], 0.20, 0.21, 0.06, 0.12),
                Key([2.0, 5.7, 2.2], 0.18, 0.20, 0.06, 0.12),
                Key([2.0, 5.8, 2.3], 0.12, 0.19, 0.10, 0.12),
            ],
            Self::Bore => &[
                Key([1.7, 6.1, 3.2], -0.10, 0.16, 0.0, 0.16),
                Key([1.7, 6.4, 3.2], -0.10, 0.15, 0.03, 0.16),
                Key([1.7, 6.1, 3.2], -0.12, 0.16, 0.0, 0.16),
                Key([1.7, 6.4, 3.2], -0.12, 0.15, -0.03, 0.16),
                Key([1.7, 6.1, 3.2], -0.10, 0.17, 0.0, 0.16),
                Key([1.7, 6.4, 3.2], -0.10, 0.15, 0.03, 0.16),
            ],
            Self::Write => &[
                Key([1.8, 7.0, 2.9], 0.35, 0.10, 0.0, 0.26),
                Key([1.8, 7.1, 2.9], 0.35, 0.10, 0.0, 0.26),
                Key([1.8, 7.0, 2.9], 0.35, 0.10, 0.0, 0.28),
                Key([1.8, 7.1, 2.9], 0.35, 0.08, 0.0, 0.04),
            ],
            Self::Scan => &[
                Key([1.2, 9.6, 3.6], 0.0, 0.05, -0.35, 0.0),
                Key([1.2, 9.6, 3.6], 0.0, 0.05, -0.15, 0.0),
                Key([1.2, 9.6, 3.6], 0.0, 0.05, 0.15, 0.0),
                Key([1.2, 9.6, 3.6], 0.0, 0.05, 0.35, 0.0),
                Key([2.4, 7.2, 3.0], 0.0, 0.0, 0.1, 0.0),
            ],
            Self::Watch => &[
                Key([3.4, 6.4, 2.2], 0.10, 0.0, 0.0, 0.0),
                Key([3.4, 8.2, 3.2], 0.12, 0.05, -0.20, 0.0),
                Key([3.4, 8.4, 3.3], 0.12, 0.07, 0.10, 0.0),
                Key([3.4, 8.2, 3.2], 0.12, 0.05, 0.35, 0.0),
                Key([3.4, 6.6, 2.4], 0.10, 0.0, 0.10, 0.0),
            ],
            Self::Exercise => &[
                Key([2.8, 6.0, 2.0], 0.05, -0.03, 0.0, -0.05),
                Key([2.8, 6.0, 2.0], 0.05, -0.03, 0.0, -0.05),
                Key([2.2, 6.6, 2.4], 1.30, 0.06, -0.10, 0.0),
                Key([1.8, 6.6, 4.2], 1.42, 0.24, 0.12, -0.08),
                Key([2.2, 6.6, 2.4], 1.36, 0.06, -0.10, 0.0),
                Key([2.6, 6.4, 2.2], 0.60, 0.0, 0.0, -0.03),
            ],
            Self::Fence => &[
                Key([3.0, 7.4, 2.6], 0.60, 0.04, 0.10, 0.0),
                Key([3.8, 11.0, 0.8], -0.50, -0.08, -0.30, 0.0),
                Key([2.4, 7.4, 4.0], 1.20, 0.20, 0.30, 0.0),
                Key([1.6, 6.4, 3.8], 1.60, 0.24, 0.55, 0.0),
                Key([2.6, 7.0, 4.4], 1.50, 0.28, 0.05, -0.05),
                Key([3.0, 7.2, 2.8], 0.80, 0.08, 0.0, 0.0),
            ],
            Self::Tend => &[
                Key([3.4, 6.2, 2.2], 0.08, 0.0, 0.0, 0.0),
                Key([3.2, 6.8, 3.2], 0.55, 0.08, -0.25, 0.0),
                Key([3.0, 6.8, 3.6], 0.70, 0.10, 0.20, 0.0),
                Key([3.2, 6.6, 3.0], 0.45, 0.04, 0.35, 0.0),
                Key([3.4, 6.2, 2.2], 0.08, 0.0, 0.10, 0.0),
            ],
            Self::Orate => &[
                Key([3.0, 8.6, 3.0], 0.05, 0.05, 0.20, -0.08),
                Key([3.0, 9.0, 3.2], 0.10, 0.10, 0.05, -0.04),
                Key([3.0, 8.8, 3.0], 0.05, 0.0, -0.20, -0.10),
                Key([3.0, 9.4, 3.0], 0.0, -0.04, -0.05, -0.14),
            ],
            Self::Rule => &[
                Key([2.6, 7.6, 2.6], 0.60, 0.0, 0.0, 0.0),
                Key([2.6, 9.4, 1.8], -0.15, -0.03, 0.0, 0.0),
                Key([2.6, 6.6, 3.2], 1.45, 0.10, 0.0, 0.05),
                Key([2.6, 8.2, 2.4], 0.40, 0.02, 0.0, 0.0),
                Key([2.6, 6.6, 3.2], 1.45, 0.10, 0.0, 0.05),
                Key([2.6, 7.4, 2.7], 0.70, 0.02, 0.0, 0.0),
                Key([2.6, 7.2, 2.7], 0.70, 0.0, 0.10, 0.0),
                Key([2.6, 7.2, 2.7], 0.70, 0.0, -0.10, 0.0),
            ],
            Self::Weigh => &[
                Key([2.8, 6.6, 2.8], 0.10, 0.02, 0.0, 0.10),
                Key([2.8, 7.4, 3.0], 0.10, 0.05, 0.05, 0.16),
                Key([2.8, 6.9, 3.0], 0.10, 0.05, 0.05, 0.18),
                Key([2.8, 7.4, 3.0], 0.10, 0.03, 0.0, 0.05),
            ],
            Self::Turn => &[
                Key([2.4, 6.8, 2.8], 0.90, 0.16, 0.10, 0.16),
                Key([2.6, 6.2, 3.2], 1.35, 0.22, 0.20, 0.18),
                Key([2.0, 5.8, 3.4], 1.60, 0.24, 0.0, 0.18),
                Key([1.8, 6.4, 3.0], 1.20, 0.18, -0.10, 0.16),
            ],
            Self::Knead => &[
                Key([1.4, 6.2, 2.6], 0.0, 0.14, 0.0, 0.18),
                Key([1.4, 5.6, 3.8], 0.0, 0.30, 0.08, 0.12),
                Key([1.4, 5.5, 3.9], 0.0, 0.32, 0.08, 0.12),
                Key([1.4, 6.4, 2.8], 0.0, 0.16, -0.06, 0.18),
            ],
        }
    }

    /// The drawing at `step` of its loop.
    pub fn pose(self, step: u32) -> Pose {
        let step = step % STEPS;
        let keys = self.keys();
        if keys.is_empty() {
            let swing = [
                0.2, 0.6, 1.0, 1.0, 0.4, -0.6, -1.0, -1.0, -0.9, -0.6, -0.3, 0.0,
            ];
            return super::gestures::work(swing[step as usize]);
        }
        let at = step as f32 * keys.len() as f32 / STEPS as f32;
        let (from, to) = (&keys[at as usize], &keys[(at as usize + 1) % keys.len()]);
        let part = at.fract();
        let part = part * part * (3.0 - 2.0 * part);
        let mix = |a: f32, b: f32| a + (b - a) * part;
        Pose {
            wield: Some(Wield {
                hand: std::array::from_fn(|n| mix(from.0[n], to.0[n])),
                lean: mix(from.1, to.1),
                other: self.other(),
            }),
            // The free hand of whoever writes goes along the line; a speaker's marks the words.
            swing: match self {
                Self::Write => (step % 6) as f32 / 5.0,
                Self::Orate => [0.0, 0.5, 1.0, 0.6, 0.2, 0.0][step as usize / 2],
                _ => 0.0,
            },
            arms: if self == Self::Orate {
                Arms::Gesture
            } else {
                Arms::Swing
            },
            bow: mix(from.2, to.2),
            turn: mix(from.3, to.3),
            nod: mix(from.4, to.4),
            ..Pose::REST
        }
    }
}

/// How somebody is seen at a piece of work that need not be that of their trade.
pub fn chore(who: &Villager) -> Labor {
    if who.field {
        return Labor::Strike;
    }
    match who.trade {
        Trade::None | Trade::Craft if who.holds == Hold::Own => labor(who.trade, who.era),
        _ if who.holds == Hold::Own && !who.rules => Labor::Strike,
        _ => Labor::Knead,
    }
}

/// How a trade works in an era, by the tool its era gives it.
pub fn labor(trade: Trade, era: u8) -> Labor {
    let by_era = |eras: [Labor; 7]| eras[usize::from(era.min(6))];
    use Labor::*;
    match trade {
        Trade::None | Trade::Craft if era < 3 => Strike,
        Trade::None => Strike,
        Trade::Craft => by_era([Strike, Strike, Strike, Turn, Turn, Write, Write]),
        Trade::Commerce => by_era([Weigh, Weigh, Write, Weigh, Write, Write, Write]),
        Trade::Faith => Orate,
        Trade::Medicine => by_era([Turn, Turn, Weigh, Weigh, Write, Write, Write]),
        Trade::Farm => by_era([Strike, Mow, Dig, Dig, Dig, Write, Write]),
        Trade::Herd => Tend,
        Trade::Fish => by_era([Spear, Cast, Cast, Cast, Cast, Cast, Cast]),
        Trade::Forest => by_era([Strike, Strike, Strike, Saw, Saw, Saw, Saw]),
        Trade::Mine => by_era([Strike, Strike, Strike, Bore, Bore, Bore, Bore]),
        Trade::Clerk => Write,
        Trade::Tax => by_era([Weigh, Weigh, Weigh, Weigh, Weigh, Write, Write]),
        Trade::Envoy | Trade::Politics => Orate,
        Trade::Judge => by_era([Orate, Rule, Rule, Rule, Rule, Rule, Rule]),
        Trade::Soldier => Exercise,
        Trade::Sailor => by_era([Haul, Haul, Scan, Scan, Haul, Haul, Scan]),
        Trade::Guard => Watch,
        Trade::Mercenary => by_era([Strike, Fence, Fence, Exercise, Exercise, Exercise, Exercise]),
        Trade::Spy => by_era([Watch, Watch, Scan, Write, Write, Write, Write]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::figures;
    use crate::kit::{bounds, Builder};
    use crate::palette::Palette;

    #[test]
    fn every_way_of_working_moves_and_closes_its_loop_without_a_jump() {
        for labor in Labor::ALL {
            let far = |a: Pose, b: Pose| match (a.wield, b.wield) {
                (Some(a), Some(b)) => {
                    let d: f32 = (0..3).map(|n| (a.hand[n] - b.hand[n]).powi(2)).sum();
                    d.sqrt()
                }
                _ => (a.swing - b.swing).abs() * 3.0,
            };
            let moved = (1..STEPS).any(|step| labor.pose(step) != labor.pose(0));
            assert!(moved, "{labor:?} is a statue");
            let steps: Vec<f32> = (0..STEPS)
                .map(|step| far(labor.pose(step), labor.pose(step + 1)))
                .collect();
            let most = steps[..11].iter().copied().fold(0.0, f32::max);
            assert!(
                steps[11] <= most + 1e-4,
                "{labor:?} jumps as it begins again: {steps:?}"
            );
        }
    }

    #[test]
    fn nobody_at_work_puts_the_tool_through_the_ground() {
        let palette = Palette::load().unwrap();
        for trade in Trade::ALL {
            for era in 0..7 {
                let who = Villager {
                    trade,
                    era,
                    ..figures::SAMPLE
                };
                let labor = labor(trade, era);
                for step in 0..STEPS {
                    let mut b = Builder::new(&palette);
                    figures::villager(&mut b, &who, labor.pose(step));
                    let low = bounds(&b.mesh).0[1];
                    assert!(low > -0.012, "{trade:?} {era} {labor:?} {step}: {low}");
                }
            }
        }
    }
}
