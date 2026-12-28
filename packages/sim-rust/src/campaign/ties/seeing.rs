//! Whom the player wants their life to see often. They come before anyone else in every visit and
//! every hand lent, won over one by one, while any of them thinks less of that life than a close
//! friend does. Picking them throws no dice.
use super::{orders::Seat, rules::rules, *};

impl Seat {
    /// Notes whom the followed life spent its week with.
    pub(in super::super) fn saw(&mut self, peer: Option<usize>, day: u32) {
        if let Some(peer) = peer {
            self.met.insert(peer, day);
            self.seen.insert(peer, day);
            *self.visits.entry(peer).or_default() += 1;
        }
    }
}

impl World {
    /// Has the followed person see someone they know often, or no longer. A command, so it is
    /// replayed.
    pub fn see(&mut self, person: usize, peer: usize, on: bool) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.see(world, person, peer, on))
    }
}

impl Campaign {
    /// Whom the followed life sees often, in the order they were picked.
    pub fn seeing(&self) -> &[usize] {
        &self.ties.seat.seeing
    }

    fn see(
        &mut self,
        world: &World,
        person: usize,
        peer: usize,
        on: bool,
    ) -> Result<(), &'static str> {
        if !self.ties.on {
            return Err("Esta partida no tiene lazos.");
        }
        self.held_year(person)?;
        if self.ties.seat.seeing.contains(&peer) == on {
            return Err("Ya es así.");
        }
        if on {
            if let Some(reason) = self.act_blocked(world, person, peer, Act::Talk) {
                return Err(reason);
            }
            let here = self.ties.seat.seeing.iter();
            let here = here.filter(|&&id| self.in_reach(world, person, id));
            if here.count() >= rules().most_seen {
                return Err(&rules().blocked.crowd);
            }
            // Only with an order taken: a refused one is not in the save, and must change nothing.
            self.forget_the_gone(world, person);
            self.ties.seat.seeing.push(peer);
        } else {
            self.ties.seat.seeing.retain(|&id| id != peer);
        }
        self.inputs.push(Input::See {
            tick: self.day * HOURS_PER_DAY,
            person,
            peer,
            on,
        });
        Ok(())
    }

    /// Neither dead, nor gone, nor fallen out with them.
    fn in_reach(&self, world: &World, id: usize, peer: usize) -> bool {
        let other = &world.people[peer];
        other.died.is_none() && other.town == world.people[id].town && !self.at_odds(id, peer)
    }

    /// The others leave the list, and the place to somebody else.
    fn forget_the_gone(&mut self, world: &World, id: usize) {
        let mut seeing = std::mem::take(&mut self.ties.seat.seeing);
        seeing.retain(|&peer| self.in_reach(world, id, peer));
        self.ties.seat.seeing = seeing;
    }

    /// Who of them this week of the followed life goes to; `None` when none can be reached or
    /// needs it.
    pub(in super::super) fn picked(
        &mut self,
        world: &World,
        id: usize,
        activity: Activity,
    ) -> Option<usize> {
        if self.ties.seat.seeing.is_empty()
            || !matches!(activity, Activity::Socialize | Activity::Help)
        {
            return None;
        }
        self.forget_the_gone(world, id);
        let seeing = &self.ties.seat.seeing;
        let own = self.lives[id].household;
        // Coin is not lent to one's own home.
        let near = |peer: usize| activity != Activity::Help || self.lives[peer].household != own;
        let able = seeing.iter().copied().filter(|&peer| near(peer));
        let regards: Vec<_> = able.map(|peer| (self.opinion_of(peer, id), peer)).collect();
        // One by one, as everyone does (`closest`): the first picked of two alike.
        // With all of them won the week is for others: seeing three does not mean losing the rest.
        let next = regards
            .iter()
            .rev()
            .filter(|(theirs, _)| *theirs < rules().enough);
        next.max_by_key(|(theirs, _)| *theirs)
            .map(|&(_, peer)| peer)
    }
}
