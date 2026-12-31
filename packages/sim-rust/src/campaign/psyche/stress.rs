//! What feelings do to a person's week. On their own day, before they choose what to do, feelings
//! fade, what is left of them weighs on them (stress) or lightens the load, and both tilt the
//! choice (`people::choose`): each feeling in its way, and heavy stress towards whatever each person
//! copes with. Whoever carries more than they can bear breaks (`crises.rs`). Every number is in the
//! data (`rules/strain.rs`).
use super::rules::{rules, Level, Tilts};
use super::*;

/// The most stress there is.
pub(super) const MOST: u16 = 1_000;

/// What each activity gains or loses in a week's choice, by its place in `Activity::ALL`.
pub(in super::super) type Tilt = [i32; Activity::ALL.len()];

/// The tilt of what cannot be done at all this week, however much it would suit. Only serious hunger
/// at home without a coin for today's bread goes past it (`Campaign::must_earn`): whoever is laid low, or
/// has shut themselves away, gets up and works that week.
pub(in super::super) const BARRED: i32 = i32::MIN;

/// Whether this is the week of someone a collapse has laid low.
pub(in super::super) fn laid_low(tilt: &Tilt) -> bool {
    tilt.contains(&BARRED)
}

/// What someone turns to when they carry too much. The first of two as strong is taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coping {
    Pray,
    /// They bury themselves in it.
    Work,
    Idle,
    Withdraw,
    Quarrel,
    /// On the people around them.
    Lean,
}

impl Coping {
    pub const ALL: [Self; 6] = [
        Self::Pray,
        Self::Work,
        Self::Idle,
        Self::Withdraw,
        Self::Quarrel,
        Self::Lean,
    ];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        ["pray", "work", "idle", "withdraw", "quarrel", "lean"][self as usize]
    }
}

impl Campaign {
    /// A person's week begins: what they feel fades and weighs on them, and says how it tilts what
    /// they are about to choose. All zeros with the layer off.
    pub(in super::super) fn psyche_week(&mut self, world: &World, person: usize) -> Tilt {
        if !self.psyche.on {
            return [0; Activity::ALL.len()];
        }
        let lonely = self.has_nobody(world, person);
        let last = self.lives[person].activity;
        let mind = &mut self.psyche.minds[person];
        mind.calm_down(self.day);
        if lonely {
            let felt = &mut mind.feelings[Feeling::Loneliness as usize];
            *felt = felt.saturating_add(rules().stress.lonely);
        }
        if !mind.griefs.is_empty() {
            self.mourn(world, person);
        }
        if self.psyche.minds[person].is_worn() {
            let home = self.has_dear_at_home(world, person);
            let mended = self.days_since_crisis(person);
            self.psyche.minds[person].mend(mended, home);
        }
        let mind = &mut self.psyche.minds[person];
        mind.hold_on();
        mind.weigh(last);
        let mut tilt = mind.lean();
        if !self.worst_days(world, person) {
            self.break_down(world, person);
        }
        // Last, so that whoever has come to terms today comes to nothing worse.
        if !self.psyche.minds[person].griefs.is_empty() && self.go_to_extremes(world, person) {
            let mind = &mut self.psyche.minds[person];
            mind.hold_on();
            tilt = mind.lean();
        }
        let mind = &mut self.psyche.minds[person];
        if mind.resting > 0 {
            mind.resting -= 1;
            tilt = [BARRED; Activity::ALL.len()];
            tilt[Activity::Rest as usize] = 0;
        }
        tilt
    }

    /// An adult who lives alone and thinks well of nobody alive.
    fn has_nobody(&self, world: &World, person: usize) -> bool {
        let (life, tuning) = (&self.lives[person], &rules().stress);
        self.homes[life.household].members.len() == 1
            && world.people[person].age(self.day / DAYS_PER_MONTH) >= tuning.lonely_age
            && !life.opinions.iter().any(|&(peer, opinion)| {
                opinion >= tuning.friend && world.people[peer].died.is_none()
            })
    }
}

impl Mind {
    /// Every feeling loses something, more in the resilient. This, with what people are used to
    /// (`appraise.rs`), is how fortune and misfortune fade into the ordinary.
    fn calm_down(&mut self, day: u32) {
        if self.feelings == [0; 10] {
            return;
        }
        let tuning = &rules().stress;
        let resilience = i32::from(self.character[Disposition::Resilience as usize]);
        let faithful = self.character[Disposition::Devotion as usize] >= tuning.comfort_from;
        let mut lost = [0; 10];
        for (i, feeling) in Feeling::ALL.into_iter().enumerate() {
            if self.feelings[i] == 0 {
                continue;
            }
            let fades = nearest(i32::from(tuning.fade[i]) * (100 + resilience - 128), 100).max(1);
            let comfort = if faithful { tuning.comfort[i] } else { 0 };
            let mut fades = fades + i32::from(comfort);
            if !self.griefs.is_empty() {
                fades = self.mourns_at(feeling, day, fades);
            }
            let left = (i32::from(self.feelings[i]) - fades).max(0) as u8;
            lost[i] = self.feelings[i] - left;
            self.feelings[i] = left;
        }
        if !self.griefs.is_empty() {
            self.turn_to_grief(&lost);
        }
    }

    /// The load grows with what hurts and drains by itself, with good news and with a week of rest.
    fn weigh(&mut self, last: Activity) {
        let tuning = &rules().stress;
        let sum = |of: &[Feeling]| -> i32 {
            let felt = of.iter().map(|&feeling| self.feelings[feeling as usize]);
            felt.map(i32::from).sum()
        };
        let devotion = self.character[Disposition::Devotion as usize];
        let rested = tuning.restful.contains(&last)
            || last == Activity::Pray && devotion >= tuning.pray_from;
        // In whoever cannot stop it eases less.
        let extreme = self.extreme().map(|(extreme, ..)| extreme);
        let restless = extreme == Some(Extreme::Toil);
        let eases = tuning.always + if rested { tuning.rest } else { 0 };
        let eases = if restless {
            nearest(eases * rules().mourning.drains, 100)
        } else {
            eases
        };
        let burdens = sum(&tuning.burdens) * self.sorer() / 100;
        let change = nearest(burdens, tuning.burden_per)
            - nearest(sum(&tuning.reliefs), tuning.relief_per)
            - eases;
        self.stress = (i32::from(self.stress) + change).clamp(0, MOST.into()) as u16;
    }

    /// How what they feel, and what they cope with when they carry much, tilts the week.
    fn lean(&mut self) -> Tilt {
        let tuning = &rules().stress;
        let mut tilt = [0; Activity::ALL.len()];
        let mut add = |tilts: &Tilts, level: i32| {
            for &(activity, weight) in tilts {
                // Over `tilt_per` at the end, so that two light feelings count for what they are.
                tilt[activity] += weight * level;
            }
        };
        for (tilts, &felt) in tuning.tilts.iter().zip(&self.feelings) {
            if felt > 0 {
                add(tilts, felt.into());
            }
        }
        if let Some((extreme, ..)) = self.griefs.first().and_then(|_| self.extreme()) {
            add(&rules().mourning.extremes[extreme as usize].tilt, 255);
        }
        self.coping = None;
        if self.stress >= tuning.cope_from {
            let (coping, drawn) = self.cope();
            add(&tuning.coping[coping as usize].tilt, drawn.clamp(0, 255));
            self.coping = Some(coping);
        }
        // Most of a week is not tilted at all.
        tilt.map(|sum| match sum {
            0 => 0,
            _ => nearest(sum, tuning.tilt_per),
        })
    }

    /// What draws them the most, and how strongly.
    fn cope(&self) -> (Coping, i32) {
        let drawn = |coping: Coping| {
            let way = &rules().stress.coping[coping as usize];
            let pull = way.pull.iter().map(|&(level, percent)| {
                percent
                    * i32::from(match level {
                        Level::Of(side) => self.character[side as usize],
                        Level::Felt(feeling) => self.feelings[feeling as usize],
                    })
            });
            way.base + nearest(pull.sum(), 100)
        };
        let ways = Coping::ALL.map(|coping| (coping, drawn(coping)));
        // The last of the best, from the end: the first listed.
        let best = ways.into_iter().rev().max_by_key(|&(_, drawn)| drawn);
        best.expect("there are ways")
    }
}

/// `a / b` to the nearest whole, halves away from zero; `b` is positive.
fn nearest(a: i32, b: i32) -> i32 {
    (a + a.signum() * b / 2) / b
}
