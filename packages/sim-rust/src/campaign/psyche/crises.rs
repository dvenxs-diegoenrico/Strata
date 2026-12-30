//! What breaks whoever carries more than they can bear, once in a long while, and what comes of it.
//! What they break into comes from who they are and what they carry now, never from dice: of the
//! kinds in the order of the data (`rules/strain.rs`), the first that fits and is not what happened
//! to them the last time. Whoever has collapsed twice does not a third time, unless a heavy blow has
//! just fallen on them: they come to terms with what they carry or harden, and those burdens never
//! break them again. Another such blow can: each collapse lowers what they can bear, and how heavy such a
//! blow has to be, until years of calm give it back. Each crisis is told in the chronicle with what is behind it.
use super::mourning::LIFTED_BY_TERMS;
use super::rules::{rules, Breaking};
use super::*;

/// How often somebody collapses before their story ends, and once more if a heavy blow has just
/// fallen on them.
const COLLAPSES: u8 = 2;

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
    /// They forgive someone of their own.
    Reconciliation,
    /// They want no more what they failed at.
    GivingUp,
    /// The two ends of a story of collapses: they learn to live with it, or feel less.
    Acceptance,
    Hardening,
}

impl Crisis {
    pub const ALL: [Self; 9] = [
        Self::Collapse,
        Self::TurnToGod,
        Self::LossOfFaith,
        Self::Vow,
        Self::SecondWind,
        Self::Reconciliation,
        Self::GivingUp,
        Self::Acceptance,
        Self::Hardening,
    ];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        [
            "collapse",
            "turnToGod",
            "lossOfFaith",
            "vow",
            "secondWind",
            "reconciliation",
            "givingUp",
            "acceptance",
            "hardening",
        ][self as usize]
    }

    /// Whether it is something between two people, and so told with both names.
    pub(super) fn names_another(self) -> bool {
        matches!(self, Self::Vow | Self::Reconciliation)
    }
}

/// What an `EventKind::Feeling` tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InnerNews {
    /// Their character is no longer what it was.
    Change,
    Crisis(Crisis),
    /// A long mourning came to an extreme, or out of it.
    Mourning,
    /// Somebody stayed with them in their worst days.
    Stayed,
}

/// How somebody's collapses stand (`Mind::fall`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Fall {
    /// Their collapses up to the end of their story.
    pub(super) times: u8,
    /// They have come to terms or hardened: from then on it takes a heavy blow to break them.
    pub(super) ended: bool,
    /// And it was by hardening: calm gives them back less.
    pub(super) hardened: bool,
    /// They have turned to God, and have not lost their faith since.
    pub(super) turned: bool,
    /// What the collapses have worn away of what they can bear, until calm gives it back.
    pub(super) worn: u16,
}

/// What somebody breaks over.
pub(super) struct Over {
    /// Which of their memories, if it is one, and the event the crisis comes from.
    pub(super) memory: Option<usize>,
    pub(super) event: usize,
    /// Whom it is with, for a vow and a reconciliation.
    pub(super) other: Option<usize>,
    /// Whose death it is for, when a mourning comes to it (`extremes.rs`).
    pub(super) mourned: Option<usize>,
}

/// What the chronicle says of a crisis of the first of these people, with the last.
fn tell(world: &World, crisis: Crisis, actors: &[usize], mourned: Option<usize>) -> String {
    if let (Crisis::Vow, [person, other], Some(dead)) = (crisis, actors, mourned) {
        let name = |id: usize| world.people[id].name(id);
        let text = rules().mourning.vow.replace("{nombre}", &name(*person));
        let text = text.replace("{culpable}", &name(*other));
        return text.replace("{otro}", &name(dead));
    }
    let mut text = rules().crises.kinds[crisis as usize].text.clone();
    for (slot, id) in ["{nombre}", "{otro}"].into_iter().zip(actors) {
        text = text.replace(slot, &world.people[*id].name(*id));
    }
    text
}

impl Campaign {
    /// What an event told of somebody's inner life, as it was marked when it was told; `None` for
    /// anything else.
    pub fn inner_news(&self, event: usize) -> Option<InnerNews> {
        self.psyche.news.get(&event).copied()
    }

    /// The crisis an event told; `None` for a change of character and for anything else.
    pub fn crisis_told(&self, event: usize) -> Option<Crisis> {
        match self.inner_news(event) {
            Some(InnerNews::Crisis(crisis)) => Some(crisis),
            _ => None,
        }
    }

    /// Tells something of somebody's inner life, and marks what it is.
    pub(super) fn tell_inner(
        &mut self,
        news: InnerNews,
        (town, actors): (usize, &[usize]),
        cause: Option<usize>,
        text: String,
    ) -> usize {
        let told = self.event_add(EventKind::Feeling, Some(town), actors, cause, text);
        self.psyche.news.insert(told, news);
        told
    }

    /// Whoever can bear no more breaks. Someone with nothing left to remember that hurts goes on: a
    /// crisis always has a cause. So does a child.
    pub(super) fn break_down(&mut self, world: &World, person: usize) {
        let crises = &rules().crises;
        let mind = &self.psyche.minds[person];
        if mind.stress < mind.breaking_point() {
            return;
        }
        let age = world.people[person].age(self.day / DAYS_PER_MONTH);
        if age < crises.from_age {
            return;
        }
        let last = mind.crisis.map(|(_, event)| self.events[event].day);
        if last.is_some_and(|day| self.day < day + crises.quiet_days) {
            return;
        }
        let Some(worst) = mind.heaviest_burden(self.day) else {
            return;
        };
        let (crisis, over) = self.breaks_into(world, person, age, worst);
        self.go_through(world, person, crisis, &over);
    }

    /// How long it is since they last broke, if they have.
    pub(super) fn days_since_crisis(&self, person: usize) -> Option<u32> {
        let (_, told) = self.psyche.minds[person].crisis?;
        Some(self.day - self.events[told].day)
    }

    /// The first kind that fits and is not the last they had, if there is another; and, in place of
    /// a third collapse over the same burdens, how their story ends. After that only a new blow breaks
    /// them (`Mind::heaviest_burden`), and then they can collapse too.
    fn breaks_into(&self, world: &World, person: usize, age: u32, worst: usize) -> (Crisis, Over) {
        let crises = &rules().crises;
        let mind = &self.psyche.minds[person];
        let suits = |crisis: Crisis| crises.kinds[crisis as usize].suits(&mind.character, age);
        let last = mind.crisis.map(|(crisis, _)| crisis);
        let mut fitting = crises
            .order
            .iter()
            .filter(|&&crisis| suits(crisis))
            .filter_map(|&crisis| Some((crisis, self.over(world, person, crisis, worst)?)));
        let first = fitting.next().expect("anyone can collapse");
        let chosen = if Some(first.0) == last {
            fitting.next().unwrap_or(first)
        } else {
            first
        };
        let Fall { times, ended, .. } = mind.fall;
        if chosen.0 != Crisis::Collapse || times < COLLAPSES || ended {
            return chosen;
        }
        if times == COLLAPSES {
            if let Some(fresh) = mind.heaviest(|memory| mind.is_struck_by(memory, self.day)) {
                let event = mind.memories[fresh].latest.event;
                let over = Over {
                    memory: Some(fresh),
                    event,
                    other: None,
                    mourned: None,
                };
                return (Crisis::Collapse, over);
            }
        }
        let mut ends = crises.endings.iter().copied();
        let end = ends.find(|&end| suits(end)).expect("an end for anyone");
        (end, chosen.1)
    }

    /// What somebody would break over in that way, when they carry something for it.
    fn over(&self, world: &World, person: usize, crisis: Crisis, worst: usize) -> Option<Over> {
        let mind = &self.psyche.minds[person];
        let of = |memory: usize| Over {
            memory: Some(memory),
            event: mind.memories[memory].event,
            other: None,
            mourned: None,
        };
        let fits = match crisis {
            Crisis::Vow => {
                let (memory, other, event) = self.resented(world, person)?;
                return Some(Over {
                    memory: Some(memory),
                    event,
                    other: Some(other),
                    mourned: None,
                });
            }
            Crisis::Reconciliation => return self.estranged(world, person),
            Crisis::GivingUp => return mind.outranking(self.day, Memory::is_failure).map(of),
            Crisis::LossOfFaith => mind.memories[worst].blame == Blame::God,
            // Whoever prays through it, and the devout whatever they do; once, unless they lose it.
            Crisis::TurnToGod => {
                let devotion = mind.character[Disposition::Devotion as usize];
                !mind.fall.turned
                    && (mind.coping == Some(Coping::Pray) || devotion >= rules().crises.devout_from)
            }
            Crisis::SecondWind | Crisis::Collapse | Crisis::Acceptance | Crisis::Hardening => true,
        };
        // After the end of a story it is the new blow that breaks them, whatever it renewed.
        let mut over = of(worst);
        if mind.fall.ended {
            over.event = mind.memories[worst].latest.event;
        }
        fits.then_some(over)
    }

    /// They break: what is told of it, and what it leaves in them.
    pub(super) fn go_through(
        &mut self,
        world: &World,
        person: usize,
        crisis: Crisis,
        over: &Over,
    ) -> usize {
        let crises = &rules().crises;
        let kind = &crises.kinds[crisis as usize];
        let actors: Vec<usize> = std::iter::once(person).chain(over.other).collect();
        let text = tell(world, crisis, &actors, over.mourned);
        let town = world.people[person].town;
        let news = InnerNews::Crisis(crisis);
        let told = self.tell_inner(news, (town, &actors), Some(over.event), text);
        let mind = &mut self.psyche.minds[person];
        let mourned = mind.carries_a_death();
        mind.crisis = Some((crisis, told));
        mind.stress = (u32::from(mind.stress) * kind.load / 100) as u16;
        for &(side, by) in &kind.bend {
            let level = &mut mind.character[side as usize];
            *level = (i32::from(*level) + by).clamp(0, 255) as u8;
        }
        // The crisis tells what it changed, so nothing else is said to have done it later.
        mind.mark(person, told, &mut Vec::new());
        match crisis {
            Crisis::Collapse => {
                mind.resting = crises.collapse_weeks;
                mind.fall.times = mind.fall.times.saturating_add(1);
                mind.fall.worn = (mind.fall.worn + crises.mark.collapse).min(crises.mark.most);
            }
            // It settles that story; what the collapses took, only calm gives back.
            Crisis::Acceptance | Crisis::Hardening => {
                mind.fall.ended = true;
                mind.fall.hardened = crisis == Crisis::Hardening;
            }
            Crisis::GivingUp => mind.settle(Memory::is_failure),
            Crisis::Vow | Crisis::Reconciliation => {
                let other = over.other.expect("somebody else");
                let theirs = |memory: &Memory| memory.blame == Blame::Person(other);
                if crisis == Crisis::Reconciliation {
                    mind.settle(theirs);
                    self.forgive(person, other, told);
                } else if let Some(memory) = over.memory {
                    mind.memories.change(|memories| {
                        memories[memory].formative = true;
                        memories[memory].sworn = Some(other);
                    });
                    // A death does not say who was behind it: the vow over it does.
                    let why = over.mourned.map_or(over.event, |_| told);
                    self.never_forgive(person, other, why);
                }
            }
            Crisis::LossOfFaith => mind.fall.turned = false,
            // They leave behind what brought them to it.
            Crisis::TurnToGod | Crisis::SecondWind => {
                mind.fall.turned |= crisis == Crisis::TurnToGod;
                if let Some(memory) = over.memory {
                    mind.memories
                        .change(|memories| memories[memory].settled = true);
                }
            }
        }
        let mind = &mut self.psyche.minds[person];
        if mind.fall.ended {
            mind.settle(|_| true);
        }
        // They have come to terms with whom they lost: with everything, or with that death. Whoever
        // only broke, or feels less, has not, though it breaks them no more.
        let terms = match crisis {
            Crisis::Acceptance => true,
            Crisis::SecondWind | Crisis::TurnToGod | Crisis::Reconciliation => {
                mourned && !mind.carries_a_death()
            }
            Crisis::Collapse
            | Crisis::LossOfFaith
            | Crisis::Vow
            | Crisis::GivingUp
            | Crisis::Hardening => false,
        };
        if terms {
            self.lift_mourning(world, person, told, LIFTED_BY_TERMS, 0);
        }
        told
    }
}

impl Breaking {
    /// Whether it is a way for someone of this character and age to break.
    fn suits(&self, character: &[u8; 12], age: u32) -> bool {
        let of = |side: Disposition| character[side as usize];
        let mut any = self.any.iter();
        age >= self.from_age
            && self.from.iter().all(|&(side, level)| of(side) >= level)
            && (self.any.is_empty()
                || any.any(|&(side, [from, to])| (from..=to).contains(&of(side))))
    }
}

impl Memory {
    /// Whether it has befallen them, or befallen them again, within the year.
    fn is_recent(&self, day: u32) -> bool {
        self.latest.day + DAYS_PER_YEAR > day
    }

    /// Whether it is recent and was a heavy blow by itself, however much it had piled up before. A
    /// death in their own home is, however used to them they were; unless it hardly touched them.
    fn is_fresh(&self, day: u32, heavy: u8) -> bool {
        let home = matches!(self.latest.role, Role::Partner | Role::Household);
        let from = if home && self.kind == EventKind::Death {
            rules().memory.keep_from
        } else {
            heavy
        };
        self.latest.amount >= from && self.is_recent(day)
    }

    /// What they failed at themselves: passed over, a rank, a post or a seat lost, a debt or a rent not paid,
    /// a punishment. What is said of them in the street is not.
    fn is_failure(&self) -> bool {
        self.role == Role::Subject
            && match self.kind {
                EventKind::Career | EventKind::Politics => true,
                EventKind::Default | EventKind::Justice | EventKind::Holding => {
                    self.feeling == Feeling::Shame
                }
                _ => false,
            }
    }
}

impl Mind {
    /// The memory that weighs the most of those that hurt and still can, the oldest of two as heavy.
    /// A wedding may weigh more, and breaks nobody. After the end of a story, only a fresh blow.
    fn heaviest_burden(&self, day: u32) -> Option<usize> {
        self.heaviest(|memory| !self.fall.ended || self.is_struck_by(memory, day))
    }

    /// Whether a memory is of a blow of this year heavy enough to break them anew: the more they have
    /// collapsed, the less it takes.
    fn is_struck_by(&self, memory: &Memory, day: u32) -> bool {
        let crises = &rules().crises;
        let less = self.fall.worn * crises.mark.blow_percent / 100;
        let heavy = u16::from(crises.heavy_from).saturating_sub(less) as u8;
        memory.is_fresh(day, heavy.max(rules().memory.keep_from))
    }

    pub(super) fn has_fresh_blow(&self, day: u32) -> bool {
        self.heaviest(|memory| self.is_struck_by(memory, day))
            .is_some()
    }

    pub(super) fn collapses(&self) -> u8 {
        self.fall.times
    }

    /// The load they break at: more in the resilient, less in whoever has collapsed.
    pub(super) fn breaking_point(&self) -> u16 {
        let crises = &rules().crises;
        let resilience = u16::from(self.character[Disposition::Resilience as usize]);
        (crises.base + crises.per_resilience * resilience).saturating_sub(self.fall.worn)
    }

    /// The percent that what they feel weighs on them: the ordinary, until a second collapse.
    pub(super) fn sorer(&self) -> i32 {
        let mark = &rules().crises.mark;
        let beyond = self.fall.worn.saturating_sub(mark.collapse);
        100 + i32::from(beyond) * i32::from(mark.heavier) / 100
    }

    pub(super) fn is_worn(&self) -> bool {
        self.fall.worn > 0
    }

    /// Weeks without breaking give back what the collapses took, and sooner with somebody dear at home.
    pub(super) fn mend(&mut self, since: Option<u32>, dear: bool) {
        let mark = &rules().crises.mark;
        let Some(weeks) = since.map(|days| days / DAYS_PER_WEEK) else {
            return;
        };
        if self.fall.worn > 0 && weeks > 0 && weeks.is_multiple_of(mark.calm_weeks) {
            let back = if dear { mark.dear } else { mark.calm };
            let back = if self.fall.hardened {
                (back * mark.hardened / 100).max(1)
            } else {
                back
            };
            self.fall.worn = self.fall.worn.saturating_sub(back);
        }
    }

    pub(super) fn heaviest(&self, of: impl Fn(&Memory) -> bool) -> Option<usize> {
        (0..self.memories.len())
            .rev()
            .filter(|&i| {
                let memory = &self.memories[i];
                memory.is_burden() && !memory.settled && of(memory)
            })
            .max_by_key(|&i| self.memories[i].weight)
    }

    /// The heaviest of these that is still a memory of some weight, unless something heavier has
    /// befallen them within the year: a fresh loss leaves no place for less.
    pub(super) fn outranking(&self, day: u32, of: impl Fn(&Memory) -> bool) -> Option<usize> {
        let least = rules().memory.keep_from;
        let found = self.heaviest(|memory| memory.weight >= least && of(memory))?;
        let weight = self.memories[found].weight;
        let heavier = |memory: &Memory| memory.weight > weight && memory.is_recent(day);
        self.heaviest(heavier).is_none().then_some(found)
    }

    pub(super) fn has_sworn(&self, against: usize) -> bool {
        let mut memories = self.memories.iter();
        memories.any(|memory| memory.sworn == Some(against))
    }

    /// These burdens weigh no more, though they stay remembered.
    fn settle(&mut self, of: impl Fn(&Memory) -> bool) {
        self.memories.change(|memories| {
            for memory in memories {
                memory.settled |= memory.is_burden() && of(memory);
            }
        });
    }
}
