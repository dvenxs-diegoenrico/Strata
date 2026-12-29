//! Merchants at sea (DESIGN §7.2). A trade-track merchant of enough rank buys grain in their
//! own town, ships it to another island and sells it there when the price gap pays for the
//! voyage. Prices move while the ship sails, so a voyage can lose money.
//!
//! Every coin moves through household and town accounts, so `total_coins` never changes: the
//! merchant pays the origin firm for the grain, pays the freight to the town's junior trade
//! hands, and is paid by the destination firm on arrival. There is no random stream: a
//! voyage is a pure function of the state, so a replay regenerates it.
//!
//! Switched on per game (`Campaign::trade_enabled`) and recorded in the save header, so
//! games created before it replay exactly as they did.
use super::{careers::track_by_id, intervention::GRAIN_PER_DAY, shipping::MerchantTrip, *};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    track: String,
    min_rank: u8,
    min_margin_permille: u64,
    max_markup_permille: u64,
    freight_permille: u64,
    min_cargo: u32,
    max_cargo: u32,
    reserve_days: u32,
    keep_coins: u64,
    /// Cash per resident the destination firm keeps for wages; merchants are paid only above it.
    wage_reserve_per_person: u64,
    /// A cargo may take at most `1 / spend_divisor` of the cash above the cushion.
    spend_divisor: u64,
    units_per_price: u64,
    crew_max: usize,
    crew_max_rank: u8,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/trade.json"))
            .expect("Strata trade data");
        assert!(track_by_id(&rules.track).is_some(), "a known trade track");
        assert!(rules.units_per_price > 0 && rules.crew_max > 0);
        assert!(rules.min_cargo <= rules.max_cargo);
        rules
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MerchantRecord {
    pub voyages: u32,
    /// Coins gained (or lost) over every voyage that has arrived.
    pub profit: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TradeTotals {
    pub sailings: u32,
    pub grain: u64,
    pub gains: u64,
    pub losses: u64,
}

/// A town's balance of trade in coin, over the game: what its firm paid merchants from other
/// towns for grain, and what its own merchants were paid elsewhere and brought home. A town that
/// pays out more than it brings in is losing its coin to the others. Read-only: no rule uses it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TradeFlow {
    pub paid_out: u64,
    pub brought_in: u64,
}

struct Plan {
    to: usize,
    days: u32,
    grain: u32,
    cost: u64,
    freight: u64,
    ceiling: u32,
    crew: Vec<usize>,
}

impl Campaign {
    pub fn trade_enabled(&self) -> bool {
        self.trade
    }

    /// The town's balance of trade in coin (see `TradeFlow`).
    pub fn trade_flow(&self, town: usize) -> TradeFlow {
        self.trade_flow[town]
    }

    pub fn trade_totals(&self) -> TradeTotals {
        self.trade_totals
    }

    pub fn merchant_record(&self, person: usize) -> Option<MerchantRecord> {
        self.trade_book.get(&person).copied()
    }

    /// Cash a town's firm can hand to merchants: what it holds above the wage cushion.
    /// The firm is also the town's employer, so draining it starves the wage pool.
    fn spendable(&self, world: &World, town: usize) -> u64 {
        let cushion = u64::from(world.towns[town].population) * rules().wage_reserve_per_person;
        self.markets[town].firm.saturating_sub(cushion)
    }

    /// Households of the town's junior trade hands who crew the next ship, in turns.
    fn crew_homes(&self, world: &World, town: usize) -> Vec<usize> {
        let (rules, track) = (rules(), track_by_id(&rules().track).unwrap() as u8);
        let hands: Vec<usize> = self
            .jobs
            .iter()
            .filter(|(&id, job)| {
                job.track == track
                    && job.rank <= rules.crew_max_rank
                    && world.people[id].town == town
            })
            .map(|(&id, _)| self.lives[id].household)
            .collect();
        let start = self.day as usize % hands.len().max(1);
        (0..hands.len().min(rules.crew_max))
            .map(|k| hands[(start + k) % hands.len()])
            .collect()
    }

    /// The most profitable route that clears the margin, if any.
    fn plan_voyage(&self, world: &World, from: usize, home: usize, crew: &[usize]) -> Option<Plan> {
        let rules = rules();
        if crew.is_empty() {
            return None;
        }
        let units = rules.units_per_price;
        let price_from = u64::from(self.markets[from].price);
        // A merchant does not gouge: the sale price is capped at a multiple of the purchase.
        let ceiling = price_from * rules.max_markup_permille / 1_000;
        let own = self.homes[home].coins.saturating_sub(rules.keep_coins);
        // Where cargoes are bought on credit the merchant counts what lenders would add.
        let budget = own + self.cargo_credit(home, own);
        let by_money = budget * units * 1_000 / (price_from * (1_000 + rules.freight_permille));
        let reserve = world.towns[from].population * GRAIN_PER_DAY * rules.reserve_days;
        let spare = self.markets[from].grain.saturating_sub(reserve);
        let reserved = self.grain_in_transit();
        let mut best: Option<(u64, Plan)> = None;
        for to in 0..self.town_count {
            let Some(days) = self.sea_days(from, to) else {
                continue;
            };
            if self.at_war(from, to) {
                continue; // a blockade: no merchant sails to an enemy port
            }
            // News travels with the traders: the merchant knows the price the port opened
            // the month with, not today's. The sale is made at the real price on arrival.
            let price_to = u64::from(self.markets[to].month.price).min(ceiling);
            if self.day + days > self.end_day || price_to <= price_from {
                continue;
            }
            let target = &world.towns[to];
            let room = self
                .granary_cap(target)
                .saturating_sub(self.markets[to].grain + reserved[to]);
            // What already sails there counts against the town's four days of demand and
            // against the cash its firm will spend, so merchants do not flood one port.
            let demand = (target.population * GRAIN_PER_DAY * 4).saturating_sub(reserved[to]);
            let cash = (self.spendable(world, to) / rules.spend_divisor * units
                / u64::from(self.markets[to].price).min(ceiling))
            .saturating_sub(u64::from(reserved[to]))
            .min(u64::from(u32::MAX)) as u32;
            let grain = spare
                .min(demand)
                .min(cash)
                .min(room)
                .min(rules.max_cargo)
                .min(by_money.min(u64::from(u32::MAX)) as u32);
            if grain < rules.min_cargo {
                continue;
            }
            let cost = u64::from(grain) * price_from / units;
            let freight = cost * rules.freight_permille / 1_000;
            let revenue = u64::from(grain) * price_to / units;
            // With the politics of the statutes the merchant counts the port's tariff too.
            let tariff = self.expected_tariff(from, to, revenue);
            // The destination firm pays at most a quarter of its cash for one cargo.
            if revenue > self.spendable(world, to) / rules.spend_divisor
                || revenue <= cost + freight + tariff
            {
                continue;
            }
            let profit = revenue - cost - freight - tariff;
            if profit * 1_000 < cost * rules.min_margin_permille
                || best.as_ref().is_some_and(|(top, _)| *top >= profit)
            {
                continue;
            }
            let plan = Plan {
                to,
                days,
                grain,
                cost,
                freight,
                ceiling: ceiling as u32,
                crew: crew.to_vec(),
            };
            best = Some((profit, plan));
        }
        best.map(|(_, plan)| plan)
    }

    /// Every merchant looks at the sea once a week, on their own day.
    pub(super) fn merchant_voyages(&mut self, world: &mut World) {
        if !self.trade {
            return;
        }
        let (rules, track) = (rules(), track_by_id(&rules().track).unwrap() as u8);
        let merchants: Vec<usize> = self
            .jobs
            .iter()
            .filter(|(&id, job)| {
                job.track == track
                    && job.rank >= rules.min_rank
                    && self.lives[id].offset == self.day % DAYS_PER_WEEK
                    && world.people[id].died.is_none()
            })
            .map(|(&id, _)| id)
            .collect();
        // A sailing moves grain and coins, never jobs, towns or households: one count of each
        // town's hands serves the whole day.
        let mut crews: [Option<Vec<usize>>; MAX_TOWNS] = Default::default();
        for person in merchants {
            let at_sea = self
                .sea_cargo
                .iter()
                .any(|cargo| cargo.merchant.is_some_and(|trip| trip.person == person));
            let (from, home) = (world.people[person].town, self.lives[person].household);
            if at_sea || self.homes[home].coins <= rules.keep_coins {
                continue;
            }
            if self.credit_enabled() {
                self.rank_lenders();
            }
            let crew = crews[from].get_or_insert_with(|| self.crew_homes(world, from));
            if let Some(plan) = self.plan_voyage(world, from, home, crew) {
                self.sail(world, person, from, home, plan);
            }
        }
    }

    fn sail(&mut self, world: &World, person: usize, from: usize, home: usize, plan: Plan) {
        let Plan {
            to,
            days,
            grain,
            cost,
            freight,
            ceiling,
            crew,
        } = plan;
        // What the merchant's own coin does not cover was planned on credit.
        let own = self.homes[home].coins.saturating_sub(rules().keep_coins);
        if cost + freight > own && !self.borrow_for_cargo(home, cost + freight - own) {
            return;
        }
        self.note_sailing(from, to);
        self.homes[home].coins -= cost;
        self.markets[from].firm += cost;
        let (share, extra) = (freight / crew.len() as u64, freight % crew.len() as u64);
        for (index, &hand) in crew.iter().enumerate() {
            transfer(
                &mut self.homes,
                home,
                hand,
                share + u64::from(index == 0) * extra,
            );
        }
        self.markets[from].grain -= grain;
        self.markets[from].month.sent += grain;
        let text = format!(
            "{} zarpó de {} a {} con {grain} de grano (grano {cost} monedas, flete {freight}). Llega en {days} días.",
            world.people[person].name(person),
            TOWN_NAMES[from],
            TOWN_NAMES[to],
        );
        let cause = self.event_add(EventKind::SeaDeparture, Some(from), &[person], None, text);
        self.sea_cargo.push(SeaCargo {
            from,
            to,
            grain,
            departure: self.day,
            arrival: self.day + days,
            cause,
            merchant: Some(MerchantTrip {
                person,
                home,
                cost,
                freight,
                ceiling,
            }),
            for_poor: 0,
        });
        self.trade_book.entry(person).or_default().voyages += 1;
        self.trade_totals.sailings += 1;
        self.trade_totals.grain += u64::from(grain);
    }

    /// The destination firm buys the cargo at that day's price; the text says how it went.
    pub(super) fn settle_merchant(
        &mut self,
        world: &World,
        cargo: &SeaCargo,
        trip: MerchantTrip,
    ) -> String {
        let spendable = self.spendable(world, cargo.to);
        let market = &mut self.markets[cargo.to];
        let owed = u64::from(cargo.grain) * u64::from(market.price.min(trip.ceiling))
            / rules().units_per_price;
        let household_lives = !self.homes[trip.home].members.is_empty();
        let paid = if household_lives {
            owed.min(spendable / rules().spend_divisor)
        } else {
            0
        };
        market.firm -= paid;
        let tariff = self.route_tariff(cargo.from, cargo.to, paid);
        let paid = paid - tariff;
        self.homes[trip.home].coins += paid;
        self.repay_cargo(trip.home, paid);
        self.trade_flow[cargo.to].paid_out += paid + tariff;
        self.trade_flow[self.homes[trip.home].town].brought_in += paid;
        let profit = paid as i64 - (trip.cost + trip.freight) as i64;
        self.trade_book.entry(trip.person).or_default().profit += profit;
        if profit >= 0 {
            self.trade_totals.gains += profit as u64;
        } else {
            self.trade_totals.losses += profit.unsigned_abs();
        }
        let result = match profit {
            0.. => format!("ganó {profit} monedas"),
            _ => format!("perdió {} monedas", profit.unsigned_abs()),
        };
        format!(
            "{} vendió en {} {} de grano de {} y {result}.",
            world.people[trip.person].name(trip.person),
            TOWN_NAMES[cargo.to],
            cargo.grain,
            TOWN_NAMES[cargo.from],
        )
    }
}

impl World {
    pub fn new_campaign_with_trade(seed: u32, founders: u32, difficulty: Difficulty) -> Self {
        let mut world = Self::new_campaign_with_careers(seed, founders, difficulty);
        if let Some(campaign) = world.campaign.as_mut() {
            campaign.trade = true;
        }
        world
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Three years in, the merchants have their seats and the markets have their gaps.
    fn settled() -> World {
        let mut world = World::new_campaign_with_trade(42, 1_100, Difficulty::Gentle);
        for _ in 0..DAYS_PER_YEAR * 3 {
            world.advance_day();
        }
        world
    }

    fn grain(campaign: &Campaign) -> u64 {
        let ashore: u64 = campaign.markets.iter().map(|m| u64::from(m.grain)).sum();
        ashore
            + campaign
                .sea_cargo
                .iter()
                .map(|c| u64::from(c.grain))
                .sum::<u64>()
    }

    /// Island 0 sells cheap and well stocked, the other islands pay dearly.
    fn open_gap(campaign: &mut Campaign, world: &World) {
        for (town, market) in campaign.markets.iter_mut().enumerate().take(TOWN_COUNT) {
            let cheap = shipping::island_of(town) == 0;
            let price = if cheap { 20 } else { 60 };
            market.price = price;
            market.month.price = price;
            if cheap {
                market.grain = world.towns[town].population * GRAIN_PER_DAY * 60;
            } else {
                // A healthy firm: well above the wage cushion merchants must leave.
                market.firm = u64::from(world.towns[town].population) * 600;
            }
        }
    }

    /// Runs a week of merchant decisions without the rest of the day, so grain and coins can
    /// only move through the voyages themselves.
    fn week_of_voyages(campaign: &mut Campaign, world: &mut World) {
        for _ in 0..DAYS_PER_WEEK {
            campaign.merchant_voyages(world);
            campaign.day += 1;
        }
    }

    #[test]
    fn sailings_move_grain_and_coins_without_losing_any() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        open_gap(&mut campaign, &world);
        let (stock, coins, ships) = (
            grain(&campaign),
            campaign.total_coins(),
            campaign.sea_cargo.len(),
        );
        week_of_voyages(&mut campaign, &mut world);
        assert!(campaign.sea_cargo.len() > ships, "no merchant sailed");
        assert_eq!(grain(&campaign), stock);
        assert_eq!(campaign.total_coins(), coins);
        let paid: u64 = campaign.trade_totals.grain;
        assert!(paid > 0);
    }

    #[test]
    fn a_sailing_leaves_every_towns_crew_as_it_was() {
        // `merchant_voyages` counts each town's hands once a day, so no sailing may change them.
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        open_gap(&mut campaign, &world);
        for _ in 0..DAYS_PER_WEEK {
            let crews = |campaign: &Campaign, world: &World| -> Vec<Vec<usize>> {
                (0..campaign.town_count)
                    .map(|town| campaign.crew_homes(world, town))
                    .collect()
            };
            let before = crews(&campaign, &world);
            campaign.merchant_voyages(&mut world);
            assert_eq!(crews(&campaign, &world), before);
            campaign.day += 1;
        }
        assert!(campaign.trade_totals.sailings > 0, "no merchant sailed");
    }

    #[test]
    fn no_price_gap_no_ship() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        for market in &mut campaign.markets {
            market.price = 30;
            market.month.price = 30;
        }
        let ships = campaign.sea_cargo.len();
        week_of_voyages(&mut campaign, &mut world);
        assert_eq!(campaign.sea_cargo.len(), ships);
    }

    #[test]
    fn a_price_that_falls_at_sea_costs_the_merchant() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        open_gap(&mut campaign, &world);
        let ships = campaign.sea_cargo.len();
        week_of_voyages(&mut campaign, &mut world);
        let cargo = *campaign.sea_cargo.get(ships).expect("a merchant sailed");
        let trip = cargo.merchant.expect("a merchant's cargo");
        let coins = campaign.total_coins();
        let home = campaign.homes[trip.home].coins;
        let profit = |campaign: &Campaign| campaign.merchant_record(trip.person).unwrap().profit;
        let before = profit(&campaign);
        // The destination's price collapses before the ship docks.
        campaign.markets[cargo.to].price = 20;
        campaign.day = cargo.arrival;
        campaign.unload_ships(&mut world);
        assert_eq!(profit(&campaign) - before, -((trip.freight) as i64));
        assert!(campaign.trade_totals.losses > 0);
        assert!(campaign.homes[trip.home].coins < home + trip.cost + trip.freight);
        assert_eq!(campaign.total_coins(), coins);
    }

    #[test]
    fn merchants_never_drain_a_firm_below_its_wage_cushion() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        open_gap(&mut campaign, &world);
        // The dear towns are broke: their firms hold less than the cushion.
        for (town, market) in campaign.markets.iter_mut().enumerate().take(TOWN_COUNT) {
            if shipping::island_of(town) != 0 {
                market.firm = 1_000;
            }
        }
        let ships = campaign.sea_cargo.len();
        week_of_voyages(&mut campaign, &mut world);
        assert_eq!(
            campaign.sea_cargo.len(),
            ships,
            "nobody sells into a broke port"
        );
    }

    #[test]
    fn a_sale_leaves_the_firm_its_cushion() {
        let mut world = settled();
        let mut campaign = world.campaign.take().unwrap();
        open_gap(&mut campaign, &world);
        let ships = campaign.sea_cargo.len();
        week_of_voyages(&mut campaign, &mut world);
        let cargo = *campaign.sea_cargo.get(ships).expect("a merchant sailed");
        let cushion = u64::from(world.towns[cargo.to].population) * rules().wage_reserve_per_person;
        // Cash falls to just above the cushion before the ship docks.
        campaign.markets[cargo.to].firm = cushion + 500;
        campaign.day = cargo.arrival;
        campaign.unload_ships(&mut world);
        assert!(campaign.markets[cargo.to].firm >= cushion);
    }
}
