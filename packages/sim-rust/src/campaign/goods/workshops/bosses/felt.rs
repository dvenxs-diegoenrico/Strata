//! What a workshop is to those who work in it, run it or own it (`psyche.rs`): which of its news is good
//! or bad, and for whom. It only says so: no rule of workshops reads it, and with the inner life off
//! nothing here does anything but tell and move opinions, as ever.
use super::*;

/// The tones of `EventKind::Work` (`data/people/psyche.json`).
const REPLACED_ILL: i8 = -1;
const REPLACED_MOURNING: i8 = -2;
pub(super) const SENT_HOME: i8 = -3;
pub(super) const KEPT: i8 = 1;
const PAID: i8 = 2;
pub(super) const BEGINS: i8 = 3;
pub(super) const LEARNT: i8 = 4;
pub(super) const LEAVES: i8 = 5;
/// Those of `EventKind::Goods`, besides a workshop that somebody opens.
const LEFT_TO: i8 = 2;
const TAKES_OVER: i8 = 3;
const CLOSED: i8 = -1;

impl Campaign {
    /// What losing the place is to somebody, by why they are away.
    pub(super) fn replaced_tone(&self, id: usize) -> i8 {
        match self.absence(id) {
            Some(Absence::Mourning) => REPLACED_MOURNING,
            _ => REPLACED_ILL,
        }
    }

    /// Writes what happened between a boss and one of their people, and says what it is to them.
    pub(super) fn tell_work(
        &mut self,
        world: &World,
        (town, kind): (usize, WorkshopKind),
        line: &str,
        [boss, id]: [usize; 2],
        cause: Option<usize>,
        tone: i8,
    ) -> usize {
        let names = [("{boss}", boss), ("{name}", id)];
        let event = self.tell_shop(world, town, kind, EventKind::Work, line, &names, cause);
        self.psyche_tone(event, tone);
        event
    }

    /// Moves what somebody thinks of the boss for what an event tells.
    pub(super) fn think_of_boss(&mut self, id: usize, boss: usize, change: i8, event: usize) {
        self.move_opinion(id, boss, change);
        self.psyche_opined(id, boss, event, change);
    }

    /// The owner paid this month: it befell those who work there for a wage, whom the news does not
    /// name.
    pub(super) fn paid_by_the_owner(&mut self, shop: &Workshop, event: usize, owner: usize) {
        let paid = shop.workers.iter().copied();
        let paid = paid.filter(|&id| !self.of_the_house(shop, id)).collect();
        self.psyche_tone(event, PAID);
        self.psyche_between(event, paid, vec![owner]);
    }

    /// Somebody runs from now on what another ran: their own merit, unless it was left to them that same
    /// day, which is the better news of the two.
    pub(super) fn takes_over(&mut self, event: usize, new: usize) {
        if self.psyche_waits(EventKind::Goods, LEFT_TO, new).is_none() {
            self.psyche_tone(event, TAKES_OVER);
        }
    }

    /// An owner without family leaves the workshop to whoever learnt it with them.
    pub(super) fn left_to(&mut self, event: usize, heir: usize) {
        if let Some(taken) = self.psyche_waits(EventKind::Goods, TAKES_OVER, heir) {
            self.psyche_hush(taken);
        }
        self.psyche_tone(event, LEFT_TO);
    }

    /// A workshop closed: who worked there loses a wage, and whose it was loses it.
    pub(in super::super::super::super) fn shop_mourned(
        &mut self,
        event: usize,
        workers: &[usize],
        owners: Vec<usize>,
    ) {
        let workers = workers.iter().copied();
        let workers: Vec<usize> = workers.filter(|id| !owners.contains(id)).collect();
        if workers.is_empty() && owners.is_empty() {
            return;
        }
        self.psyche_tone(event, CLOSED);
        self.psyche_between(event, workers, owners);
    }
}

#[cfg(test)]
const MILL: WorkshopKind = WorkshopKind::Mill;

/// What the tests of the inner life ask of a workshop.
#[cfg(test)]
impl Campaign {
    /// A home owns the mill of its town, where these work. Returns who runs it.
    pub(in super::super::super::super) fn test_family_mill(
        &mut self,
        world: &World,
        home: usize,
        workers: &[usize],
    ) -> usize {
        let town = self.homes[home].town;
        let opened = self.event_add(EventKind::Goods, Some(town), &[], None, "abre".into());
        let holding = self.own_shop(town, MILL, opened);
        self.change_hands(world, holding, home, 0, None);
        let boss = self.owners_of(holding)[0];
        let mut shop = Workshop::new(MILL, self.day, 0);
        shop.workers = workers.to_vec();
        (shop.holding, shop.boss) = (Some(holding), Some(boss));
        self.goods.shops.open[town] = vec![shop];
        for &id in workers {
            self.goods.shops.staff.insert(id, (MILL, 5));
        }
        boss
    }

    /// The owner of the mill dies without family, and somebody learnt with them.
    pub(in super::super::super::super) fn test_leaves_mill(
        &mut self,
        world: &World,
        owner: usize,
        heir: usize,
    ) -> Option<usize> {
        let town = world.people[owner].town;
        self.goods.shops.bosses.learnt.insert(heir, owner);
        let holding = self.shop_holding(town, MILL).unwrap();
        self.shop_heir(world, holding, owner, 0)
    }

    pub(in super::super::super::super) fn test_also_works(&mut self, town: usize, id: usize) {
        self.goods.shops.open[town][0].workers.push(id);
        self.goods.shops.staff.insert(id, (MILL, 5));
    }

    /// Somebody has been away as long as a boss waits.
    pub(in super::super::super::super) fn test_long_away(&mut self, world: &World, id: usize) {
        let town = world.people[id].town;
        let missed = &mut self.goods.shops.open[town][0].missed;
        missed.insert(id, bossing().replace_days);
        self.look_at_absent(world, town);
    }

    pub(in super::super::super::super) fn test_cuts(&mut self, world: &World, town: usize) {
        self.goods.shops.open[town][0].cut = true;
        self.lay_off(world, town);
    }

    /// A month that the till cannot carry.
    pub(in super::super::super::super) fn test_lean(&mut self, world: &World, town: usize) {
        let mut shops = std::mem::take(&mut self.goods.shops.open[town]);
        self.lean_month(world, town, &mut shops[0], 40);
        self.goods.shops.open[town] = shops;
    }

    /// The month between a boss and their people, and what is taught.
    pub(in super::super::super::super) fn test_work_month(&mut self, world: &World, town: usize) {
        self.month_at_work(world, town);
        self.teach(world, town);
    }
}
