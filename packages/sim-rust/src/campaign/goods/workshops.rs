//! The town's workshops: a mill and an oven that whoever knows builds for pay, where a few people
//! do only that. They live off their till; one that cannot closes, and nothing is left owing.
use super::*;
use std::collections::BTreeMap;

pub(super) mod beer;
pub(super) mod bosses;
pub(super) mod sites;
pub(super) mod staff;
#[cfg(test)]
pub(super) mod tests;

pub use beer::BeerTotals;
pub use bosses::{Absence, BossTotals, ShopMatter, Style};
pub(in super::super) use bosses::{HelpEnds, ShopAsk};
pub use sites::Missing;
use sites::Site;

/// Stable order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkshopKind {
    Mill,
    Bakery,
    Brewery,
}

impl WorkshopKind {
    pub const ALL: [Self; 3] = [Self::Mill, Self::Bakery, Self::Brewery];

    pub fn name(self) -> &'static str {
        match self {
            Self::Mill => "molino",
            Self::Bakery => "horno",
            Self::Brewery => "cervecería",
        }
    }

    /// What whoever works there has to know.
    pub fn skill(self) -> Skill {
        match self {
            Self::Mill => Skill::Building,
            Self::Bakery | Self::Brewery => Skill::Baking,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workshop {
    pub kind: WorkshopKind,
    pub since: u32,
    pub till: u64,
    pub workers: Vec<usize>,
    /// Days of the week each of them works here; the rest, in the fields.
    pub days: u32,
    /// Shut by a fire until this day.
    pub closed_until: u32,
    /// Months in a row it has neither earned its wages nor had them in the till.
    pub bad_months: u8,
    /// People it serves this month, and what each pays.
    pub served: u32,
    pub price: u64,
    /// What last month left it, or cost it.
    pub balance: i64,
    /// With option `bosses`: its record among the holdings, who runs it and who learns there.
    pub holding: Option<usize>,
    pub boss: Option<usize>,
    pub apprentice: Option<usize>,
    /// Working days in a row that each worker has been away.
    missed: BTreeMap<usize, u32>,
    /// Months in a row its owner paid for, and months without a bad one.
    covered: u8,
    good: u8,
    /// Its boss sends somebody home this month, and does with one less.
    cut: bool,
    smaller: bool,
    /// This month's coins in, and what it owed for wages and flour.
    income: u64,
    wages: u64,
    /// It has not had a month of customers yet.
    fresh: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct KindRule {
    pub gather_days: u32,
    pub build_days: u32,
    pub grain_days: u32,
    pub opens: String,
    pub closes: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Workshops {
    asked_from: u32,
    know: u16,
    crew: usize,
    most_days: u32,
    rich_ask_permille: u64,
    margin_percent: u64,
    hands_permille: usize,
    baker_serves: u32,
    by_hand_percent: u32,
    miller_serves: u32,
    water_miller_serves: u32,
    water_mill: String,
    people_per_wood: u64,
    float_coins: u64,
    bad_months: u8,
    fewest_served: u32,
    close_grain_days: u32,
    fire_months: u32,
    rest_months: u32,
    from_age: u32,
    to_age: u32,
    flour_keep_days: u64,
    flour_energy: u8,
    fire: String,
    pub mill: KindRule,
    pub bakery: KindRule,
    pub brewery: KindRule,
    beer: beer::BeerRule,
}

impl Workshops {
    pub fn valid(&self) -> bool {
        self.crew > 0
            && self.baker_serves > 0
            && self.miller_serves > 0
            && self.water_miller_serves > 0
            && self.people_per_wood > 0
            && self.beer.valid()
            && discoveries::technique_ids().contains(&self.water_mill.as_str())
    }

    pub fn flour_keep_days(&self) -> u64 {
        self.flour_keep_days
    }

    pub fn flour_energy(&self) -> u8 {
        self.flour_energy
    }

    fn of(&self, kind: WorkshopKind) -> &KindRule {
        match kind {
            WorkshopKind::Mill => &self.mill,
            WorkshopKind::Bakery => &self.bakery,
            WorkshopKind::Brewery => &self.brewery,
        }
    }

    /// Days of baking a week for so many people; without a mill they grind by hand too.
    fn baker_days(&self, people: u32, mill: bool) -> u32 {
        let percent = if mill { 100 } else { self.by_hand_percent };
        days_a_week(people * percent, self.baker_serves * 100)
    }

    fn miller_days(&self, people: u32, water: bool) -> u32 {
        let serves = if water {
            self.water_miller_serves
        } else {
            self.miller_serves
        };
        days_a_week(people, serves)
    }
}

/// Days of work a week for so many people, when somebody who works all week serves `serves`.
fn days_a_week(people: u32, serves: u32) -> u32 {
    (people * DAYS_PER_WEEK).div_ceil(serves).max(1)
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShopTotals {
    /// By `WorkshopKind`.
    pub opened: [u32; 3],
    pub closed: [u32; 3],
}

#[derive(Debug, Clone, Default)]
pub(super) struct Shops {
    open: [Vec<Workshop>; MAX_TOWNS],
    pub(super) sites: Vec<Site>,
    /// Who works in one, and how many days a week.
    pub(super) staff: BTreeMap<usize, (WorkshopKind, u32)>,
    /// The day from which a kind that closed may open again.
    rest_until: [[u32; 3]; MAX_TOWNS],
    totals: ShopTotals,
    beer: [beer::Cellar; MAX_TOWNS],
    beer_totals: BeerTotals,
    bosses: bosses::Bosses,
}

impl Workshop {
    fn new(kind: WorkshopKind, since: u32, till: u64) -> Self {
        Self {
            kind,
            since,
            till,
            workers: Vec::new(),
            days: DAYS_PER_WEEK,
            closed_until: 0,
            bad_months: 0,
            served: 0,
            price: 0,
            balance: 0,
            holding: None,
            boss: None,
            apprentice: None,
            missed: BTreeMap::new(),
            covered: 0,
            good: 0,
            cut: false,
            smaller: false,
            income: 0,
            wages: 0,
            fresh: true,
        }
    }
}

impl Campaign {
    pub fn workshops(&self, town: usize) -> &[Workshop] {
        &self.goods.shops.open[town]
    }

    /// The workshop a person works in.
    pub fn workplace(&self, person: usize) -> Option<WorkshopKind> {
        self.goods.shops.staff.get(&person).map(|&(kind, _)| kind)
    }

    /// Whether a person spends today in the workshop instead of the fields.
    pub fn at_shop_today(&self, person: usize) -> bool {
        let staff = self.goods.shops.staff.get(&person);
        staff.is_some_and(|&(_, days)| (self.day + person as u32) % DAYS_PER_WEEK < days)
    }

    /// Whether a workshop is most of a person's week: then the fields do not count on them.
    pub(in super::super) fn lives_off_shop(&self, person: usize) -> bool {
        let staff = self.goods.shops.staff.get(&person);
        staff.is_some_and(|&(_, days)| days > DAYS_PER_WEEK / 2)
    }

    pub fn shop_totals(&self) -> ShopTotals {
        self.goods.shops.totals
    }

    /// Coins in tills and set aside for building sites.
    pub(in super::super) fn shop_coins(&self) -> u64 {
        let shops = &self.goods.shops;
        let tills: u64 = shops.open.iter().flatten().map(|shop| shop.till).sum();
        tills + shops.sites.iter().map(|site| site.chest).sum::<u64>()
    }

    /// Wood that the town's oven burns in a month.
    pub(in super::super) fn shop_wood(&self, town: usize) -> u64 {
        let served = self
            .working(town, WorkshopKind::Bakery)
            .map_or(0, |i| u64::from(self.goods.shops.open[town][i].served));
        served / rules().workshops.people_per_wood
    }

    /// Whether a technique acts today: with this layer a water mill is a mill that somebody runs.
    pub(in super::super) fn technique_acts(&self, id: &str, town: usize) -> bool {
        !self.goods.on
            || id != rules().workshops.water_mill
            || self.working(town, WorkshopKind::Mill).is_some()
    }

    /// The place in the town's list of a workshop that is open and has somebody in it.
    pub(super) fn working(&self, town: usize, kind: WorkshopKind) -> Option<usize> {
        self.goods.shops.open[town].iter().position(|shop| {
            shop.kind == kind && shop.closed_until <= self.day && !shop.workers.is_empty()
        })
    }

    /// The month of the town's workshops: last month's accounts, who works in them, what they ask
    /// for their work, and a new one if the town wants it and can pay.
    pub(super) fn monthly_shops(&mut self, world: &mut World) {
        for town in 0..self.town_count {
            self.count_thirst(town);
            self.settle_shops(world, town);
            self.name_bosses(world, town);
            self.month_at_work(world, town);
            self.lay_off(world, town);
            self.staff_shops(world, town);
            self.name_bosses(world, town);
            self.teach(world, town);
            self.price_shops(town);
            self.ask_manner(town);
            self.open_site(world, town);
        }
        self.bosses_month();
    }

    fn settle_shops(&mut self, world: &mut World, town: usize) {
        let rule = &rules().workshops;
        let float = self.indexed(rule.float_coins);
        let hungry = self.too_hungry_for_shops(world, town);
        let nobody_bakes = self.nobody_bakes(world, town);
        let mut shops = std::mem::take(&mut self.goods.shops.open[town]);
        let mut closing = Vec::new();
        for shop in &mut shops {
            let known = self.goods.places[town].step >= GoodsStep::Workshops;
            let idle = nobody_bakes && shop.kind == WorkshopKind::Bakery;
            if !known || hungry || idle {
                closing.push(shop.kind);
                continue;
            }
            if shop.fresh || shop.closed_until > self.day {
                (shop.income, shop.wages) = (0, 0);
                continue;
            }
            shop.balance = shop.income as i64 - shop.wages as i64;
            let short = shop.wages.saturating_sub(shop.income);
            // A lean month is lived off the till; only one that the till cannot carry is bad.
            if short > 0 && shop.till < shop.wages / 2 {
                shop.good = 0;
                if self.shop_family(shop).is_some() {
                    let carried = self.lean_month(world, town, shop, short);
                    shop.bad_months += u8::from(!carried);
                } else {
                    shop.bad_months += 1;
                    let help = short.min(float).min(self.treasury[town]);
                    self.treasury[town] -= help;
                    shop.till += help;
                }
            } else {
                shop.bad_months = 0;
                if short > 0 {
                    self.thin_month(shop);
                } else {
                    self.good_month(shop);
                }
            }
            // Each beer is one of a treat, not a month of somebody's bread.
            let few = shop.kind != WorkshopKind::Brewery && shop.served < rule.fewest_served;
            let keep = float + shop.wages;
            let spare = shop.till.saturating_sub(keep);
            shop.till -= spare;
            self.share_out(shop, town, spare);
            if shop.bad_months >= rule.bad_months || few {
                closing.push(shop.kind);
            }
            (shop.income, shop.wages) = (0, 0);
        }
        self.goods.shops.open[town] = shops;
        let lost = self.last_baker_gone(town);
        for kind in closing {
            let place = &self.goods.places[town];
            let forgot = place.step < GoodsStep::Workshops;
            let cause = if forgot {
                place.event
            } else if kind == WorkshopKind::Bakery && nobody_bakes {
                lost
            } else {
                self.weather_causes[town].filter(|_| hungry)
            };
            self.close_shop(world, town, kind, cause);
        }
    }

    /// Coin that a till can spare: to its owners, or to the treasury of a town that owns it.
    fn share_out(&mut self, shop: &Workshop, town: usize, coins: u64) {
        match shop.holding {
            Some(holding) => {
                let families = self.pay_shop_owners(holding, coins);
                self.goods.shops.bosses.note_earned(families);
            }
            None => self.treasury[town] += coins,
        }
    }

    /// Nobody opens one of these again for a while.
    fn rest_shop(&mut self, town: usize, kind: WorkshopKind) {
        let rest = rules().workshops.rest_months * DAYS_PER_MONTH;
        self.goods.shops.rest_until[town][kind as usize] = self.day + rest;
    }

    /// Closes for good: the till to the treasury, the people back to the fields.
    pub(super) fn close_shop(
        &mut self,
        world: &mut World,
        town: usize,
        kind: WorkshopKind,
        cause: Option<usize>,
    ) {
        if kind == WorkshopKind::Brewery {
            self.empty_cellar(town);
        }
        let shops = &mut self.goods.shops;
        let Some(place) = shops.open[town].iter().position(|shop| shop.kind == kind) else {
            return;
        };
        let shop = shops.open[town].remove(place);
        for id in &shop.workers {
            shops.staff.remove(id);
        }
        shops.totals.closed[kind as usize] += 1;
        self.share_out(&shop, town, shop.till);
        self.rest_shop(town, kind);
        if kind == WorkshopKind::Bakery {
            // Nobody finishes a mill for an oven that is gone.
            self.drop_site(town, WorkshopKind::Mill);
        }
        let text = rules()
            .workshops
            .of(kind)
            .closes
            .replace("{town}", TOWN_NAMES[town]);
        let event = self.event_add(
            EventKind::Goods,
            Some(town),
            &shop.workers,
            cause,
            text.clone(),
        );
        self.shop_closed(&shop, event);
        world.log(text);
    }

    /// A fire in the town: its workshops shut until they are put right.
    pub(in super::super) fn shut_shops(&mut self, town: usize, fire: usize) {
        let rule = &rules().workshops;
        let until = self.day + rule.fire_months * DAYS_PER_MONTH;
        let shops = &mut self.goods.shops;
        if shops.open[town].is_empty() {
            return;
        }
        let mut sent = Vec::new();
        for shop in &mut shops.open[town] {
            shop.closed_until = until;
            shop.served = 0;
            shop.fresh = true;
            sent.append(&mut shop.workers);
        }
        for id in &sent {
            shops.staff.remove(id);
        }
        let text = rule.fire.replace("{town}", TOWN_NAMES[town]);
        self.event_add(EventKind::Goods, Some(town), &sent, Some(fire), text);
    }
}
