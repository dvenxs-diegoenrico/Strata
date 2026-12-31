//! What a story does to whoever hears it: a little of what they think of that person, and of which
//! trade they take first.
use super::*;

/// How many others somebody thinks something of; `people.rs` lets one go to make room for another.
const KNOWN: usize = 8;

impl Campaign {
    /// Whoever hears of somebody alive thinks a little better of them, or worse of a bad ruler. Nobody
    /// is forgotten to make room for it.
    pub(super) fn think_of_the_famous(
        &mut self,
        world: &World,
        id: usize,
        about: usize,
        kind: FameKind,
    ) {
        let rule = &rules().effects;
        let known = &self.lives[id].opinions;
        let room = known.len() < KNOWN || known.iter().any(|&(person, _)| person == about);
        if world.people[about].died.is_some() || !room {
            return;
        }
        let now = i16::from(self.opinion_of(id, about));
        let (step, to) = (i16::from(rule.bond), i16::from(rule.bond_to));
        let change = match kind {
            FameKind::BadRuler => -step.min(now + to),
            _ => step.min(to - now),
        };
        let further = (change < 0) == (kind == FameKind::BadRuler);
        if change != 0 && further {
            self.move_opinion(id, about, change as i8);
        }
    }

    /// The master they were told of at home, and their trade.
    fn told_of_a_master(&self, person: usize) -> Option<(usize, usize)> {
        let mut told = self.fames.told.iter();
        let fame = told.find(|fame| {
            let heard = self.told_of(person, fame.event);
            fame.kind == FameKind::Master && heard.is_some_and(|heard| !heard.lived)
        })?;
        Some((fame.person, usize::from(fame.fact.rank?.0)))
    }

    /// The luck of a first trade with the pull of the master they were told of. The rolls are the same,
    /// and the first of them is also the skill to begin with: whoever asks for that reads the rolls.
    pub(in super::super) fn pulled(&self, person: usize, noise: &[u32]) -> Vec<u32> {
        let mut noise = noise.to_vec();
        if let Some((_, track)) = self.told_of_a_master(person) {
            if let Some(luck) = noise.get_mut(track) {
                *luck += rules().effects.pull;
            }
        }
        noise
    }

    pub(in super::super) fn note_followed(&mut self, person: usize, track: usize) {
        let master = self.told_of_a_master(person);
        self.fames.totals.followed += u32::from(master.is_some_and(|(_, of)| of == track));
    }

    /// What the card of a first trade says of it, for the trade of that master.
    pub(in super::super) fn famed_trade(
        &self,
        world: &World,
        person: usize,
        track: usize,
    ) -> String {
        let master = self.told_of_a_master(person);
        let master = master.filter(|&(_, of)| of == track);
        master.map_or_else(String::new, |(id, _)| {
            rules().famed.replace("{name}", &world.people[id].name(id))
        })
    }
}
