//! An oven belongs to its house: it goes to the heir, waits for whoever moves in, stays behind
//! when a home leaves town, and burns with the walls.
use super::homes::{Owned, Vacant};
use super::*;

impl Campaign {
    /// A household founded since a house was left takes it with the oven it has.
    pub(super) fn move_in(&mut self) {
        for town in 0..self.town_count {
            let mut houses = std::mem::take(&mut self.goods.homes.vacant[town]);
            let day = self.day;
            houses.retain(|house| day - house.day <= rules().making.vacant_days);
            houses.retain(|house| {
                let comer = self.active_homes.iter().copied().find(|&home| {
                    home >= house.next_home
                        && self.homes[home].town == town
                        && self.owned(home).is_empty()
                });
                let Some(home) = comer else { return true };
                self.goods.homes.owned.insert(home, house.things.clone());
                self.goods.homes.totals.inherited += 1;
                false
            });
            self.goods.homes.vacant[town] = houses;
        }
    }

    /// Nobody is left in a home: what it had goes to the heir, or waits in the empty house.
    pub(in super::super) fn home_ended(&mut self, home: usize, heir: Option<usize>) {
        let Some(things) = self.goods.homes.owned.remove(&home) else {
            return;
        };
        match heir.filter(|&heir| {
            self.homes[heir].town == self.homes[home].town && self.owned(heir).is_empty()
        }) {
            Some(heir) => {
                self.goods.homes.owned.insert(heir, things);
                self.goods.homes.totals.inherited += 1;
            }
            None => self.leave_house(self.homes[home].town, things),
        }
    }

    /// A home left for another town: ovens do not travel.
    pub(in super::super) fn home_moved(&mut self, home: usize, origin: usize) {
        self.leave_shops(home, origin);
        self.leave_holdings(home);
        if let Some(table) = self.goods.homes.table.get_mut(home) {
            *table = (0, 0);
        }
        if let Some(things) = self.goods.homes.owned.remove(&home) {
            self.leave_house(origin, things);
        }
    }

    fn leave_house(&mut self, town: usize, things: Vec<Owned>) {
        self.goods.homes.vacant[town].push(Vacant {
            things,
            day: self.day,
            next_home: self.homes.len(),
        });
    }

    /// A disaster took this share of the town's houses, and with them their ovens and mills.
    pub(in super::super) fn burn_ovens(&mut self, town: usize, percent: u32) {
        let owned = &self.goods.homes.owned;
        let homes: Vec<usize> = owned
            .keys()
            .copied()
            .filter(|&home| self.homes[home].town == town)
            .collect();
        let count = (homes.len() * percent as usize + 50) / 100;
        for i in 0..count.min(homes.len()) {
            // No dice: which houses were hit goes round with the day.
            let home = homes[(i + self.day as usize) % homes.len()];
            self.goods.homes.owned.remove(&home);
            self.goods.homes.totals.burnt += 1;
        }
    }
}
