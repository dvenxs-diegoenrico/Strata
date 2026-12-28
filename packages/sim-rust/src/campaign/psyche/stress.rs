//! What feelings do to a person's week. On their own day, before they choose what to do, feelings
//! fade, what is left of them weighs on them (stress) or lightens the load, and both tilt the
//! choice (`people::choose`): each feeling in its way, and heavy stress towards whatever each person
//! copes with. Whoever carries more than they can bear breaks, once in a long while: a crisis, told
//! in the chronicle with the memory behind it. Every number is in the data (`rules/strain.rs`).
use super::rules::{rules, Level, Tilts};
use super::*;

/// The most stress there is.
pub(super) const MOST: u16 = 1_000;

/// What each activity gains or loses in a week's choice, by its place in `Activity::ALL`.
pub(in super::super) type Tilt = [i32; Activity::ALL.len()];

/// The tilt of what cannot be done at all this week, however much it would suit.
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

/// How someone breaks, and what comes of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crisis {
    /// They can do nothing but rest for a season.
    Collapse,
    TurnToGod,
    LossOfFaith,
    /// Never to forgive someone.
    Vow,
    /// They come out of it stronger.
    SecondWind,
}

impl Crisis {
    pub const ALL: [Self; 5] = [
        Self::Collapse,
        Self::TurnToGod,
        Self::LossOfFaith,
        Self::Vow,
        Self::SecondWind,
    ];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        ["collapse", "turnToGod", "lossOfFaith", "vow", "secondWind"][self as usize]
    }
}

/// What the chronicle says of a crisis of the first of these people, sworn against the last.
fn tell(world: &World, crisis: Crisis, actors: &[usize]) -> String {
    let mut text = rules().crises.kinds[crisis as usize].text.clone();
    for (slot, id) in ["{nombre}", "{otro}"].into_iter().zip(actors) {
        text = text.replace(slot, &world.people[*id].name(*id));
    }
    text
}

impl Campaign {
    /// The crisis an event told; `None` for a change of character and for anything else.
    pub fn crisis_told(&self, world: &World, event: usize) -> Option<Crisis> {
        let event = self.event(event)?;
        if event.kind != EventKind::Feeling {
            return None;
        }
        let mut kinds = Crisis::ALL.into_iter();
        kinds.find(|&crisis| tell(world, crisis, &event.actors) == event.text)
    }

    /// A person's week begins: what they feel fades and weighs on them, and says how it tilts what
    /// they are about to choose. All zeros with the layer off.
    pub(in super::super) fn psyche_week(&mut self, world: &World, person: usize) -> Tilt {
        if !self.psyche.on {
            return [0; Activity::ALL.len()];
        }
        let lonely = self.has_nobody(world, person);
        let last = self.lives[person].activity;
        let mind = &mut self.psyche.minds[person];
        mind.calm_down();
        if lonely {
            let felt = &mut mind.feelings[Feeling::Loneliness as usize];
            *felt = felt.saturating_add(rules().stress.lonely);
        }
        mind.weigh(last);
        let mut tilt = mind.lean();
        self.break_down(world, person);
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

    /// Whoever can bear no more breaks over the worst of what they remember. Someone with nothing
    /// of the kind to remember goes on: a crisis always has a cause. So does a child.
    fn break_down(&mut self, world: &World, person: usize) {
        let crises = &rules().crises;
        let mind = &self.psyche.minds[person];
        let resilience = u16::from(mind.character[Disposition::Resilience as usize]);
        if mind.stress < crises.base + crises.per_resilience * resilience {
            return;
        }
        if world.people[person].age(self.day / DAYS_PER_MONTH) < crises.from_age {
            return;
        }
        let last = mind.crisis.map(|(_, event)| self.events[event].day);
        if last.is_some_and(|day| self.day < day + crises.quiet_days) {
            return;
        }
        let Some(worst) = mind.heaviest_burden() else {
            return;
        };
        let Memory { event, blame, .. } = mind.memories[worst];
        let foe = match blame {
            Blame::Person(peer) if world.people[peer].died.is_none() => Some(peer),
            _ => None,
        };
        let fits = |crisis: Crisis| {
            let mut from = crises.kinds[crisis as usize].from.iter();
            from.all(|&(side, level)| mind.character[side as usize] >= level)
        };
        let crisis = if fits(Crisis::LossOfFaith) && blame == Blame::God {
            Crisis::LossOfFaith
        } else if fits(Crisis::TurnToGod) && mind.coping == Some(Coping::Pray) {
            Crisis::TurnToGod
        } else if fits(Crisis::Vow) && foe.is_some() {
            Crisis::Vow
        } else if fits(Crisis::SecondWind) {
            Crisis::SecondWind
        } else {
            Crisis::Collapse
        };
        let foe = foe.filter(|_| crisis == Crisis::Vow);
        let kind = &crises.kinds[crisis as usize];
        let actors: Vec<usize> = std::iter::once(person).chain(foe).collect();
        let text = tell(world, crisis, &actors);
        let town = world.people[person].town;
        let told = self.event_add(EventKind::Feeling, Some(town), &actors, Some(event), text);
        let mind = &mut self.psyche.minds[person];
        mind.crisis = Some((crisis, told));
        mind.stress = match crisis {
            Crisis::SecondWind => 0,
            _ => mind.stress / 2,
        };
        for &(side, by) in &kind.bend {
            let level = &mut mind.character[side as usize];
            *level = (i32::from(*level) + by).clamp(0, 255) as u8;
        }
        // The crisis tells what it changed, so nothing else is said to have done it later.
        mind.mark(person, told, &mut Vec::new());
        if crisis == Crisis::Collapse {
            mind.resting = crises.collapse_weeks;
        }
        if let Some(foe) = foe {
            mind.memories[worst].formative = true;
            self.never_forgive(person, foe, event);
        }
    }
}

impl Mind {
    /// Every feeling loses something, more in the resilient. This, with what people are used to
    /// (`appraise.rs`), is how fortune and misfortune fade into the ordinary.
    fn calm_down(&mut self) {
        if self.feelings == [0; 10] {
            return;
        }
        let tuning = &rules().stress;
        let resilience = i32::from(self.character[Disposition::Resilience as usize]);
        let faithful = self.character[Disposition::Devotion as usize] >= tuning.comfort_from;
        for (i, felt) in self.feelings.iter_mut().enumerate() {
            if *felt == 0 {
                continue;
            }
            let fades = nearest(i32::from(tuning.fade[i]) * (100 + resilience - 128), 100).max(1);
            let comfort = if faithful { tuning.comfort[i] } else { 0 };
            *felt = (i32::from(*felt) - fades - i32::from(comfort)).max(0) as u8;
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
        let change = nearest(sum(&tuning.burdens), tuning.burden_per)
            - nearest(sum(&tuning.reliefs), tuning.relief_per)
            - tuning.always
            - if rested { tuning.rest } else { 0 };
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
        self.coping = None;
        if self.stress >= tuning.cope_from {
            let (coping, drawn) = self.cope();
            add(&tuning.coping[coping as usize].tilt, drawn.clamp(0, 255));
            self.coping = Some(coping);
        }
        if tilt != [0; Activity::ALL.len()] {
            tilt = tilt.map(|sum| nearest(sum, tuning.tilt_per));
        }
        tilt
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

    /// The memory that weighs the most of those that hurt, the oldest of two as heavy. A wedding
    /// may weigh more, and breaks nobody.
    fn heaviest_burden(&self) -> Option<usize> {
        let burdens = &rules().stress.burdens;
        (0..self.memories.len())
            .rev()
            .filter(|&i| burdens.contains(&self.memories[i].feeling))
            .max_by_key(|&i| self.memories[i].weight)
    }
}

/// `a / b` to the nearest whole, halves away from zero; `b` is positive.
fn nearest(a: i32, b: i32) -> i32 {
    (a + a.signum() * b / 2) / b
}
