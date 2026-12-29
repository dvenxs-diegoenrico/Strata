//! What breaks whoever carries more than they can bear, once in a long while, and what comes of it.
//! What they break into comes from who they are and what they carry now, never from dice: of the
//! kinds in the order of the data (`rules/strain.rs`), the first that fits and is not what happened
//! to them the last time. Whoever has collapsed twice does not a third time, unless a heavy blow has
//! just fallen on them: they come to terms with what they carry or harden, and those burdens never
//! break them again. Each crisis is told in the chronicle with what is behind it.
use super::rules::{rules, Breaking};
use super::ties::is_family;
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

/// How somebody's collapses stand (`Mind::fall`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Fall {
    /// Their collapses up to the end of their story.
    times: u8,
    /// They have come to terms or hardened: from then on it takes a heavy blow to break them, and
    /// they do not collapse twice in a row.
    ended: bool,
    /// They have turned to God, and have not lost their faith since.
    turned: bool,
}

/// What somebody breaks over.
struct Over {
    /// Which of their memories, if it is one, and the event the crisis comes from.
    memory: Option<usize>,
    event: usize,
    /// Whom it is with, for a vow and a reconciliation.
    other: Option<usize>,
}

/// What the chronicle says of a crisis of the first of these people, with the last.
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

    /// Whoever can bear no more breaks. Someone with nothing left to remember that hurts goes on: a
    /// crisis always has a cause. So does a child.
    pub(super) fn break_down(&mut self, world: &World, person: usize) {
        let crises = &rules().crises;
        let mind = &self.psyche.minds[person];
        let resilience = u16::from(mind.character[Disposition::Resilience as usize]);
        if mind.stress < crises.base + crises.per_resilience * resilience {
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
        if let Some((crisis, over)) = self.breaks_into(world, person, age, worst) {
            self.go_through(world, person, crisis, &over);
        }
    }

    /// The first kind that fits and is not the last they had, if there is another; and, in place of
    /// a third collapse over the same burdens, how their story ends. After that, if all that is left
    /// is to collapse again, they bear it: `None`.
    fn breaks_into(
        &self,
        world: &World,
        person: usize,
        age: u32,
        worst: usize,
    ) -> Option<(Crisis, Over)> {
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
        if chosen.0 != Crisis::Collapse || times < COLLAPSES {
            return Some(chosen);
        }
        if ended {
            return (last != Some(Crisis::Collapse)).then_some(chosen);
        }
        if times == COLLAPSES {
            if let Some(fresh) = mind.heaviest(|memory| memory.is_fresh(self.day)) {
                let event = mind.memories[fresh].latest.event;
                let over = Over {
                    memory: Some(fresh),
                    event,
                    other: None,
                };
                return Some((Crisis::Collapse, over));
            }
        }
        let mut ends = crises.endings.iter().copied();
        let end = ends.find(|&end| suits(end)).expect("an end for anyone");
        Some((end, chosen.1))
    }

    /// What somebody would break over in that way, when they carry something for it.
    fn over(&self, world: &World, person: usize, crisis: Crisis, worst: usize) -> Option<Over> {
        let mind = &self.psyche.minds[person];
        let of = |memory: usize| Over {
            memory: Some(memory),
            event: mind.memories[memory].event,
            other: None,
        };
        let fits = match crisis {
            Crisis::Vow => {
                let (memory, other, event) = self.resented(world, person)?;
                return Some(Over {
                    memory: Some(memory),
                    event,
                    other: Some(other),
                });
            }
            Crisis::Reconciliation => return self.estranged(world, person),
            Crisis::GivingUp => return mind.heaviest(Memory::is_failure).map(of),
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

    /// Of what they know of a wrong (the event itself, what brought it, or the suspicion that came
    /// of the theft behind it), the first that names them both, or else whoever did it. The guards'
    /// sentence does not name the robbed, and whoever reads of a vow has to find the two there.
    fn that_names(
        &self,
        world: &World,
        person: usize,
        wrong: usize,
        other: usize,
    ) -> Option<usize> {
        // The number that ends a name could be the start of another's.
        let says = |event: &Event, who: usize| {
            let name = world.people[who].name(who);
            let mut after = event.text.split(&name).skip(1);
            after.any(|rest| !rest.starts_with(|next: char| next.is_ascii_digit()))
        };
        let tells = |event: &&Event| says(event, other) && self.known(person, event.id).is_some();
        // A name nobody saw is not learnt by following causes back (`Campaign::blame`).
        let hidden = |event: &Event| matches!(event.kind, EventKind::Crime | EventKind::Choice);
        let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
        let chain = || {
            let steps = rules().appraisal.cause_steps;
            std::iter::successors(Some(&self.events[wrong]), next).take(1 + steps)
        };
        let theft = chain().find(|event| event.kind == EventKind::Crime);
        let talk = theft.into_iter().flat_map(|theft| {
            let week = self.events[theft.id..].iter();
            week.take_while(|event| event.day <= theft.day + DAYS_PER_WEEK)
                .filter(|event| event.kind == EventKind::Rumor && event.cause == Some(theft.id))
        });
        let told = chain().filter(|event| event.id == wrong || !hidden(event));
        let named: Vec<&Event> = told.chain(talk).filter(tells).collect();
        let both = named.iter().find(|event| says(event, person));
        both.or(named.first()).map(|event| event.id)
    }

    /// The heaviest wrong somebody alive did to them, while it still angers them, who it was and
    /// the event that says so. Nobody swears twice against the same one, nor against whom they
    /// cannot know it was.
    fn resented(&self, world: &World, person: usize) -> Option<(usize, usize, usize)> {
        let mind = &self.psyche.minds[person];
        if mind.feelings[Feeling::Anger as usize] < rules().crises.felt_from {
            return None;
        }
        let whose = |memory: &Memory| match memory.blame {
            Blame::Person(other) => (world.people[other].died.is_none()
                && !mind.has_sworn(other)
                && self.known(person, memory.event).is_some())
            .then(|| Some((other, self.that_names(world, person, memory.event, other)?)))
            .flatten(),
            _ => None,
        };
        let memory = mind.heaviest(|memory| whose(memory).is_some())?;
        let (other, told) = whose(&mind.memories[memory])?;
        Some((memory, other, told))
    }

    /// Of their family or their old friends alive who have done them a wrong they know of, the one
    /// they think the worst of, and that wrong: there is nothing to forgive the others.
    fn estranged(&self, world: &World, person: usize) -> Option<Over> {
        let mind = &self.psyche.minds[person];
        let wrong = |other: usize| {
            let by_them = |memory: &Memory| {
                memory.blame == Blame::Person(other) && self.known(person, memory.event).is_some()
            };
            let memory = mind.heaviest(by_them);
            let event = memory.map(|memory| mind.memories[memory].event);
            let event = event.or_else(|| self.wronged_by(person, other))?;
            Some(Over {
                memory,
                event: self.that_names(world, person, event, other)?,
                other: Some(other),
            })
        };
        let turned = self.lives[person].opinions.iter();
        let turned = turned.filter(|&&(other, opinion)| {
            opinion < 0
                && world.people[other].died.is_none()
                && !mind.has_sworn(other)
                && (is_family(world, person, other) || self.were_friends(person, other))
        });
        let mut turned: Vec<(i8, usize)> = turned.map(|&(other, by)| (by, other)).collect();
        turned.sort_unstable();
        turned.into_iter().find_map(|(_, other)| wrong(other))
    }

    /// They break: what is told of it, and what it leaves in them.
    fn go_through(&mut self, world: &World, person: usize, crisis: Crisis, over: &Over) {
        let crises = &rules().crises;
        let kind = &crises.kinds[crisis as usize];
        let actors: Vec<usize> = std::iter::once(person).chain(over.other).collect();
        let text = tell(world, crisis, &actors);
        let town = world.people[person].town;
        let told = self.event_add(
            EventKind::Feeling,
            Some(town),
            &actors,
            Some(over.event),
            text,
        );
        let mind = &mut self.psyche.minds[person];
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
            }
            Crisis::Acceptance | Crisis::Hardening => {
                mind.fall.ended = true;
            }
            Crisis::GivingUp => mind.settle(Memory::is_failure),
            Crisis::Vow | Crisis::Reconciliation => {
                let other = over.other.expect("somebody else");
                let theirs = |memory: &Memory| memory.blame == Blame::Person(other);
                if crisis == Crisis::Reconciliation {
                    mind.settle(theirs);
                    self.forgive(person, other, told);
                } else if let Some(memory) = over.memory {
                    mind.memories[memory].formative = true;
                    mind.memories[memory].sworn = true;
                    self.never_forgive(person, other, over.event);
                }
            }
            Crisis::LossOfFaith => mind.fall.turned = false,
            // They leave behind what brought them to it.
            Crisis::TurnToGod | Crisis::SecondWind => {
                mind.fall.turned |= crisis == Crisis::TurnToGod;
                if let Some(memory) = over.memory {
                    mind.memories[memory].settled = true;
                    mind.tally();
                }
            }
        }
        let mind = &mut self.psyche.minds[person];
        if mind.fall.ended {
            mind.settle(|_| true);
        }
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
    /// Whether it has befallen them, or befallen them again, within the year, and it was a heavy blow
    /// by itself, however much it had piled up before.
    fn is_fresh(&self, day: u32) -> bool {
        self.latest.amount >= rules().crises.heavy_from && self.latest.day + DAYS_PER_YEAR > day
    }

    /// What they failed at themselves: passed over, a rank or a seat lost, a disgrace.
    fn is_failure(&self) -> bool {
        self.role == Role::Subject
            && (self.feeling == Feeling::Shame
                || matches!(self.kind, EventKind::Career | EventKind::Politics))
    }
}

impl Mind {
    /// The memory that weighs the most of those that hurt and still can, the oldest of two as heavy.
    /// A wedding may weigh more, and breaks nobody. After the end of a story, only a fresh blow.
    fn heaviest_burden(&self, day: u32) -> Option<usize> {
        self.heaviest(|memory| !self.fall.ended || memory.is_fresh(day))
    }

    fn heaviest(&self, of: impl Fn(&Memory) -> bool) -> Option<usize> {
        (0..self.memories.len())
            .rev()
            .filter(|&i| {
                let memory = &self.memories[i];
                memory.is_burden() && !memory.settled && of(memory)
            })
            .max_by_key(|&i| self.memories[i].weight)
    }

    fn has_sworn(&self, against: usize) -> bool {
        let mut memories = self.memories.iter();
        memories.any(|memory| memory.sworn && memory.blame == Blame::Person(against))
    }

    /// These burdens weigh no more, though they stay remembered.
    fn settle(&mut self, of: impl Fn(&Memory) -> bool) {
        for memory in &mut self.memories {
            memory.settled |= memory.is_burden() && of(memory);
        }
        self.tally();
    }
}
