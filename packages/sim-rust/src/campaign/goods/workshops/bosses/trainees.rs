//! Apprentices: somebody young who learns with a named master, has a place there when they are grown
//! and may inherit the workshop, or bake for the street against whoever taught them.
use super::*;

impl Campaign {
    /// The month's learning in a town's workshops.
    pub(in super::super) fn teach(&mut self, world: &World, town: usize) {
        if !self.bosses_enabled() {
            return;
        }
        let rule = &bossing().apprentice;
        for index in 0..self.goods.shops.open[town].len() {
            let shop = &self.goods.shops.open[town][index];
            let (kind, Some(master)) = (shop.kind, shop.boss) else {
                continue;
            };
            match shop.apprentice {
                Some(id) if !self.still_there(world, town, id) => {
                    self.goods.shops.open[town][index].apprentice = None;
                }
                Some(id) if self.years(world, id) >= rule.to_age => {
                    self.goods.shops.open[town][index].apprentice = None;
                    self.goods.shops.bosses.learnt.insert(id, master);
                    let names = [("{boss}", master), ("{name}", id)];
                    let line = &bossing().learnt;
                    let event =
                        self.tell_shop(world, town, kind, EventKind::Work, line, &names, None);
                    self.psyche_tone(event, felt::LEARNT);
                }
                Some(id) => {
                    let skill = match kind.skill() {
                        Skill::Baking => &mut self.goods.homes.baking[id],
                        Skill::Building => &mut self.goods.homes.building[id],
                    };
                    *skill = (*skill + rule.teaches).min(rule.most).max(*skill);
                    let shop = &self.goods.shops.open[town][index];
                    if !self.of_the_house(shop, id) {
                        let manner = self.shop_manner(shop);
                        self.move_opinion(id, master, bossing().treated[manner as usize]);
                    }
                }
                None => {
                    if shop.closed_until > self.day || shop.workers.is_empty() {
                        continue;
                    }
                    let Some(id) = self.next_apprentice(world, town, shop, master) else {
                        continue;
                    };
                    self.goods.shops.open[town][index].apprentice = Some(id);
                    self.goods.shops.bosses.totals.apprentices += 1;
                    let names = [("{boss}", master), ("{name}", id)];
                    let line = &bossing().begins;
                    let event =
                        self.tell_shop(world, town, kind, EventKind::Work, line, &names, None);
                    self.psyche_tone(event, felt::BEGINS);
                }
            }
        }
    }

    fn years(&self, world: &World, id: usize) -> u32 {
        world.people[id].age(self.day / DAYS_PER_MONTH)
    }

    fn still_there(&self, world: &World, town: usize, id: usize) -> bool {
        world.people[id].died.is_none() && world.people[id].town == town
    }

    /// Whether somebody is learning in one of the town's workshops.
    pub(super) fn is_apprentice(&self, town: usize, id: usize) -> bool {
        let mut shops = self.goods.shops.open[town].iter();
        shops.any(|shop| shop.apprentice == Some(id))
    }

    /// A child of the house first, then whoever the master and the child get on best with, and whoever
    /// has already helped with it at home.
    fn next_apprentice(
        &self,
        world: &World,
        town: usize,
        shop: &Workshop,
        master: usize,
    ) -> Option<usize> {
        let rule = &bossing().apprentice;
        let refuse = bossing().refuse_at;
        let here = world.living.iter().copied();
        here.filter(|&id| {
            (rule.from_age..rule.to_age - 1).contains(&self.years(world, id))
                && self.still_there(world, town, id)
                && !self.is_apprentice(town, id)
                && self.opinion_of(id, master) > refuse
                && self.opinion_of(master, id) > refuse
        })
        .max_by_key(|&id| {
            let liked =
                i32::from(self.opinion_of(id, master)) + i32::from(self.opinion_of(master, id));
            (
                self.of_the_house(shop, id),
                self.lives[master].children.contains(&id),
                liked,
                self.skill_in(id, shop.kind.skill()),
                std::cmp::Reverse(id),
            )
        })
    }

    /// Whoever learnt with a dead owner who left no family, and gets the workshop.
    pub(in super::super::super::super) fn shop_heir(
        &mut self,
        world: &World,
        holding: usize,
        dead: usize,
        cause: usize,
    ) -> Option<usize> {
        let HoldingKind::Workshop(kind) = self.holdings()[holding].kind else {
            return None;
        };
        let town = self.holdings()[holding].town;
        let learnt = self.goods.shops.bosses.learnt.iter();
        let heir = learnt
            .filter(|&(&id, &master)| {
                master == dead
                    && self.still_there(world, town, id)
                    && self.workplace(id) == Some(kind)
                    && self.opinion_of(id, dead) >= 0
            })
            .max_by_key(|&(&id, _)| (self.skill_in(id, kind.skill()), std::cmp::Reverse(id)))
            .map(|(&id, _)| id)?;
        let names = [("{old}", dead), ("{name}", heir)];
        let line = &bossing().heir;
        let event = self.tell_shop(
            world,
            town,
            kind,
            EventKind::Goods,
            line,
            &names,
            Some(cause),
        );
        self.psyche_tone(event, felt::LEFT_TO);
        self.goods.shops.bosses.totals.heirs += 1;
        Some(heir)
    }

    /// Whoever parted badly with the boss of the town's oven and bakes for the street now: against whom, and what came
    /// between them.
    pub(in super::super::super) fn rival_of(
        &self,
        town: usize,
        id: usize,
    ) -> Option<(usize, usize)> {
        let parted = self.goods.shops.bosses.parted.get(&id).copied();
        parted.filter(|&(boss, _)| {
            self.shop_boss(town, WorkshopKind::Bakery) == Some(boss)
                && self.lives[boss].death.is_none()
                && self.opinion_of(id, boss) <= bossing().refuse_at
        })
    }

    pub(in super::super::super) fn rival_line() -> &'static str {
        &bossing().rival
    }
}
