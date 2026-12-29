//! The people a life knows, for its page: who each one is, how they look at it and why, as far as it
//! can tell. Nothing here changes the world.
use super::{rules::rules, *};

/// Someone the followed life knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Acquaintance {
    pub id: usize,
    /// What they are to each other: «madre», «amistad», «rival».
    pub bond: &'static str,
    /// How they look at the followed life. Never a number.
    pub regard: &'static str,
    /// Why they think so, when it is something the followed life was part of, and its year.
    pub why_theirs: Option<String>,
    /// Why the followed life thinks what it does of them.
    pub why_mine: Option<String>,
    /// Days since they last saw each other, if the player had a hand in it.
    pub seen_days: Option<u32>,
    pub picked: bool,
    /// What can be done with them, and why not now.
    pub acts: Vec<(Act, Option<&'static str>)>,
}

impl World {
    /// The people the followed person knows in town: those of the home and the family, and then
    /// whoever matters most to them for good or ill. Empty for anyone else.
    pub fn people_known(&self, person: usize) -> Vec<Acquaintance> {
        let campaign = self.campaign().filter(|_| !self.finished());
        campaign.map_or_else(Vec::new, |campaign| campaign.people_known(self, person))
    }
}

impl Campaign {
    fn people_known(&self, world: &World, person: usize) -> Vec<Acquaintance> {
        let held = self.year.as_ref().is_some_and(|year| year.person == person);
        if !self.ties.on || !held || world.people[person].died.is_some() {
            return Vec::new();
        }
        let here = |id: &usize| {
            let other = &world.people[*id];
            *id != person && other.died.is_none() && other.town == world.people[person].town
        };
        let mut ids: Vec<usize> = Vec::new();
        for id in self.family(world, person).into_iter().filter(here) {
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
        let mut others: Vec<_> = world.living.iter().copied().filter(here).collect();
        others.retain(|id| !ids.contains(id));
        let strength = |id: usize| {
            let both = [self.opinion_of(id, person), self.opinion_of(person, id)];
            both.map(i8::unsigned_abs).into_iter().max().unwrap_or(0)
        };
        let mut others: Vec<_> = others.into_iter().map(|id| (strength(id), id)).collect();
        others.retain(|(strength, _)| *strength > 0);
        others.sort_by_key(|&(strength, id)| (std::cmp::Reverse(strength), id));
        ids.extend(others.into_iter().map(|(_, id)| id));
        ids.truncate(rules().most_listed);
        let ids = ids.into_iter();
        ids.map(|id| self.acquaintance(world, person, id)).collect()
    }

    /// The home first, then parents, children and siblings who live elsewhere.
    fn family(&self, world: &World, person: usize) -> Vec<usize> {
        let mut ids: Vec<usize> = world.people[person].partner.into_iter().collect();
        ids.extend(&self.homes[self.lives[person].household].members);
        let parents = world.people[person].parents.into_iter().flatten();
        ids.extend(parents.clone());
        ids.extend(&self.lives[person].children);
        for parent in parents {
            ids.extend(&self.lives[parent].children);
        }
        ids
    }

    fn acquaintance(&self, world: &World, person: usize, id: usize) -> Acquaintance {
        let texts = &rules().blocked;
        let acts = Act::ALL.into_iter().filter_map(|act| {
            let why = self.act_blocked(world, person, id, act);
            // What makes no sense between these two, or today, is not even mentioned.
            let absurd = [
                &texts.home,
                &texts.young,
                &texts.matching,
                &texts.married,
                &texts.bread,
                &texts.tale,
            ];
            let shown = why.is_none_or(|why| !absurd.iter().any(|text| *text == why));
            shown.then(|| (act, why.or_else(|| self.no_time(world, person, id))))
        });
        let mine = |event: Option<usize>| {
            let event = event.and_then(|event| self.events.get(event));
            event.is_some_and(|event| event.actors.contains(&person))
        };
        let dated = |(text, year): (String, u32)| format!("{text} (año {year})");
        Acquaintance {
            id,
            bond: self.bond_word(world, person, id),
            regard: self.regard_words(world, person, id),
            why_theirs: self
                .reason_told(id, person)
                .filter(|_| mine(self.opinion_reason(id, person)))
                .map(dated),
            why_mine: self.reason_told(person, id).map(dated),
            // Who lives with them is seen every day.
            seen_days: self
                .ties
                .seat
                .seen
                .get(&id)
                .filter(|_| self.lives[id].household != self.lives[person].household)
                .map(|&day| self.day - day),
            picked: self.ties.seat.seeing.contains(&id),
            acts: acts.collect(),
        }
    }

    fn is_family(&self, world: &World, person: usize, id: usize) -> bool {
        self.lives[id].household == self.lives[person].household
            || world.people[person].partner == Some(id)
            || related(person, id, &world.people)
    }

    fn regard_words(&self, world: &World, person: usize, id: usize) -> &'static str {
        let opinion = self.opinion_of(id, person);
        if opinion.unsigned_abs() < 10 && self.is_family(world, person, id) {
            return &rules().of_yours;
        }
        let mut regards = rules().regards.iter();
        let regard = regards.find(|regard| opinion >= regard.from);
        &regard
            .expect("the last one starts at the least opinion")
            .text
    }

    /// What `id` is to `person`.
    fn bond_word(&self, world: &World, person: usize, id: usize) -> &'static str {
        let (own, other) = (&world.people[person], &world.people[id]);
        let word = |male, female| if other.female { female } else { male };
        let friend = rules().friend_opinion;
        if own.partner == Some(id) {
            "pareja"
        } else if own.parents.is_some_and(|parents| parents.contains(&id)) {
            word("padre", "madre")
        } else if other
            .parents
            .is_some_and(|parents| parents.contains(&person))
        {
            word("hijo", "hija")
        } else if related(person, id, &world.people) {
            word("hermano", "hermana")
        } else if self.lives[id].household == self.lives[person].household {
            "de casa"
        } else if self.at_odds(person, id) {
            "rival"
        } else if self.opinion_of(id, person) >= friend {
            "amistad"
        } else {
            word("vecino", "vecina")
        }
    }
}
