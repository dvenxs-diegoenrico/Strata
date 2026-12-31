//! What the player has the followed life do with someone it knows. It is done at once and takes the
//! next free week of that life, as a visit takes a resident's.
use super::{acts::told, rules::rules, *};
use crate::demo_world::campaign::moments::amount;

/// What the seat holds: it is lost when another life is taken up.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(in super::super) struct Seat {
    /// Weekly turns promised to somebody and not lived yet.
    pub owed: u32,
    /// The day this life last gave each person a week, and how many times this year.
    pub met: BTreeMap<usize, u32>,
    pub visits: BTreeMap<usize, u32>,
    pub courted: BTreeMap<usize, u32>,
    /// The day each was last seen, whoever went to see whom.
    pub seen: BTreeMap<usize, u32>,
    /// Whom the player wants seen often (`seeing.rs`).
    pub seeing: Vec<usize>,
    /// What came of the last act, and with whom.
    pub outcome: Option<(usize, String)>,
}

impl World {
    /// Has the followed person do something with someone they know. A command, so it is replayed.
    pub fn talk(&mut self, person: usize, peer: usize, act: Act) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.talk(world, person, peer, act))
    }
}

impl Campaign {
    /// What came of the last thing the followed life did with this person.
    pub fn talk_outcome(&self, peer: usize) -> Option<&str> {
        let outcome = self.ties.seat.outcome.as_ref();
        outcome
            .filter(|(of, _)| *of == peer)
            .map(|(_, text)| &**text)
    }

    fn talk(
        &mut self,
        world: &mut World,
        person: usize,
        peer: usize,
        act: Act,
    ) -> Result<(), &'static str> {
        if !self.ties.on {
            return Err("Esta partida no tiene lazos.");
        }
        self.held_year(person)?;
        if let Some(reason) = self
            .act_blocked(world, person, peer, act)
            .or_else(|| self.no_time(world, person, peer))
        {
            return Err(reason);
        }
        self.promise(peer);
        self.ties.seat.met.insert(peer, self.day);
        self.ties.seat.seen.insert(peer, self.day);
        let before = self.events.len();
        match act {
            Act::AskCoin => {
                self.gain(person, peer, act);
                self.ask_coin(world, person, peer);
            }
            Act::Propose => {
                self.gain(person, peer, act);
                self.propose_to(world, person, peer);
            }
            _ => self.plain_act(world, person, peer, act),
        }
        if act == Act::Court {
            *self.ties.seat.courted.entry(peer).or_default() += 1;
        }
        // The first thing told of them both is what they did; a friendship made comes after.
        let mut news = self.events.iter().skip(before);
        let first = news.find(|event| event.actors.contains(&person));
        self.ties.seat.outcome = first.map(|event| (peer, event.text.clone()));
        self.inputs.push(Input::Talk {
            tick: self.day * HOURS_PER_DAY,
            person,
            peer,
            act,
        });
        Ok(())
    }

    /// A week of the year given to somebody.
    pub(in super::super) fn promise(&mut self, peer: usize) {
        self.ties.seat.owed += 1;
        *self.ties.seat.visits.entry(peer).or_default() += 1;
        if let Some(year) = &mut self.year {
            year.give_week();
        }
    }

    fn plain_act(&mut self, world: &mut World, person: usize, peer: usize, act: Act) {
        let coins = self.gain(person, peer, act);
        let (mut cause, mut asks) = (None, None);
        if act != Act::Comfort {
            let mut text = told(world, person, peer, act).replace("{coins}", &amount(coins));
            if act == Act::Gossip {
                let news = self
                    .news_for(&world.people, person, peer)
                    .expect("checked before");
                let subject = self.tales[news.tale].subject;
                text = text.replace("{subject}", &world.people[subject].name(subject));
                let seat = world.rng.stream("campaign.seat").expect("seat stream");
                let dice = roll(seat, 100);
                // They ask whoever it names, as anyone who comes to believe it does.
                let believed = self.retell(&world.people, [person, peer], news, dice);
                let grown = world.people[peer].age(world.month) >= 16;
                asks = (believed && grown && self.believer_asks(news.tale)).then_some(news.tale);
            }
            let town = Some(world.people[person].town);
            let event = self.event_add(EventKind::Decision, town, &[person, peer], None, text);
            cause = Some(event);
            if let Some(tale) = asks {
                self.ask_the_accused(world, vec![(tale, peer)]);
            }
        }
        self.after(world, person, peer, act, cause);
    }

    /// Whether the two are of one home, close kin, or think anything of each other.
    pub(super) fn acquainted(&self, world: &World, id: usize, peer: usize) -> bool {
        let thinks = |of: usize, about: usize| {
            let mut opinions = self.lives[of].opinions.iter();
            opinions.any(|(known, _)| *known == about)
        };
        self.lives[id].household == self.lives[peer].household
            || related(id, peer, &world.people)
            || world.people[id].partner == Some(peer)
            || thinks(id, peer)
            || thinks(peer, id)
    }

    /// Why there is no time for one more act with this person.
    pub(super) fn no_time(
        &self,
        world: &World,
        person: usize,
        peer: usize,
    ) -> Option<&'static str> {
        let texts = &rules().blocked;
        let year = self.year.as_ref().filter(|year| year.person == person)?;
        let seen = self.ties.seat.met.get(&peer);
        // A waiting card may be about this very person: whatever it says must still be true.
        if self.has_card(world, person) {
            Some(&texts.answer)
        } else if !year.begun {
            Some(&texts.year)
        } else if seen.is_some_and(|&day| self.day < day + rules().again_days) {
            Some(&texts.soon)
        } else if self.ties.seat.owed >= rules().most_owed {
            Some(&texts.owed)
        } else {
            (self.weeks_left(world, year) == 0).then_some(&*texts.no_days)
        }
    }

    /// Why this act cannot be done with this person, whatever the days left.
    pub(super) fn act_blocked(
        &self,
        world: &World,
        person: usize,
        peer: usize,
        act: Act,
    ) -> Option<&'static str> {
        let (rule, texts) = (&rules().acts[act as usize], &rules().blocked);
        if peer == person || peer >= world.people.len() {
            return Some(&texts.stranger);
        }
        if world.people[peer].died.is_some() {
            return Some(&texts.dead);
        }
        if world.people[peer].town != world.people[person].town {
            return Some(&texts.gone);
        }
        if !self.acquainted(world, person, peer) {
            return Some(&texts.stranger);
        }
        if act != Act::Argue && self.at_odds(person, peer) {
            return Some(&texts.rival);
        }
        let young = |id: usize| world.people[id].age(world.month) < rule.min_age;
        if young(person) || young(peer) {
            return Some(&texts.young);
        }
        let home = self.lives[person].household;
        let kept_out = !matches!(act, Act::Talk | Act::Comfort | Act::Argue);
        if kept_out && self.lives[peer].household == home {
            return Some(&texts.home);
        }
        if self.opinion_of(peer, person) < rule.trust {
            return Some(&texts.trust);
        }
        match act {
            Act::Comfort if self.trouble(peer).is_none() => Some(&texts.trouble),
            Act::Comfort if !self.can_comfort(person, peer) => Some(&texts.comforted),
            Act::Gift => verbs()[act.activity() as usize]
                .unaffordable(self.homes[home].coins)
                .then_some(&*texts.coin),
            Act::AskCoin if !self.lacks_bread(home) => Some(&texts.bread),
            Act::AskCoin if self.household_debt(home) > 0 && !self.debtors_ask() => {
                Some(&texts.debt)
            }
            Act::Court | Act::Propose => self.match_blocked(world, person, peer, act),
            Act::Gossip if self.news_for(&world.people, person, peer).is_none() => {
                Some(&texts.tale)
            }
            _ => None,
        }
    }

    fn match_blocked(
        &self,
        world: &World,
        person: usize,
        peer: usize,
        act: Act,
    ) -> Option<&'static str> {
        let texts = &rules().blocked;
        let age = |id: usize| world.people[id].age(world.month);
        let courted = self.ties.seat.courted.get(&peer).copied().unwrap_or(0);
        if world.people[person].female == world.people[peer].female
            || age(person).abs_diff(age(peer)) > 12
            || age(person).max(age(peer)) > 53
            || related(person, peer, &world.people)
        {
            Some(&texts.matching)
        } else if !self.match_stands(world, person, peer) {
            Some(&texts.married)
        } else if !self.moments.may_match(person, peer) {
            Some(&texts.refused)
        } else if act == Act::Propose && courted < rules().courtings {
            Some(&texts.courting)
        } else {
            let free = |id| self.moments.free_to_match(id, self.day);
            (act == Act::Propose && !(free(person) && free(peer))).then_some(&*texts.waiting)
        }
    }
}

impl Campaign {
    /// Whom the followed life saw most this year, for the page of the next.
    pub(in super::super) fn year_visits(&self, world: &World) -> Option<String> {
        let mut seen: Vec<_> = self.ties.seat.visits.iter().collect();
        seen.sort_by_key(|&(&peer, &times)| (std::cmp::Reverse(times), peer));
        let names = seen.iter().take(2);
        let names: Vec<_> = names.map(|&(&id, _)| world.people[id].name(id)).collect();
        (!names.is_empty()).then(|| format!("Viste sobre todo a {}.", names.join(" y a ")))
    }
}
