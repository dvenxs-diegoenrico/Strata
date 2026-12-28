//! What a childhood leaves for later: weeks of learning make reading likelier, and weeks beside a
//! parent at work are a head start in that parent's trade.
use super::*;
use crate::rng::Rng;

/// What a child has gathered so far; it is spent on coming of age.
#[derive(Clone, Debug, Default)]
pub(super) struct Upbringing {
    /// Weeks of learning before the age of reading.
    learned: BTreeMap<usize, u16>,
    /// Weeks at a parent's work, by trade.
    practice: BTreeMap<usize, Vec<(u8, u16)>>,
}

/// The chance of reading after `weeks` of learning. It grows what the school and the home already
/// give, so with neither there is none, and it never passes `most` unless they did alone.
fn reading_chance(rule: &Rules, base: u64, weeks: u16, most: u64) -> u64 {
    let gain = (u64::from(weeks) * rule.read_permille_per_week).min(rule.read_limit);
    base.max((base * (1_000 + gain) / 1_000).min(most))
}

impl Campaign {
    /// Weeks this person has spent at a parent's work, by trade; empty once they have their own.
    pub fn practice(&self, person: usize) -> &[(u8, u16)] {
        self.childhood
            .upbringing
            .practice
            .get(&person)
            .map_or(&[], Vec::as_slice)
    }

    /// The parent with most skill who could take this child to work now, and their trade.
    fn trade_at_home(&self, people: &[Person], child: usize) -> Option<(usize, usize)> {
        let town = people[child].town;
        people[child]
            .parents?
            .into_iter()
            .filter(|&id| people[id].died.is_none() && people[id].town == town)
            .filter_map(|id| self.jobs.get(&id).map(|job| (job, id)))
            .max_by_key(|&(job, id)| (job.skill, std::cmp::Reverse(id)))
            .map(|(job, id)| (id, usize::from(job.track)))
    }

    pub(in super::super) fn may_go_along(&self, world: &World, child: usize) -> bool {
        // The day's own month, as in `grow_up`: a birthday week counts for neither.
        let age = world.people[child].age(self.day / DAYS_PER_MONTH);
        self.childhood.on
            && (rules().along_from_age..lineage::adult_age()).contains(&age)
            && !self.jobs.contains_key(&child)
    }

    /// Whether learning still makes this child likelier to read: they are of an age, and the
    /// school or a parent could teach them.
    pub(in super::super) fn learning_counts(&self, world: &World, child: usize) -> bool {
        self.childhood.on
            && !self.reads(child)
            && self
                .reading_age()
                .is_some_and(|age| world.people[child].age(world.month) < age)
            && self.can_be_taught(world, child)
    }

    /// The week of a child who learns, or who helps out and may go along to a parent's work
    /// (`asked` when the player said so). Its dice are its own.
    pub(in super::super) fn grow_up(
        &mut self,
        people: &[Person],
        rng: &mut Rng,
        id: usize,
        asked: bool,
    ) {
        let rule = rules();
        let age = people[id].age(self.day / DAYS_PER_MONTH);
        match self.lives[id].activity {
            Activity::Learn
                if age >= rule.learn_from_age
                    && self.reading_age().is_some_and(|reads| age <= reads)
                    && !self.reads(id) =>
            {
                *self.childhood.upbringing.learned.entry(id).or_default() += 1;
            }
            Activity::Chore
                if (rule.along_from_age..lineage::adult_age()).contains(&age)
                    && !self.jobs.contains_key(&id) =>
            {
                let goes = roll(rng, 1_000) < rule.along_permille;
                if !(goes || asked) {
                    return;
                }
                let Some((_, track)) = self.trade_at_home(people, id) else {
                    return;
                };
                let known = self.childhood.upbringing.practice.entry(id).or_default();
                match known.iter_mut().find(|(of, _)| usize::from(*of) == track) {
                    Some((_, weeks)) => *weeks += 1,
                    None => known.push((track as u8, 1)),
                }
            }
            _ => {}
        }
    }

    /// The chance of reading of a child who reaches the age, given what school and home give.
    /// Their weeks of learning are spent.
    pub(in super::super) fn schooled(&mut self, id: usize, base: u64, most: u64) -> u64 {
        match self.childhood.upbringing.learned.remove(&id) {
            Some(weeks) => reading_chance(rules(), base, weeks, most),
            None => base,
        }
    }

    /// Skill already gained in a trade beside a parent.
    pub(in super::super) fn head_start(&self, id: usize, track: usize) -> u16 {
        let rule = rules();
        let known = self.practice(id).iter();
        let weeks = known
            .filter(|(of, _)| usize::from(*of) == track)
            .map(|&(_, weeks)| weeks)
            .sum::<u16>();
        weeks
            .saturating_mul(rule.along_skill)
            .min(rule.along_skill_limit)
    }

    /// The trade of the home: the one this person practised most, or else a parent's.
    pub(in super::super) fn home_trade(&self, people: &[Person], id: usize) -> Option<usize> {
        self.practice(id)
            .iter()
            .max_by_key(|&&(track, weeks)| (weeks, std::cmp::Reverse(track)))
            .map(|&(track, _)| usize::from(track))
            .or_else(|| self.trade_at_home(people, id).map(|(_, track)| track))
    }

    /// Childhood is over, by growing up or by dying.
    pub(in super::super) fn end_childhood(&mut self, id: usize) {
        self.childhood.upbringing.learned.remove(&id);
        self.childhood.upbringing.practice.remove(&id);
    }
}

impl World {
    /// The parent who could take this child to work, the one who knows their trade best, and
    /// which trade it is.
    pub fn trade_at_home(&self, child: usize) -> Option<(usize, usize)> {
        self.people.get(child)?;
        self.trade_of_home(self.campaign()?, child)
    }

    /// [`World::trade_at_home`] while the campaign is out of the world.
    pub(in super::super) fn trade_of_home(
        &self,
        campaign: &Campaign,
        child: usize,
    ) -> Option<(usize, usize)> {
        campaign.trade_at_home(&self.people, child)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn learning_helps_only_where_someone_teaches_and_never_past_the_most() {
        let rule = rules();
        let chance = |base, weeks| reading_chance(rule, base, weeks, 950);
        assert_eq!(chance(0, 400), 0, "no school and no reader at home");
        assert_eq!(chance(300, 0), 300);
        assert!(chance(300, 20) > 300 && chance(300, 70) > chance(300, 20));
        assert_eq!(chance(300, 400), chance(300, u16::MAX), "there is a limit");
        assert_eq!(chance(800, 400), 950);
        assert_eq!(chance(1_000, 400), 1_000, "what they had is not taken away");
    }
}
