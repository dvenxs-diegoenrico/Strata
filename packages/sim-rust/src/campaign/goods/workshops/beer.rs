//! Beer: grain a town can spare, bought from the market, a week in the vat and four in the
//! barrel. Whoever treats themselves buys it first. Bread always comes before it.
use super::*;

#[cfg(test)]
mod tests;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct BeerRule {
    grain_week: u32,
    keep_days: u32,
    pub brewer_serves: u32,
    first_weeks: u32,
    asked_from: u32,
    growth_percent: u32,
    stop_grain_days: u32,
    most_percent: u64,
    from_age: u32,
    social: u8,
    stops: String,
}

impl BeerRule {
    pub fn valid(&self) -> bool {
        self.grain_week > 0 && self.brewer_serves > 0 && self.first_weeks > 0
    }
}

/// Weeks of beer for one adult, over the game, and the grain that went into them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BeerTotals {
    pub grain: u64,
    pub returned: u64,
    pub brewed: u64,
    pub sold: u64,
    pub spoiled: u64,
    /// Coins paid for it, and coins homes spent treating themselves, beer or not.
    pub coins: u64,
    pub treats: u64,
}

/// What a town has in the vat and in the barrels, in weeks of beer for one adult.
#[derive(Debug, Clone, Default)]
pub(super) struct Cellar {
    /// Still grain: it goes back to the market if the town runs short.
    vat: u32,
    vat_paid: u64,
    /// (day it was ready, weeks), oldest first.
    barrels: Vec<(u32, u32)>,
    sold: u32,
    /// Treats that could have paid for a beer, this month and the last.
    thirst: u32,
    asked: u32,
    /// What it means to have ready each week.
    aim: u32,
    price: u64,
    told_year: Option<u32>,
}

impl Campaign {
    /// Weeks of beer for one adult in the town's barrels.
    pub fn beer(&self, town: usize) -> u32 {
        let barrels = self.goods.shops.beer[town].barrels.iter();
        barrels.map(|&(_, weeks)| weeks).sum()
    }

    /// What a week of beer costs.
    pub fn beer_price(&self, town: usize) -> u64 {
        self.goods.shops.beer[town].price
    }

    pub fn beer_totals(&self) -> BeerTotals {
        self.goods.shops.beer_totals
    }

    /// Weeks of beer the town asks for, to know how many people should make it.
    pub(super) fn beer_wanted(&self, town: usize) -> u32 {
        self.goods.shops.beer[town].aim
    }

    /// A new month of treats, for a town that wonders whether to brew.
    pub(super) fn count_thirst(&mut self, town: usize) {
        let cellar = &mut self.goods.shops.beer[town];
        cellar.asked = std::mem::take(&mut cellar.thirst);
    }

    pub(super) fn few_drinkers(&self, town: usize) -> bool {
        self.goods.shops.beer[town].asked < rules().workshops.beer.asked_from
    }

    /// What a week of beer would cost in a town that has none: its grain, and a day's wage for each
    /// small batch.
    fn beer_guess(&self, town: usize) -> u64 {
        let rule = &rules().workshops;
        let weeks = rule.beer.first_weeks;
        let batch = self.beer_grain_cost(town, weeks) + self.goods.homes.day_wage[town];
        (batch * rule.margin_percent).div_ceil(u64::from(weeks) * 100)
    }

    fn beer_grain_cost(&self, town: usize, weeks: u32) -> u64 {
        let grain = u64::from(weeks * rules().workshops.beer.grain_week);
        let day = u64::from(intervention::GRAIN_PER_DAY);
        (grain * u64::from(self.markets[town].price)).div_ceil(day)
    }

    /// A new week in every brewery.
    pub(in super::super::super) fn weekly_beer(&mut self, world: &mut World) {
        for town in 0..self.town_count {
            self.spoil_beer(town);
            let brewery = self.working(town, WorkshopKind::Brewery);
            let Some(index) = brewery else {
                self.empty_vat(town);
                continue;
            };
            if self.grain_days(world, town) < rules().workshops.beer.stop_grain_days {
                let idle = self.goods.shops.beer[town].vat == 0;
                self.empty_vat(town);
                if !idle {
                    self.tell_no_beer(world, town);
                }
                continue;
            }
            let cellar = &mut self.goods.shops.beer[town];
            let ready = std::mem::take(&mut cellar.vat);
            cellar.vat_paid = 0;
            if ready > 0 {
                cellar.barrels.push((self.day, ready));
                self.goods.shops.beer_totals.brewed += u64::from(ready);
            }
            self.brew(town, index);
        }
    }

    fn spoil_beer(&mut self, town: usize) {
        let keep = rules().workshops.beer.keep_days;
        let (day, shops) = (self.day, &mut self.goods.shops);
        let mut gone = 0;
        shops.beer[town].barrels.retain(|&(made, weeks)| {
            let good = day - made < keep;
            gone += if good { 0 } else { weeks };
            good
        });
        shops.beer_totals.spoiled += u64::from(gone);
    }

    /// Buys the grain of the batch that will be ready next week: what was drunk and a little more,
    /// less what will be left over, as far as its hands and its till reach.
    fn brew(&mut self, town: usize, index: usize) {
        let rule = &rules().workshops.beer;
        let stock = self.beer(town);
        let shop = &self.goods.shops.open[town][index];
        let hands = shop.workers.len() as u32 * shop.days * rule.brewer_serves / DAYS_PER_WEEK;
        let average = self.goods.homes.day_wage[town];
        let wages: u64 = shop
            .workers
            .iter()
            .map(|&id| average * u64::from(self.wage_permille(id)) / 1_000)
            .sum::<u64>()
            * u64::from(shop.days);
        let till = shop.till;
        let percent = self.shop_asks_percent(shop);
        let cellar = &mut self.goods.shops.beer[town];
        let sold = std::mem::take(&mut cellar.sold);
        cellar.aim = (sold * rule.growth_percent)
            .div_ceil(100)
            .max(rule.first_weeks);
        let aim = cellar.aim.min(hands);
        let mut weeks = aim.saturating_sub(stock.saturating_sub(aim));
        while weeks > 0 && self.beer_grain_cost(town, weeks) > till {
            weeks -= 1;
        }
        let paid = self.beer_grain_cost(town, weeks);
        let each = self.beer_grain_cost(town, aim) + wages;
        let cellar = &mut self.goods.shops.beer[town];
        cellar.price = (each * percent)
            .div_ceil(u64::from(aim.max(1)) * 100)
            .max(1);
        cellar.vat = weeks;
        cellar.vat_paid = paid;
        let grain = weeks * rule.grain_week;
        let shops = &mut self.goods.shops;
        shops.beer_totals.grain += u64::from(grain);
        let shop = &mut shops.open[town][index];
        shop.till -= paid;
        shop.wages += paid;
        shop.price = shops.beer[town].price;
        self.markets[town].grain -= grain;
        self.markets[town].firm += paid;
    }

    /// Nobody may brew here: the vat back to the market and the brewers to the fields.
    pub(in super::super) fn rest_brewers(&mut self, town: usize) {
        self.empty_vat(town);
        let shops = &mut self.goods.shops;
        let breweries = shops.open[town].iter_mut();
        for shop in breweries.filter(|shop| shop.kind == WorkshopKind::Brewery) {
            for id in shop.workers.drain(..) {
                shops.staff.remove(&id);
            }
            shop.fresh = true;
        }
    }

    /// The grain in the vat goes back to the market, which returns what it was paid for it.
    pub(super) fn empty_vat(&mut self, town: usize) {
        let cellar = &mut self.goods.shops.beer[town];
        let grain = std::mem::take(&mut cellar.vat) * rules().workshops.beer.grain_week;
        let paid = std::mem::take(&mut cellar.vat_paid);
        if grain == 0 {
            return;
        }
        self.goods.shops.beer_totals.returned += u64::from(grain);
        let market = &mut self.markets[town];
        market.grain += grain;
        let back = paid.min(market.firm);
        let brewery = |shop: &&mut Workshop| shop.kind == WorkshopKind::Brewery;
        if let Some(shop) = self.goods.shops.open[town].iter_mut().find(brewery) {
            market.firm -= back;
            shop.till += back;
            shop.wages = shop.wages.saturating_sub(back);
        }
    }

    /// The brewery is gone: its grain back to the market, and nobody left to sell the rest.
    pub(super) fn empty_cellar(&mut self, town: usize) {
        self.empty_vat(town);
        let left = u64::from(self.beer(town));
        self.goods.shops.beer_totals.spoiled += left;
        let told_year = self.goods.shops.beer[town].told_year;
        self.goods.shops.beer[town] = Cellar {
            told_year,
            ..Cellar::default()
        };
    }

    /// A week of beer for somebody who meant to spend `cost`, if it leaves them half of it.
    /// Returns what they paid.
    pub(in super::super::super) fn buy_beer(
        &mut self,
        town: usize,
        home: usize,
        age: u32,
        cost: u64,
    ) -> u64 {
        let rule = &rules().workshops.beer;
        if !self.goods.on || age < rule.from_age {
            return 0;
        }
        self.goods.shops.beer_totals.treats += cost;
        let Some(index) = self.working(town, WorkshopKind::Brewery) else {
            if self.beer_guess(town) * 100 <= cost * rule.most_percent {
                self.goods.shops.beer[town].thirst += 1;
            }
            return 0;
        };
        let shops = &mut self.goods.shops;
        let cellar = &mut shops.beer[town];
        let price = cellar.price;
        if cellar.barrels.is_empty() || price * 100 > cost * rule.most_percent {
            return 0;
        }
        cellar.barrels[0].1 -= 1;
        if cellar.barrels[0].1 == 0 {
            cellar.barrels.remove(0);
        }
        cellar.sold += 1;
        shops.beer_totals.sold += 1;
        shops.beer_totals.coins += price;
        let shop = &mut shops.open[town][index];
        shop.till += price;
        shop.income += price;
        shop.served += 1;
        self.homes[home].coins -= price;
        price
    }

    /// What drinking in company adds to a treat.
    pub(in super::super::super) fn beer_company() -> u8 {
        rules().workshops.beer.social
    }

    fn tell_no_beer(&mut self, world: &mut World, town: usize) {
        let year = self.day / DAYS_PER_YEAR;
        if self.goods.shops.beer[town].told_year == Some(year) {
            return;
        }
        self.goods.shops.beer[town].told_year = Some(year);
        let since = self.day.saturating_sub(DAYS_PER_YEAR);
        let mut news = self.events.iter().enumerate().rev();
        let blight = news
            .by_ref()
            .take_while(|(_, event)| event.day >= since)
            .find(|(_, event)| event.kind == EventKind::Blight && event.town == Some(town))
            .map(|(id, _)| id);
        let cause = self.weather_causes[town].or(blight);
        let text = rules()
            .workshops
            .beer
            .stops
            .replace("{town}", TOWN_NAMES[town]);
        self.event_add(EventKind::Goods, Some(town), &[], cause, text.clone());
        world.log(text);
    }
}
