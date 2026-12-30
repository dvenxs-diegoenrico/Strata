//! The house of a town for those nobody took in: when it opens, whom it keeps and who pays.
use super::*;

/// Place in `Life::values`.
const FAITH: usize = 3;

impl Campaign {
    /// Month's end: opens and closes the houses, and pays the bread of whoever is still alone.
    pub(super) fn keep_houses(&mut self, world: &World, alone: Vec<usize>) {
        let rule = rules();
        self.refuge.wards.clear();
        for town in 0..self.town_count {
            let ready = self.medicine_tier >= rule.medicine
                && self.techniques(town).contains(&rule.law.as_str());
            let open = self.refuge.houses[town];
            let name = TOWN_NAMES[town];
            if ready && open.is_none() {
                let text = format!("{name} abre una casa de acogida para quien no tiene a nadie.");
                let event = self.event_add(EventKind::Refuge, Some(town), &[], None, text);
                self.refuge.houses[town] = Some(event);
            } else if !ready && open.is_some() {
                let text = format!(
                    "{name} cierra su casa de acogida: ya no queda quien sepa llevar sus cuentas."
                );
                self.event_add(EventKind::Refuge, Some(town), &[], open, text);
                self.refuge.houses[town] = None;
            }
            if self.refuge.houses[town].is_some() {
                self.pay_the_house(world, town, &alone);
            }
        }
    }

    pub(super) fn pay_the_house(&mut self, world: &World, town: usize, alone: &[usize]) {
        let month = u64::from(DAYS_PER_MONTH);
        let needs: Vec<(usize, u64)> = alone
            .iter()
            .filter(|&&home| self.homes[home].town == town)
            .map(|&home| {
                let bread = self.bread_cost(home) * month;
                (home, bread.saturating_sub(self.homes[home].coins))
            })
            .filter(|&(_, need)| need > 0)
            .collect();
        let whole: u64 = needs.iter().map(|&(_, need)| need).sum();
        if whole == 0 {
            return;
        }
        let group = self.ruling_group(world, town);
        let mut chest = self.collect_for_house(world, town, group, whole);
        self.refuge.totals.paid += chest;
        // The same part of what each needs, so that no home is kept while another starves.
        let raised = chest;
        for (home, need) in needs {
            let part = (need * raised).div_ceil(whole).min(chest);
            chest -= part;
            self.homes[home].coins += part;
            if part > 0 {
                self.refuge.wards.push(home);
                self.tell_kept(world, town, home, group);
            }
        }
        debug_assert_eq!(chest, 0);
    }

    /// Takes up to `need` coins from whoever this group makes pay. All of it is handed out at once.
    fn collect_for_house(&mut self, world: &World, town: usize, group: usize, need: u64) -> u64 {
        let rule = rules();
        if group == 0 {
            let most = self.markets[town].firm * rule.firm_permille / 1_000;
            let taken = need.min(most);
            self.markets[town].firm -= taken;
            return taken;
        }
        let line = if group == 1 {
            self.rich_home_line(town)
        } else {
            0
        };
        let price = u64::from(self.markets[town].price);
        let givers: Vec<(usize, u64)> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&home| {
                self.homes[home].town == town
                    && self.homes[home].coins >= price * rule.giver_days
                    && self.means(home) >= line
                    && (group == 1
                        || self
                            .keeper(world, home)
                            .is_some_and(|id| self.lives[id].values[FAITH] >= rule.faith_from))
            })
            .map(|home| (home, self.purse(home) * rule.rich_permille / 1_000))
            .collect();
        let whole: u64 = givers.iter().map(|&(_, most)| most).sum();
        let need = need.min(whole);
        let mut left = need;
        for (home, most) in givers {
            let part = (most * need).div_ceil(whole.max(1)).min(left).min(most);
            self.homes[home].coins -= part;
            left -= part;
        }
        need - left
    }

    fn tell_kept(&mut self, world: &World, town: usize, home: usize, group: usize) {
        // One event for each home: the first time the house pays for it.
        if self.refuge.kept.contains(&home) {
            return;
        }
        self.refuge.kept.push(home);
        let known = self.refuge.told.get(&home).copied();
        let who = names(world, &self.homes[home].members);
        let payer = [
            "el negocio del pueblo",
            "un impuesto a los más ricos",
            "las limosnas de los devotos",
        ][group];
        let name = TOWN_NAMES[town];
        let text = format!("La casa de acogida de {name} da de comer a {who}. Lo paga {payer}.");
        let actors = self.homes[home].members.clone();
        let cause = known.or(self.refuge.houses[town]);
        let event = self.event_add(EventKind::Refuge, Some(town), &actors, cause, text);
        self.psyche_tone(event, 2);
        self.refuge.told.insert(home, event);
        self.refuge.totals.kept += 1;
    }
}
