//! The rarest end. When an extreme of mourning has lasted years, somebody has collapsed more than
//! once, a new blow falls and they can bear no more, whoever is dear to them in town stays with
//! them, and it begins to lift. Only an adult who has nobody at all takes their own life, weeks after
//! their page says how they are (`Mind::alone_since`). There are no dice in it, nor any order or
//! answer that brings it about, and the chronicle says that it happened and nothing more.
use super::mourning::LIFTED_BY_COMPANY;
use super::rules::rules;
use super::*;

/// The tone of a death by one's own hand (`EventKind::Death`), and of whoever stayed
/// (`EventKind::Feeling`).
const BY_THEIR_OWN: i8 = -1;
const STAYED: i8 = 1;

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
            self.psyche.minds[person].alone_since = None;
            return false;
        };
        let near = self.who_is_near(world, person);
        let day = self.day;
        let mind = &mut self.psyche.minds[person];
        match near {
            Near::Someone(who) => {
                mind.alone_since = None;
                self.stay_with(world, person, who, loss);
                true
            }
            Near::Little => {
                mind.alone_since = None;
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

    fn who_is_near(&self, world: &World, person: usize) -> Near {
        let town = world.people[person].town;
        let home = self.lives[person].household;
        let friend = rules().appraisal.friend;
        let rival = rules().appraisal.rival;
        let good = rules().mourning.worst.good_from;
        let dear = world.living.iter().copied().filter(|&who| {
            who != person
                && world.people[who].town == town
                && self.dear(world, person, who).is_some_and(|tie| {
                    match (tie, self.opinion(who, person)) {
                        (ties::Tie::Friend, theirs) => theirs.is_some_and(|by| by >= friend),
                        // Those they live with, and family that still has something to do with them.
                        (_, theirs) if self.lives[who].household == home => {
                            theirs.is_none_or(|by| by > rival)
                        }
                        (_, theirs) => theirs.is_some_and(|by| by >= good),
                    }
                })
        });
        let grown = |&who: &usize| {
            world.people[who].age(self.day / DAYS_PER_MONTH) >= rules().mourning.worst.stays_from
        };
        let dear: Vec<usize> = dear.collect();
        let stays = dear.iter().copied().filter(grown);
        // Of their own home first, then whoever thinks the best of them.
        let best = stays.max_by_key(|&who| {
            let theirs = self.opinion(who, person).unwrap_or(0);
            let same = self.lives[who].household == home;
            (same, theirs, std::cmp::Reverse(who))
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
        self.lift_mourning(world, person, told, LIFTED_BY_COMPANY, 0);
    }

    /// The end of the day, before it is judged: an ordinary death for every rule but this one.
    pub(in super::super) fn psyche_partings(&mut self, world: &mut World) {
        for (person, loss) in std::mem::take(&mut self.psyche.partings) {
            if world.people[person].died.is_none() {
                self.psyche.mourning.lost += 1;
                self.die(world, person, DeathCause::Suicide, Some(loss));
            }
        }
    }

    #[cfg(test)]
    pub(in super::super) fn psyche_will_part(&mut self, person: usize, loss: usize) {
        self.psyche.partings.push((person, loss));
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

    /// Those they leave feel it as no other death (`appraisals`).
    pub(in super::super) fn mark_parting(&mut self, death: usize, cause: DeathCause) {
        if cause == DeathCause::Suicide {
            self.psyche_tone(death, BY_THEIR_OWN);
        }
    }
}
