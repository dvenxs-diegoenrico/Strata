//! What the followed life asks of others (`ties/orders.rs`), answered by the rules of the moments:
//! coin for bread as a plea, and marriage as a match.
use super::*;

/// Of a thousand.
fn seat_throw(world: &mut World) -> u32 {
    let own = world.rng.stream("campaign.seat");
    roll(own.expect("seat stream"), 1_000)
}

impl Campaign {
    /// Whether someone of this home is hungry because it could not pay their bread.
    pub(in super::super) fn lacks_bread(&self, home: usize) -> bool {
        let mut members = self.homes[home].members.iter();
        members.any(|&id| self.unpaid_hunger(id))
    }

    /// Asks `peer` for the coin a plea asks for: the days of bread they can spare. Whoever does not think well of them, has little to
    /// spare or was asked lately says no.
    pub(in super::super) fn ask_coin(&mut self, world: &mut World, person: usize, peer: usize) {
        let rule = &self.surprise_rules().plea;
        let home = self.lives[person].household;
        let bread = self.day_cost(home, world);
        let owes = self.in_debt(home);
        let dice = seat_throw(world);
        let asked = self.lives[peer].household;
        let days = self.spare_days(asked, bread);
        let resting = self.moments.asked_until.get(&asked);
        let willing = self.opinion_of(peer, person) > 0
            && days >= rule.least_days()
            && resting.is_none_or(|&until| self.day >= until);
        let option = if willing {
            self.usual_help(peer, owes, dice)
        } else {
            plea::REFUSE
        };
        let until = self.day + rule.season_days;
        self.moments.asked_until.insert(asked, until);
        self.act_plea(world, peer, person, days * bread, option);
    }

    /// Asks `peer` to marry. They answer as one of any couple does.
    pub(in super::super) fn propose_to(&mut self, world: &mut World, person: usize, peer: usize) {
        let rule = &rules().matches;
        let dice = seat_throw(world);
        if dice < rule.wait_permille {
            self.act_match(world, peer, person, matches::WAIT, true);
        } else if dice < rule.wait_permille + rule.refuse_permille {
            self.act_match(world, peer, person, matches::REFUSE, true);
        } else {
            self.act_match(world, person, peer, matches::MARRY, true);
        }
    }
}
