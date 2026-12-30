//! Building a workshop: the coin is put together first, and goes out by the day to a crew led by
//! somebody who knows. What is left of it is the till of its first month.
use super::*;

/// A workshop being built.
#[derive(Debug, Clone)]
pub(in super::super) struct Site {
    pub town: usize,
    pub kind: WorkshopKind,
    /// Set aside to pay the crew, and the first month of whoever will work there.
    pub chest: u64,
    leader: usize,
    crew: Vec<usize>,
    days: u32,
    day_pay: u64,
    began: u32,
    /// The order it answers to, if somebody gave one.
    order: Option<usize>,
}

/// What a town may still need to start a workshop, in the order it is looked at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Missing {
    Knowledge,
    /// Whoever rules forbids it.
    Banned,
    /// It has one already, or is building it.
    Room,
    /// One closed not long ago.
    Time,
    Oven,
    Hands,
    Customers,
    Grain,
    Builder,
    Baker,
    Coin,
}

impl Missing {
    pub const ALL: [Self; 11] = [
        Self::Knowledge,
        Self::Banned,
        Self::Room,
        Self::Time,
        Self::Oven,
        Self::Hands,
        Self::Customers,
        Self::Grain,
        Self::Builder,
        Self::Baker,
        Self::Coin,
    ];
}

/// Who pays for a workshop.
#[derive(Debug, Default)]
struct Bill {
    public: u64,
    each: u64,
    homes: Vec<usize>,
}

/// Days of the week a site is worked on.
const SITE_DAYS: [u32; 2] = [1, 4];

impl Campaign {
    /// How far a workshop that a town is building has got.
    pub fn raising_shop(&self, town: usize, kind: WorkshopKind) -> Option<Raising> {
        let mut sites = self.goods.shops.sites.iter();
        let site = sites.find(|site| site.town == town && site.kind == kind)?;
        let rule = rules().workshops.of(kind);
        Some(Raising {
            left: site.days,
            of: rule.gather_days + rule.build_days,
            builder: site.leader,
            helpers: site.crew.clone(),
        })
    }

    /// What a workshop costs today: days of a crew and a month of its wages.
    pub(in super::super::super) fn site_cost(&self, town: usize, kind: WorkshopKind) -> u64 {
        let rule = rules().workshops.of(kind);
        let day = self.goods.homes.day_wage[town].max(1);
        day * u64::from(rule.gather_days + rule.build_days + DAYS_PER_MONTH)
    }

    /// Whether a town has, or is building, a workshop of a kind.
    pub(in super::super) fn has_shop(&self, town: usize, kind: WorkshopKind) -> bool {
        let shops = &self.goods.shops;
        shops.open[town].iter().any(|shop| shop.kind == kind)
            || shops
                .sites
                .iter()
                .any(|site| site.town == town && site.kind == kind)
    }

    /// The first thing a town still needs before a workshop of a kind can be started, if any.
    pub fn shop_missing(&self, world: &World, town: usize, kind: WorkshopKind) -> Option<Missing> {
        let mut all = Missing::ALL.into_iter();
        all.find(|&what| self.lacks(world, town, kind, what))
    }

    pub(in super::super) fn lacks(
        &self,
        world: &World,
        town: usize,
        kind: WorkshopKind,
        what: Missing,
    ) -> bool {
        let rule = &rules().workshops;
        match what {
            Missing::Knowledge => self.goods.places[town].step < GoodsStep::Workshops,
            Missing::Banned => kind == WorkshopKind::Brewery && self.brewing_banned(town),
            Missing::Room => self.has_shop(town, kind),
            Missing::Time => self.goods.shops.rest_until[town][kind as usize] > self.day,
            Missing::Oven => {
                kind != WorkshopKind::Bakery && self.working(town, WorkshopKind::Bakery).is_none()
            }
            Missing::Hands => self.shop_room(world, town) <= self.shop_hands(town),
            Missing::Customers if kind == WorkshopKind::Brewery => self.few_drinkers(town),
            Missing::Customers => self.goods.neighbours.asked[town] < rule.asked_from,
            Missing::Grain => self.grain_days(world, town) < rule.of(kind).grain_days,
            Missing::Builder => self.site_leader(world, town).is_none(),
            Missing::Baker => {
                kind == WorkshopKind::Bakery && self.first_baker(world, town).is_none()
            }
            Missing::Coin => {
                let cost = self.site_cost(town, kind);
                self.who_pays(world, town, cost).is_none()
            }
        }
    }

    /// Starts at most one workshop: the oven, then the mill that grinds for it, then the brewery.
    pub(super) fn open_site(&mut self, world: &World, town: usize) {
        if self.goods.places[town].step < GoodsStep::Workshops {
            return;
        }
        let kinds = [
            WorkshopKind::Bakery,
            WorkshopKind::Mill,
            WorkshopKind::Brewery,
        ];
        let next = kinds
            .into_iter()
            .find(|&kind| self.shop_missing(world, town, kind).is_none());
        if let Some(kind) = next {
            self.begin_site(world, town, kind, None);
        }
    }

    /// Puts the coin together and calls the crew. False, and nothing paid, if either is missing.
    pub(in super::super) fn begin_site(
        &mut self,
        world: &World,
        town: usize,
        kind: WorkshopKind,
        order: Option<usize>,
    ) -> bool {
        let rule = rules().workshops.of(kind);
        let cost = self.site_cost(town, kind);
        let (Some(leader), Some(bill)) = (
            self.site_leader(world, town),
            self.who_pays(world, town, cost),
        ) else {
            return false;
        };
        for &home in &bill.homes {
            self.homes[home].coins -= bill.each;
        }
        self.treasury[town] -= bill.public;
        self.goods.shops.sites.push(Site {
            town,
            kind,
            chest: bill.public + bill.each * bill.homes.len() as u64,
            leader,
            crew: Vec::new(),
            days: rule.gather_days + rule.build_days,
            day_pay: self.goods.homes.day_wage[town].max(1),
            began: self.day,
            order,
        });
        true
    }

    pub(super) fn site_leader(&self, world: &World, town: usize) -> Option<usize> {
        let hands = self.hands_for_hire(world, town);
        let best = hands.builders.first().copied();
        best.filter(|&(knows, _)| knows >= rules().workshops.know)
            .map(|(_, id)| id)
    }

    /// The treasury gives what it has above its works reserve, and the richest fifth of homes the
    /// rest in equal parts, none of them more than a small share of what it has. All or nothing.
    fn who_pays(&self, world: &World, town: usize, cost: u64) -> Option<Bill> {
        let spare = self.treasury[town].saturating_sub(self.works_reserve(world, town));
        let public = spare.min(cost);
        let mut bill = Bill {
            public,
            ..Bill::default()
        };
        if public == cost {
            return Some(bill);
        }
        let mut homes: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&home| self.homes[home].town == town)
            .collect();
        homes.sort_by_key(|&home| (std::cmp::Reverse(self.purse(home)), home));
        homes.truncate(homes.len().div_ceil(5));
        bill.each = (cost - public).div_ceil(homes.len().max(1) as u64);
        // The poorest of them is the last.
        let least = self.purse(*homes.last()?);
        let most = least * rules().workshops.rich_ask_permille / 1_000;
        bill.homes = homes;
        (bill.each <= most).then_some(bill)
    }

    /// The day's work on every site.
    pub(in super::super) fn daily_sites(&mut self, world: &mut World) {
        let sites = std::mem::take(&mut self.goods.shops.sites);
        for mut site in sites {
            let late = self.day - site.began > rules().workshops.most_days;
            if late || self.goods.places[site.town].step < GoodsStep::Workshops {
                self.treasury[site.town] += site.chest;
                continue;
            }
            if SITE_DAYS.contains(&(self.day % DAYS_PER_WEEK)) {
                self.site_day(world, &mut site);
            }
            if site.days == 0 {
                self.finish_site(world, site);
            } else {
                self.goods.shops.sites.push(site);
            }
        }
    }

    /// Stops building one: what was set aside goes to the treasury.
    pub(in super::super) fn drop_site(&mut self, town: usize, kind: WorkshopKind) {
        if self.building_shop(town, kind) {
            self.rest_shop(town, kind);
        }
        let treasury = &mut self.treasury[town];
        self.goods.shops.sites.retain(|site| {
            let goes = site.town == town && site.kind == kind;
            *treasury += if goes { site.chest } else { 0 };
            !goes
        });
    }

    fn site_day(&mut self, world: &World, site: &mut Site) {
        let fit = |campaign: &Self, id: usize| {
            campaign.can_work(world, id)
                && world.people[id].town == site.town
                && campaign.workplace(id).is_none()
        };
        if !fit(self, site.leader) {
            match self.site_leader(world, site.town) {
                Some(next) if fit(self, next) => site.leader = next,
                _ => return,
            }
        }
        site.crew.retain(|&id| fit(self, id) && id != site.leader);
        let others = rules().workshops.crew - 1;
        if site.crew.len() < others {
            let hands = self.hands_for_hire(world, site.town);
            for id in hands.gatherers {
                if site.crew.len() == others {
                    break;
                }
                if id != site.leader && !site.crew.contains(&id) && fit(self, id) {
                    site.crew.push(id);
                }
            }
        }
        for id in std::iter::once(site.leader).chain(site.crew.iter().copied()) {
            if site.days > 0 && self.goods.homes.away.insert(id) {
                site.days -= 1;
                site.chest -= site.day_pay;
                let home = self.lives[id].household;
                self.homes[home].coins += site.day_pay;
            }
        }
    }

    fn finish_site(&mut self, world: &mut World, site: Site) {
        let (town, kind) = (site.town, site.kind);
        let learnt = &mut self.goods.homes.building[site.leader];
        *learnt = (*learnt + rules().making.built_teaches).min(1_000);
        self.goods.shops.totals.opened[kind as usize] += 1;
        self.goods.shops.open[town].push(Workshop::new(kind, self.day, site.chest));
        self.goods.shops.open[town].sort_by_key(|shop| shop.kind);
        self.staff_shops(world, town);
        self.name_bosses(world, town);
        self.price_shops(town);
        let shops = &self.goods.shops.open[town];
        let first = shops
            .iter()
            .find(|shop| shop.kind == kind)
            .and_then(|shop| shop.workers.first().copied());
        let mut actors = vec![site.leader];
        actors.extend(first.filter(|&id| id != site.leader));
        let name = |id: usize| world.people[id].name(id);
        let text = rules()
            .workshops
            .of(kind)
            .opens
            .replace("{town}", TOWN_NAMES[town])
            .replace("{builder}", &name(site.leader))
            .replace(
                "{worker}",
                &first.map_or_else(|| "quien sepa".to_owned(), name),
            );
        let cause = site.order.or(self.goods.places[town].event);
        let opened = self.event_add(EventKind::Goods, Some(town), &actors, cause, text.clone());
        self.psyche_tone(opened, 1);
        if self.bosses_enabled() {
            let holding = self.own_shop(town, kind, opened);
            let mut shops = self.goods.shops.open[town].iter_mut();
            if let Some(shop) = shops.find(|shop| shop.kind == kind) {
                shop.holding = Some(holding);
            }
        }
        world.log(text);
    }

    /// Somebody opens a mill today, however little their town knows.
    #[cfg(test)]
    pub(in super::super::super) fn test_opens_a_mill(&mut self, world: &mut World, leader: usize) {
        let site = Site {
            town: world.people[leader].town,
            kind: WorkshopKind::Mill,
            chest: 0,
            leader,
            crew: Vec::new(),
            days: 0,
            day_pay: 1,
            began: self.day,
            order: None,
        };
        self.finish_site(world, site);
    }
}
