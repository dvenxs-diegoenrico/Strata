//! What the chronicle says of whoever fends for themselves, and how many of them there are.
use super::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SurvivalTotals {
    /// Days somebody went out for food, and how many ended with some.
    pub days: u64,
    pub good_days: u64,
    pub by_way: [u64; WAYS],
    /// Rations of the wild, coins of errands and coins given.
    pub wild: u64,
    pub earned: u64,
    pub given: u64,
    /// Children who fended for themselves with no grown person at home, and those who came of age.
    pub alone: u32,
    pub grown: u32,
}

impl Campaign {
    pub fn survival_totals(&self) -> SurvivalTotals {
        self.survival.totals
    }

    /// Whether nobody grown lives with this child.
    pub fn on_their_own(&self, world: &World, person: usize) -> bool {
        let grown = |id: usize| world.people[id].age(world.month) >= lineage::adult_age();
        let home = &self.homes[self.lives[person].household];
        home.members.iter().all(|&id| !grown(id))
    }

    /// Once for each spell of need: a child alone, or else one person for the whole home.
    pub(super) fn tell_seeking(&mut self, world: &World, id: usize, way: usize) {
        let home = self.lives[id].household;
        let told = |&peer: &usize| self.survival.wits[peer].told;
        if let Some(event) = self.homes[home].members.iter().find_map(told) {
            self.survival.wits[id].told = Some(event);
            return;
        }
        let person = &world.people[id];
        let alone = self.on_their_own(world, id);
        let how = &rules().ways[way].told;
        let name = person.name(id);
        let text = if alone {
            let age = person.age(world.month);
            self.survival.totals.alone += 1;
            format!("Sin nadie mayor en casa, {name}, de {age} años, se busca la vida: {how}.")
        } else {
            format!("En casa de {name} no alcanza para el pan: {how}.")
        };
        let cause = self.lives[id].hunger_cause;
        let event = self.event_add(EventKind::Survival, Some(person.town), &[id], cause, text);
        self.psyche_tone(event, if alone { -1 } else { -2 });
        if !alone {
            // Whoever is told of may be a child: the bread is for those grown to earn.
            let members = self.homes[home].members.iter().copied();
            let earn =
                members.filter(|&id| world.people[id].age(world.month) >= lineage::adult_age());
            self.psyche_between(event, earn.collect(), Vec::new());
        }
        self.survival.wits[id].told = Some(event);
    }

    /// Whoever turns 16 with nobody grown at home got there by themselves.
    pub(in super::super) fn grown_alone(&mut self, world: &World) {
        if !self.survival.on {
            return;
        }
        for &id in &world.living {
            let person = &world.people[id];
            let turns = person.born + lineage::adult_age() as i32 * 12 == world.month as i32;
            let hard = self.hard_months(id);
            let peers = &self.homes[self.lives[id].household].members;
            let grown = |&&peer: &&usize| {
                peer != id && world.people[peer].age(world.month) >= lineage::adult_age()
            };
            if !turns || hard < 3 || peers.iter().any(|peer| grown(&peer)) {
                continue;
            }
            let skill = self.survival_skill(id);
            let best = (0..WAYS)
                .max_by_key(|&way| (skill[way], std::cmp::Reverse(way)))
                .expect("four ways");
            let gifted = if self.survival_gift(id) == Some(best) {
                " Nació para ello."
            } else {
                ""
            };
            let text = format!(
                "{} cumple 16 años sin nadie mayor en casa: {hard} meses de necesidad, y salió adelante. Lo que mejor sabe es {}.{gifted}",
                person.name(id),
                way_name(best),
            );
            let cause = self.survival.wits[id].told;
            self.survival.totals.grown += 1;
            let event = self.event_add(EventKind::Survival, Some(person.town), &[id], cause, text);
            self.psyche_tone(event, 1);
        }
    }
}
