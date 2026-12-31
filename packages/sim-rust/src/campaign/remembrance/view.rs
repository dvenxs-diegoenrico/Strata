//! What can be asked about the days a town keeps. Read only.
use super::*;

/// What somebody does on a day their town keeps. Whoever has a part in it comes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DayPart {
    /// They lost somebody to it.
    Mourns,
    Attends,
    /// They hear it for the first time, at home, and go along.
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
            out.extend([dead, spell.homes, spell.last, spell.blow.0, spell.blow.1]);
            out.extend(spell.bereaved.iter().map(|&id| id as u32));
        }
        for day in &self.remembrance.days {
            out.extend([day.town as u32, day.kind as u32, day.event as u32]);
            out.extend([day.about, day.times, u32::from(day.feast)]);
            out.extend([day.dead, day.homes]);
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

    /// How the town has kept today one of its days, the heaviest if two fell together. It is there from the
    /// start of the day the player sees to its end.
    pub fn special_day(&self, town: usize) -> Option<&Keeping> {
        let today = self.remembrance.today.iter();
        let today = today.filter(|kept| kept.day.town == town);
        today.max_by_key(|kept| kept.day.weight())
    }

    /// Whether an event is of a day kept, or a table laid, as every year, which is no news.
    pub fn is_routine(&self, event: usize) -> bool {
        self.remembrance.routine.binary_search(&event).is_ok() || self.is_usual_table(event)
    }

    /// The next one to come, and how many days there are to it.
    pub fn next_kept(&self, town: usize) -> Option<(&KeptDay, u32)> {
        let days = self.days_kept(town).map(|day| (day, self.days_to(day)));
        days.min_by_key(|(_, to)| *to)
    }

    /// Days from today to the next time it comes, which is never today.
    pub(super) fn days_to(&self, day: &KeptDay) -> u32 {
        DAYS_PER_YEAR - (self.day - day.about) % DAYS_PER_YEAR
    }

    /// What somebody holds of the days of a town, lived or told.
    pub fn holds_of(&self, person: usize) -> impl Iterator<Item = &Held> {
        let held = self.remembrance.held.get(&person).into_iter().flatten();
        held.filter(|held| held.strength >= rules().told.least)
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
