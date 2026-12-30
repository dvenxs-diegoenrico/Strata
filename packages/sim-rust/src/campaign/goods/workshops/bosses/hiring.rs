//! Whom a boss takes, whom they keep and who leaves them.
use super::*;

/// Household, wage, skill and place of somebody who could be taken.
type Candidate = usize;

impl Campaign {
    /// Whether these two would work together: neither thinks too badly of the other.
    fn would_work(&self, boss: usize, id: usize) -> bool {
        let refuse = bossing().refuse_at;
        boss == id || self.opinion_of(id, boss) > refuse && self.opinion_of(boss, id) > refuse
    }

    pub(super) fn who_could(
        &self,
        world: &World,
        town: usize,
        shop: &Workshop,
        fit: impl Fn(&Self, usize) -> bool,
    ) -> Vec<Candidate> {
        let here = world.living.iter().copied();
        here.filter(|&id| {
            !shop.workers.contains(&id)
                && self.workplace(id).is_none()
                && !self.is_apprentice(town, id)
                && self.hireable(world, town, id)
                && self.absence(id).is_none()
                && shop.boss.is_none_or(|boss| self.would_work(boss, id))
                && fit(self, id)
        })
        .collect()
    }

    /// Of the owner's home or taught there, and knows enough: they come before anybody else.
    fn comes_first(&self, shop: &Workshop, id: usize) -> bool {
        let theirs =
            self.of_the_house(shop, id) || shop.boss.is_some() && self.learnt_with(id) == shop.boss;
        theirs && self.skill_in(id, shop.kind.skill()) >= bossing().known_from
    }

    /// Of some people, whoever knows most, whoever earns least and whoever has least among those who
    /// know about as much as the best.
    fn picks(&self, kind: WorkshopKind, among: &[Candidate]) -> Option<[usize; 3]> {
        let knows = |id: usize| self.skill_in(id, kind.skill());
        let all = || among.iter().copied();
        let best = all().min_by_key(|&id| (std::cmp::Reverse(knows(id)), id))?;
        let cheap =
            all().min_by_key(|&id| (self.wage_permille(id), std::cmp::Reverse(knows(id)), id))?;
        let alike = knows(best).saturating_sub(bossing().alike_skill);
        let poorest = all().filter(|&id| knows(id) >= alike).min_by_key(|&id| {
            let home = self.lives[id].household;
            (self.purse(home) / self.bread_cost(home).max(1), id)
        })?;
        Some([best, cheap, poorest])
    }

    /// Whom a workshop takes for a free place, among those who `fit`.
    pub(in super::super) fn take_on(
        &mut self,
        world: &World,
        town: usize,
        shop: &Workshop,
        fit: impl Fn(&Self, usize) -> bool,
    ) -> Option<usize> {
        let could = self.who_could(world, town, shop, fit);
        let (first, rest): (Vec<_>, Vec<_>) = could
            .into_iter()
            .partition(|&id| self.comes_first(shop, id));
        let knows = |id: usize| self.skill_in(id, shop.kind.skill());
        let known = first
            .into_iter()
            .min_by_key(|&id| (std::cmp::Reverse(knows(id)), id));
        if known.is_some() {
            return known;
        }
        let picks = self.picks(shop.kind, &rest)?;
        let taken = match self.shop_manner(shop) {
            Style::Even => picks[0],
            Style::Hard => picks[1],
            Style::Kind => picks[2],
        };
        self.ask_hire(world, town, shop, taken, picks);
        Some(taken)
    }

    /// The month between a boss and those who work for them: who was away too long, what they think of
    /// each other, who cannot stand it any more and what each has learnt.
    pub(in super::super) fn month_at_work(&mut self, world: &World, town: usize) {
        if !self.bosses_enabled() {
            return;
        }
        for index in 0..self.goods.shops.open[town].len() {
            let shop = &self.goods.shops.open[town][index];
            let (workers, boss) = (shop.workers.clone(), shop.boss);
            for id in workers {
                let shop = &self.goods.shops.open[town][index];
                let Some(boss) = boss.filter(|&boss| boss != id && !self.of_the_house(shop, id))
                else {
                    continue;
                };
                if world.people[id].died.is_none() && world.people[id].town == town {
                    self.month_of_a_worker(world, [town, index], boss, id);
                }
            }
        }
    }

    fn month_of_a_worker(&mut self, world: &World, place: [usize; 2], boss: usize, id: usize) {
        let rule = bossing();
        let [town, index] = place;
        let manner = self.shop_manner(&self.goods.shops.open[town][index]);
        self.move_opinion(id, boss, rule.treated[manner as usize]);
        if (self.day / DAYS_PER_MONTH).is_multiple_of(rule.lesson_months) {
            match manner {
                Style::Hard if self.greed(id) >= rule.hard_nature => {
                    self.live_work(id, rule.under_hard);
                }
                Style::Hard => self.live_work(id, -rule.under_hard),
                Style::Kind => self.live_work(id, rule.under_kind),
                Style::Even => {}
            }
        }
        if self.opinion_of(id, boss) <= rule.leave_at {
            let kind = self.goods.shops.open[town][index].kind;
            let names = [("{boss}", boss), ("{name}", id)];
            let cause = self.goods.shops.bosses.parted.get(&id).copied();
            let cause = cause
                .filter(|&(old, _)| old == boss)
                .map(|(_, event)| event);
            let line = &rule.leaves;
            let event = self.tell_shop(world, town, kind, EventKind::Work, line, &names, cause);
            self.psyche_tone(event, felt::WALKED_OUT);
            self.part_with(town, index, id, event);
            self.goods.shops.bosses.totals.left += 1;
            self.live_work(boss, rule.walked_out);
        }
    }

    /// The day's last word of the boss about whoever has been away too many days of work in a row: told,
    /// or asked, once for each time.
    pub(in super::super) fn look_at_absent(&mut self, world: &World, town: usize) {
        for index in 0..self.goods.shops.open[town].len() {
            let shop = &self.goods.shops.open[town][index];
            let alive = |id: usize| world.people[id].died.is_none();
            let Some(boss) = shop
                .boss
                .filter(|&id| alive(id) && world.people[id].town == town)
            else {
                continue;
            };
            let long = shop.missed.iter();
            let long: Vec<_> = long
                .filter(|&(id, &days)| days == bossing().replace_days && *id != boss)
                .filter(|&(id, _)| shop.workers.contains(id) && alive(*id))
                .map(|(&id, &days)| (id, days))
                .collect();
            let mut short = false;
            for (id, days) in long {
                // Counted no further until they are back.
                self.goods.shops.open[town][index]
                    .missed
                    .insert(id, days + 1);
                if self.ask_absence(world, town, index, boss, id, days) {
                    continue;
                }
                if self.manner_to(boss, id) == Style::Hard {
                    self.replace_absent(world, town, index, id);
                    short = true;
                } else {
                    self.keep_worker(world, town, index, id);
                }
            }
            if short {
                self.staff_shops(world, town);
            }
        }
    }

    /// The manner of a boss with one of their people: what the player chose, or their own.
    fn manner_to(&self, boss: usize, id: usize) -> Style {
        self.chosen_manner(boss)
            .unwrap_or_else(|| self.manner_with(boss, Some(id)))
    }

    /// Somebody stops working in a workshop.
    fn part_with(&mut self, town: usize, index: usize, id: usize, event: usize) {
        let shops = &mut self.goods.shops;
        let shop = &mut shops.open[town][index];
        shop.workers.retain(|&worker| worker != id);
        shop.missed.remove(&id);
        shops.staff.remove(&id);
        if let Some(boss) = shop.boss {
            shops.bosses.parted.insert(id, (boss, event));
        }
    }

    /// Why somebody is away, in words, and the news behind it.
    pub(in super::super::super::super) fn why_away(
        &self,
        id: usize,
    ) -> (&'static str, Option<usize>) {
        let rule = bossing();
        match self.absence(id) {
            Some(Absence::Mourning) => (&rule.mourning, self.mourned(id)),
            _ => (&rule.ill, self.lives[id].illness_event()),
        }
    }

    fn tell_absence(
        &mut self,
        world: &World,
        place: [usize; 2],
        id: usize,
        line: &str,
    ) -> Option<usize> {
        let [town, index] = place;
        let shop = &self.goods.shops.open[town][index];
        let (boss, kind) = (shop.boss?, shop.kind);
        let (why, cause) = self.why_away(id);
        let names = [("{boss}", boss), ("{name}", id)];
        let line = line.replace("{why}", why);
        Some(self.tell_shop(world, town, kind, EventKind::Work, &line, &names, cause))
    }

    /// Somebody who has been away too long loses their place.
    pub(super) fn replace_absent(&mut self, world: &World, town: usize, index: usize, id: usize) {
        let rule = bossing();
        let line = &rule.replaced_line;
        let Some(event) = self.tell_absence(world, [town, index], id, line) else {
            return;
        };
        self.psyche_tone(event, felt::LOST);
        let boss = self.goods.shops.open[town][index].boss;
        self.part_with(town, index, id, event);
        if let Some(boss) = boss {
            self.move_opinion(id, boss, rule.replaced);
        }
        self.goods.shops.bosses.totals.replaced += 1;
    }

    /// Their place is kept. Only a kind boss's people hear of it as a kindness.
    pub(super) fn keep_worker(&mut self, world: &World, town: usize, index: usize, id: usize) {
        let rule = bossing();
        let shop = &self.goods.shops.open[town][index];
        let Some(boss) = shop.boss else { return };
        self.goods.shops.bosses.totals.kept += 1;
        if self.manner_to(boss, id) == Style::Kind {
            self.thank_for_the_place(world, town, index, boss, id);
        } else {
            self.move_opinion(id, boss, rule.kept / 2);
        }
    }

    pub(super) fn thank_for_the_place(
        &mut self,
        world: &World,
        town: usize,
        index: usize,
        boss: usize,
        id: usize,
    ) {
        if let Some(event) = self.tell_absence(world, [town, index], id, &bossing().kept_line) {
            self.psyche_tone(event, felt::KEPT);
        }
        self.move_opinion(id, boss, bossing().kept);
    }

    /// A bad month sends home the last who came and is not of the house, if somebody else is left.
    pub(in super::super) fn lay_off(&mut self, world: &World, town: usize) {
        for index in 0..self.goods.shops.open[town].len() {
            if std::mem::take(&mut self.goods.shops.open[town][index].cut) {
                self.send_home(world, town, index);
            }
        }
    }

    /// Whoever a bad month would send home: the last who came, if somebody else is left there or
    /// the owner's own people can do the work.
    pub(super) fn last_come(&self, world: &World, town: usize, shop: &Workshop) -> Option<usize> {
        let mut workers = shop.workers.iter().rev().copied();
        let last = workers.find(|&id| Some(id) != shop.boss && !self.of_the_house(shop, id))?;
        let baker = |c: &Self, id: usize| shop.kind != WorkshopKind::Bakery || c.knows_bread(id);
        let family = || {
            let could = self.who_could(world, town, shop, |c, id| {
                c.of_the_house(shop, id) && c.comes_first(shop, id) && baker(c, id)
            });
            !could.is_empty()
        };
        (shop.workers.len() > 1 || family()).then_some(last)
    }

    pub(super) fn send_home(&mut self, world: &World, town: usize, index: usize) {
        let rule = bossing();
        let shop = &self.goods.shops.open[town][index];
        let (Some(id), Some(boss)) = (self.last_come(world, town, shop), shop.boss) else {
            return;
        };
        let (kind, names) = (shop.kind, [("{boss}", boss), ("{name}", id)]);
        let line = &rule.laid_off_line;
        let event = self.tell_shop(world, town, kind, EventKind::Work, line, &names, None);
        self.psyche_tone(event, felt::LOST);
        self.part_with(town, index, id, event);
        self.goods.shops.open[town][index].smaller = true;
        self.move_opinion(id, boss, rule.laid_off);
        self.goods.shops.bosses.totals.laid_off += 1;
    }
}
