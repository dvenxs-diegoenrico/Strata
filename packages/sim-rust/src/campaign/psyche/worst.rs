//! The rarest end. When an extreme of mourning has lasted years, somebody has collapsed more than
//! once, a new blow falls and they can bear no more, whoever of their family is in town or is a
//! friend stays with them, and it begins to lift. For whoever has nobody, their page says so
//! (`Mind::alone_since`), and somebody who comes week after week from then on is enough too
//! (`Mind::company`), however little they knew each other. Only an adult with whom nobody was in
//! all those weeks takes their own life. There are no dice in it, nor any order or answer that
//! brings it about, and the chronicle says that it happened and nothing more.
use super::mourning::LIFTED_BY_COMPANY;
use super::rules::rules;
use super::*;

/// The tone of a death by one's own hand (`EventKind::Death`), and of whoever stayed
/// (`EventKind::Feeling`).
const BY_THEIR_OWN: i8 = -1;
const STAYED: i8 = 1;

/// Somebody who has been with a person in their worst weeks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Company {
    pub(super) who: usize,
    /// In how many weeks, with no long gap between them.
    pub(super) times: u32,
    pub(super) day: u32,
}

/// Who is left to somebody in their town.
enum Near {
    /// Old enough to stay with them.
    Someone(usize),
    /// Only children.
    Little,
    Nobody,
}

impl Campaign {
    /// Whether this is one of somebody's worst weeks, and so not one to break in: what comes of it
    /// comes here.
    pub(super) fn worst_days(&mut self, world: &World, person: usize) -> bool {
        let Some(loss) = self.at_their_worst(world, person) else {
            self.psyche.minds[person].not_alone();
            return false;
        };
        let near = self.who_is_near(world, person);
        let day = self.day;
        let mind = &mut self.psyche.minds[person];
        match near {
            Near::Someone(who) => {
                mind.not_alone();
                self.stay_with(world, person, who, loss);
                true
            }
            Near::Little => {
                mind.not_alone();
                false
            }
            Near::Nobody => {
                let since = *mind.alone_since.get_or_insert(day);
                if day >= since + rules().mourning.worst.warn_days {
                    self.psyche.partings.push((person, loss));
                }
                true
            }
        }
    }

    /// The loss behind it, when everything that takes somebody there holds.
    fn at_their_worst(&self, world: &World, person: usize) -> Option<usize> {
        let rule = &rules().mourning.worst;
        let mind = &self.psyche.minds[person];
        let (_, grief, told) = mind.extreme()?;
        let holds = world.people[person].age(self.day / DAYS_PER_MONTH) >= rule.from_age
            && self.day >= self.events[told].day + rule.after
            && mind.collapses() >= rule.collapses
            && mind.stress >= mind.breaking_point()
            && mind.has_fresh_blow(self.day);
        holds.then_some(grief.event)
    }

    /// Whether they can bear no more and nobody is left to them: what their page says.
    pub(super) fn is_alone(&self, world: &World, person: usize) -> bool {
        let gone = world.people[person].died.is_some();
        self.psyche.minds[person].alone_since.is_some()
            && (gone || matches!(self.who_is_near(world, person), Near::Nobody))
    }

    /// Two people have done something good together: in somebody's worst weeks it counts, whichever
    /// of the two went to see the other.
    pub(in super::super) fn kept_company(&mut self, one: usize, other: usize) {
        let day = self.day;
        for (person, who) in [(one, other), (other, one)] {
            if let Some(mind) = self.psyche.minds.get_mut(person) {
                mind.accompany(who, day);
            }
        }
    }

    /// Whether somebody has been with a person in these weeks as often as it takes.
    fn has_come(&self, person: usize, who: usize) -> bool {
        let rule = &rules().mourning.worst;
        let mut company = self.psyche.minds[person].company.iter();
        company.any(|one| {
            one.who == who && one.times >= rule.visits && self.day <= one.day + rule.visits_within
        })
    }

    fn who_is_near(&self, world: &World, person: usize) -> Near {
        let town = world.people[person].town;
        let home = self.lives[person].household;
        let friend = rules().appraisal.friend;
        let good = rules().mourning.worst.good_from;
        let dear = world.living.iter().copied().filter(|&who| {
            if who == person || world.people[who].town != town {
                return false;
            }
            let theirs = self.opinion(who, person);
            // Whoever thinks ill of them does not stay. What nobody has written down is not ill.
            if theirs.is_some_and(|by| by < good) {
                return false;
            }
            is_close_kin(world, person, who)
                || self.has_come(person, who)
                || (theirs.is_some_and(|by| by >= friend)
                    && self.dear(world, person, who).is_some())
        });
        let grown = |&who: &usize| {
            world.people[who].age(self.day / DAYS_PER_MONTH) >= rules().mourning.worst.stays_from
        };
        let dear: Vec<usize> = dear.collect();
        let stays = dear.iter().copied().filter(grown);
        // Whoever has been coming, then of their own home, then whoever thinks the best of them.
        let best = stays.max_by_key(|&who| {
            let theirs = self.opinion(who, person).unwrap_or(0);
            let same = self.lives[who].household == home;
            let came = self.has_come(person, who);
            (came, same, theirs, std::cmp::Reverse(who))
        });
        match best {
            Some(who) => Near::Someone(who),
            None if dear.is_empty() => Near::Nobody,
            None => Near::Little,
        }
    }

    fn stay_with(&mut self, world: &World, person: usize, who: usize, loss: usize) {
        let name = |id: usize| world.people[id].name(id);
        let rule = &rules().mourning.worst;
        let text = rule.stayed.replace("{nombre}", &name(person));
        let text = text.replace("{otro}", &name(who));
        let town = world.people[person].town;
        let people = (town, &[person, who][..]);
        let told = self.tell_inner(InnerNews::Stayed, people, Some(loss), text);
        self.psyche_tone(told, STAYED);
        self.psyche.mourning.stayed += 1;
        let mind = &mut self.psyche.minds[person];
        mind.stress = (u32::from(mind.stress) * rule.load / 100) as u16;
        self.lift_old_mourning(world, person, (told, LIFTED_BY_COMPANY));
    }

    /// With the other deaths of the day, before anything of the evening asks who is left: an
    /// ordinary death for every rule but this one.
    pub(in super::super) fn psyche_partings(&mut self, world: &mut World) {
        for (person, loss) in std::mem::take(&mut self.psyche.partings) {
            // Somebody may have come this very day, or been won over.
            let alone = matches!(self.who_is_near(world, person), Near::Nobody);
            if world.people[person].died.is_none() && alone {
                self.psyche.mourning.lost += 1;
                self.die(world, person, DeathCause::Suicide, Some(loss));
            }
        }
    }

    #[cfg(test)]
    pub(in super::super) fn psyche_will_part(&mut self, person: usize, loss: usize) {
        self.psyche.partings.push((person, loss));
    }

    /// Nobody feels anything, as long after.
    #[cfg(test)]
    pub(in super::super) fn psyche_calm(&mut self) {
        for mind in &mut self.psyche.minds {
            mind.feelings = [0; 10];
        }
    }

    #[cfg(test)]
    pub(in super::super) fn psyche_feel_all(&mut self, feeling: Feeling, amount: u8) {
        for mind in &mut self.psyche.minds {
            mind.feelings[feeling as usize] = amount;
        }
    }

    /// How many memories everybody has with what they weigh, and how many mournings, lifted or not.
    #[cfg(test)]
    pub(in super::super) fn psyche_marks(&self) -> Vec<(Vec<u8>, usize, usize)> {
        let minds = self.psyche.minds.iter();
        let marks = minds.map(|mind| {
            let lifted = mind.griefs.iter().filter(|grief| grief.lifted.is_some());
            let weights = mind.memories.iter().map(|memory| memory.weight);
            (weights.collect(), mind.griefs.len(), lifted.count())
        });
        marks.collect()
    }

    #[cfg(test)]
    pub(in super::super) fn psyche_griefs(&self, person: usize) -> usize {
        self.psyche.minds[person].griefs.len()
    }

    /// What the chronicle says of a death.
    pub(in super::super) fn death_told(&self, name: &str, cause: DeathCause) -> String {
        match cause {
            DeathCause::Suicide => rules().mourning.worst.text.replace("{nombre}", name),
            _ => format!("{name} falleció por {}.", cause.name()),
        }
    }

    /// What will be asked of a death when it is judged: who ruled when it came; and those whom
    /// somebody leaves by their own hand feel it as no other (`appraisals`).
    pub(in super::super) fn mark_death(&mut self, town: usize, death: usize, cause: DeathCause) {
        if !self.psyche.on {
            return;
        }
        if let Some(seat) = self.seat(town) {
            self.psyche.rulers.insert(death, seat.ruler);
        }
        if cause == DeathCause::Suicide {
            self.psyche_tone(death, BY_THEIR_OWN);
        }
    }
}

/// Partner, parents, children, brothers and sisters, grandparents and grandchildren.
fn is_close_kin(world: &World, person: usize, who: usize) -> bool {
    let parents = |id: usize| world.people[id].parents.into_iter().flatten();
    let comes_from = |id: usize, elder: usize| {
        parents(id).any(|parent| parent == elder || parents(parent).any(|of| of == elder))
    };
    world.people[person].partner == Some(who)
        || comes_from(person, who)
        || comes_from(who, person)
        || parents(person).any(|parent| parents(who).any(|of| of == parent))
}

impl Mind {
    /// Their worst weeks are over, or somebody is with them: who came, and since when they were
    /// alone, is asked no more.
    fn not_alone(&mut self) {
        self.alone_since = None;
        self.company.clear();
    }

    /// Once a week at most, and from the start again after too long without coming.
    fn accompany(&mut self, who: usize, day: u32) {
        if self.alone_since.is_none() {
            return;
        }
        let within = rules().mourning.worst.visits_within;
        self.company.retain(|one| day <= one.day + within);
        match self.company.iter_mut().find(|one| one.who == who) {
            Some(one) if day < one.day + DAYS_PER_WEEK => {}
            Some(one) => (one.times, one.day) = (one.times + 1, day),
            None => self.company.push(Company { who, times: 1, day }),
        }
    }
}
