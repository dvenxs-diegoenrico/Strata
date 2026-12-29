//! What can be asked about the days a town keeps. Read only.
use super::*;

/// What somebody does on a day their town keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPart {
    /// They lost somebody to it.
    Mourns,
    Attends,
    /// They have not heard it yet and will at home.
    Hears,
}

/// How a day stands among the people of its town, of the age to remember.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Remembering {
    pub of: u32,
    pub hold: u32,
    pub lived: u32,
}

impl Campaign {
    /// All of it as numbers, for the digest of a save: the calamities still open, the days kept and
    /// what each person holds. Nothing without the layer.
    pub(crate) fn what_is_remembered(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for spell in &self.remembrance.spells {
            let dead = spell.dead.iter().map(|(_, count)| count).sum();
            out.extend([spell.town as u32, spell.kind as u32, spell.event as u32]);
            out.extend([dead, spell.homes, spell.last]);
            out.extend(spell.bereaved.iter().map(|&id| id as u32));
        }
        for day in &self.remembrance.days {
            out.extend([day.town as u32, day.kind as u32, day.event as u32]);
            out.extend([day.about, day.times, u32::from(day.feast)]);
        }
        for (&person, list) in &self.remembrance.held {
            for held in list {
                let from = held.from.map_or(u32::MAX, |from| from as u32);
                let lived = u32::from(held.lived) * 2 + u32::from(held.loss);
                out.extend([person as u32, held.event as u32, lived, from]);
                out.push(u32::from(held.strength));
            }
        }
        out
    }

    /// The days a town keeps, in the order they began.
    pub fn days_kept(&self, town: usize) -> impl Iterator<Item = &KeptDay> {
        let days = self.remembrance.days.iter();
        days.filter(move |day| day.town == town)
    }

    /// The day the town keeps today; the heaviest, if there are two.
    pub fn special_day(&self, town: usize) -> Option<&KeptDay> {
        let today = self.days_kept(town).filter(|day| day.falls_on(self.day));
        today.max_by_key(|day| day.weight())
    }

    /// The next one to come, and how many days there are to it.
    pub fn next_kept(&self, town: usize) -> Option<(&KeptDay, u32)> {
        let to = |day: &KeptDay| DAYS_PER_YEAR - (self.day - day.about) % DAYS_PER_YEAR;
        let days = self.days_kept(town).map(|day| (day, to(day)));
        days.min_by_key(|(_, to)| *to)
    }

    /// What somebody holds of the days of a town, living or told.
    pub fn holds_of(&self, person: usize) -> &[Held] {
        let held = self.remembrance.held.get(&person);
        held.map_or(&[], Vec::as_slice)
    }

    /// What a resident does on that day; `None` for whoever has nothing to do with it.
    pub fn part_in(&self, world: &World, person: usize, day: &KeptDay) -> Option<DayPart> {
        let one = world.try_person(person)?;
        let old = one.age(world.month) >= rules().holds.from_age;
        if one.died.is_some() || one.town != day.town || !old {
            return None;
        }
        match self.held_of(person, day.event) {
            Some(held) if held.loss && !day.feast => Some(DayPart::Mourns),
            Some(held) if held.strength >= rules().day.firm => Some(DayPart::Attends),
            _ if day.feast => Some(DayPart::Attends),
            Some(_) => None,
            None => {
                let home = &self.homes[self.lives[person].household].members;
                let told = home.iter().any(|&id| self.held_of(id, day.event).is_some());
                told.then_some(DayPart::Hears)
            }
        }
    }

    pub fn who_remember(&self, world: &World, day: &KeptDay) -> Remembering {
        let mut count = Remembering::default();
        for id in world.residents(day.town) {
            if world.people[id].age(world.month) < rules().holds.from_age {
                continue;
            }
            count.of += 1;
            if let Some(held) = self.held_of(id, day.event) {
                count.hold += u32::from(held.strength >= rules().day.firm);
                count.lived += u32::from(held.lived);
            }
        }
        count
    }
}
