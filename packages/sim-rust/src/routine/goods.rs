//! Things that change hands today: who goes for what, and from whom they take it.
//!
//! Only things the game has a figure for that day, or serves from a place it names: the town's
//! alms, the bread grain homes eat, the bread of the town's oven and of a neighbour who bakes,
//! the catch. The view chooses which resident carries which part; the parts never add up to more
//! than the game's own figure.
use std::collections::BTreeMap;

use super::build::{Day, Wish};
use super::facts::{Stage, Who};
use super::plan::{Door, Plan};
use super::rules::rules;
use super::{Because, Doing, Good, Handover, Place, Shut};
use crate::campaign::{BreadWay, Order, StockState};

/// Something a home sends one of its own for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Errand {
    /// The town's alms: tenths of a ration for those of the home it reached.
    Alms(u32),
    /// The home's bread grain, from this stallholder when the town has stalls.
    Grain { stall: Option<usize>, tenths: u32 },
    /// The bread it orders at the town's oven.
    Bread,
    /// Bread from this neighbour, who bakes for the street.
    Loaf(usize),
    /// Its share of the catch, at the landing.
    Fish(u32),
    /// Fish the game says it bought today of this seller (`fish_trade`): a boat at the landing,
    /// or the keeper of this stall.
    BuyFish {
        seller: usize,
        stall: Option<usize>,
        tenths: u32,
        coins: u64,
    },
}

#[derive(Debug, Default)]
pub(super) struct Goods {
    /// By stallholder: the handover that stocked the stall, and the tenths sold from it.
    pub stock: BTreeMap<usize, usize>,
    pub sold: BTreeMap<usize, u32>,
    /// The flour the miller handed the baker.
    pub flour: Option<usize>,
    /// By fisher: the tenths of the catch they land.
    pub parts: BTreeMap<usize, u32>,
    /// The landings, to trace a share back to a boat.
    pub landed: Vec<usize>,
    /// The shares handed out at the landing: each is traced to a boat once all have landed.
    pub shares: Vec<usize>,
    /// Merchants whose cargo of today is already at the dock.
    pub loaded: Vec<usize>,
    /// The catch has owners today (`fish_trade`): `parts` are the landings the game names.
    pub owned: bool,
    /// By stallholder: each delivery a boat made to the stall, earliest first: its handover, the
    /// minute it is behind the stall, and the tenths of it not yet sold on. What the stallholder
    /// brought by road last night (`fish_road`) has no handover today.
    pub fish_stock: BTreeMap<usize, Vec<(Option<usize>, u16, u32)>>,
}

impl Plan<'_> {
    pub fn hand(
        &mut self,
        minute: u16,
        good: Good,
        (from, to): (usize, usize),
        place: Place,
        amount: Option<u32>,
        source: Option<usize>,
    ) -> usize {
        self.handovers.push(Handover {
            minute,
            good,
            from,
            to,
            place,
            amount,
            source,
        });
        self.handovers.len() - 1
    }

    /// Who of a home goes on its errands: a child old enough, a youth or someone with a week
    /// of their own before those the game pays for the week; never the ill or the bereaved.
    pub(super) fn fetcher(&self, home: usize) -> Option<&Who> {
        let age = rules().limits.fetch_age;
        self.town
            .members(home)
            .iter()
            .filter_map(|&id| self.town.get(id))
            .filter(|who| who.age >= age && who.able() && !self.today.pulls.contains_key(&who.id))
            .filter(|who| !self.keepers.keeps.contains_key(&who.id) && who.works_for.is_none())
            .min_by_key(|who| (who.paid, who.stage == Stage::Elder, who.id))
    }

    /// Shares out the day's errands among the homes, and the catch among the boats.
    pub fn share_errands(&mut self) {
        let town = self.town;
        let campaign = town.campaign;
        let report = campaign.food_report(town.town).unwrap_or_default();
        let homes: Vec<usize> = town.homes.keys().copied().collect();

        // Where the catch has owners the game says whose each landing is.
        let landings = campaign.fish_landings(town.town);
        self.goods.owned = campaign.fish_trade_enabled() && !landings.is_empty();
        if self.goods.owned {
            let here = landings
                .iter()
                .filter(|(boat, _)| town.get(*boat).is_some());
            self.goods.parts = here.copied().collect();
        }

        // The catch, by those the town sent to sea who are at it today.
        let mut crew: Vec<&Who> = town.who.iter().filter(|who| self.at_sea(who)).collect();
        crew.sort_by_key(|who| (std::cmp::Reverse(who.rank()), who.id));
        // Whoever heads the fishing sees to the landing, else the first of the boats.
        self.keepers.dock = town
            .who
            .iter()
            .find(|who| self.heads_landing(who))
            .or(crew.first().copied())
            .map(|who| who.id);
        let weight = |who: &Who| 2 + u32::from(who.rank());
        let whole: u32 = crew.iter().map(|who| weight(who)).sum();
        if !self.goods.owned && report.fish_caught > 0 && whole > 0 {
            let mut left = report.fish_caught;
            for who in &crew {
                let part = report.fish_caught * weight(who) / whole;
                self.goods.parts.insert(who.id, part);
                left -= part;
            }
            // What the division leaves goes to the first boat.
            *self.goods.parts.entry(crew[0].id).or_default() += left;
        }

        // The alms, home by home.
        let mut alms = 0;
        for &home in &homes {
            let reached = town
                .members(home)
                .iter()
                .filter(|&&id| town.get(id).is_some_and(|who| who.ration))
                .count() as u32;
            if reached == 0 {
                continue;
            }
            if let Some(who) = self.fetcher(home) {
                alms += 10 * reached;
                self.errands
                    .entry(who.id)
                    .or_default()
                    .push(Errand::Alms(10 * reached));
            }
        }

        // The bread of the town's oven and of the neighbours who bake.
        if campaign.goods_enabled() {
            let hands = campaign.good_hands(town.town);
            for &home in &homes {
                if campaign.order(home) != Order::Bread {
                    continue;
                }
                let errand = match campaign.bread_way(home) {
                    BreadWay::TownOven if self.kept(Place::Bakery) => Errand::Bread,
                    BreadWay::Neighbour if !hands.is_empty() => {
                        let hand = hands[home % hands.len()];
                        if town.get(hand).is_none_or(|hand| hand.home == home) {
                            continue;
                        }
                        Errand::Loaf(hand)
                    }
                    _ => continue,
                };
                if let Some(who) = self.fetcher(home) {
                    self.errands.entry(who.id).or_default().push(errand);
                }
            }
        }

        // The catch that was eaten, home by home in turn, as the game serves it; or, where it
        // has owners, what each home bought and of whom.
        // (Fish is sold on a day without boats too, when a stall has some from the road.)
        if self.goods.owned || !campaign.fish_deals(town.town).is_empty() {
            self.fish_errands();
        }
        for &(keeper, _, tenths) in campaign.fish_brought(town.town) {
            let stock = self.goods.fish_stock.entry(keeper).or_default();
            stock.push((None, 0, tenths));
        }
        let mut fish = if self.goods.owned {
            0
        } else if self.keepers.dock.is_some() {
            // (Where the catch can have owners, what was served also counts yesterday's fish
            // given away: only what was shared of today's is handed out here.)
            let eaten = if campaign.fish_trade_enabled() {
                campaign.fish_day(town.town).shared
            } else {
                report.fish_served
            };
            eaten.min(report.fish_caught)
        } else {
            0
        };
        let turn = town.day as usize % homes.len().max(1);
        for &home in homes.iter().cycle().skip(turn).take(homes.len()) {
            if fish == 0 {
                break;
            }
            let part = fish.min(10 * town.members(home).len() as u32);
            if let Some(who) = self.fetcher(home) {
                fish -= part;
                self.errands
                    .entry(who.id)
                    .or_default()
                    .push(Errand::Fish(part));
            }
        }

        // The bread grain the homes bought today: what they ate that was neither alms nor fish.
        // (`distributed` is what the town gave away; the rest of what was covered was bought.)
        let _ = alms;
        let mut grain = report
            .covered()
            .saturating_sub(report.distributed)
            .saturating_sub(report.fish_served);
        let stalls = self.keepers.stalls.clone();
        for &home in &homes {
            let eaters = town
                .members(home)
                .iter()
                .filter_map(|&id| town.get(id))
                .filter(|who| !who.ration)
                .count() as u32;
            let tenths = grain.min(10 * eaters);
            if tenths == 0 {
                continue;
            }
            if let Some(who) = self.fetcher(home) {
                grain -= tenths;
                let stall = (!stalls.is_empty()).then(|| stalls[home % stalls.len()]);
                self.errands
                    .entry(who.id)
                    .or_default()
                    .push(Errand::Grain { stall, tenths });
            }
        }
    }

    /// Whether the boats go out as usual: in a closed season they fish little and near.
    pub fn open_season(&self) -> bool {
        self.town.campaign.fish_state(self.town.town) != StockState::Spent
    }

    /// The errands of the morning that end with something carried: alms, the oven's bread, the
    /// catch, the grain. `by` is when they must be done, and `done` says the day's work is over: they go when what
    /// they were at ends, not as early as they can. Says whether they came back with a load.
    pub fn run_errands(&mut self, day: &mut Day, who: &Who, by: u16, done: bool) -> Option<Good> {
        let rule = rules().hours;
        let errands = self.errands.get(&who.id).cloned().unwrap_or_default();
        let mut carried = None;
        // Whoever is hungry and got no alms is at the granary door all the same.
        let begs = who.hunger >= 40 && !who.ration && !done && who.stage >= Stage::Youth;
        if begs
            && !errands
                .iter()
                .any(|errand| matches!(errand, Errand::Alms(_)))
        {
            let (from, until) = self.errand_hours(day, Place::Granary, by, done);
            let wish = Wish::new(Place::Granary, from, until, Doing::Queue, Because::Hunger);
            self.enter(day, wish.least(rule.call / 2));
        }
        let mut shut_oven = None;
        for errand in errands {
            match errand {
                Errand::Alms(tenths) => {
                    let (from, until) = self.errand_hours(day, Place::Granary, by, done);
                    let wish =
                        Wish::new(Place::Granary, from, until, Doing::Queue, Because::Ration)
                            .least(rule.call / 2);
                    if let Door::In { from, keeper, .. } = self.enter(day, wish) {
                        let ends = (keeper, who.id);
                        self.hand(
                            from + 1,
                            Good::Grain,
                            ends,
                            Place::Granary,
                            Some(tenths),
                            None,
                        );
                        carried = Some(Good::Grain);
                    }
                }
                Errand::Bread => {
                    let (from, until) = self.errand_hours(day, Place::Bakery, by, done);
                    let wish = Wish::new(Place::Bakery, from, until, Doing::Buy, Because::Meal)
                        .least(rule.call / 2);
                    match self.enter(day, wish) {
                        Door::In { from, keeper, .. } => {
                            let source = self.goods.flour;
                            let ends = (keeper, who.id);
                            self.hand(from + 1, Good::Bread, ends, Place::Bakery, None, source);
                            carried = Some(Good::Bread);
                        }
                        Door::Shut(closed) => shut_oven = Some(closed),
                        Door::Late => {}
                    }
                }
                Errand::Fish(tenths) => {
                    let Some(head) = self.keepers.dock else {
                        continue;
                    };
                    if head == who.id || self.goods.parts.contains_key(&who.id) {
                        // They are at the landing anyway and take their home's share with them.
                        continue;
                    }
                    // Once the boats are in.
                    let from = rule.landing + 25;
                    let until = (rule.landing + rule.landed).min(by);
                    let because = Because::Meal;
                    let wish = Wish::new(Place::Dock, from, until, Doing::Carry, because).least(3);
                    if let Some((from, _)) = day.then(self.ground, wish) {
                        let ends = (head, who.id);
                        let at =
                            self.hand(from + 1, Good::Fish, ends, Place::Dock, Some(tenths), None);
                        self.goods.shares.push(at);
                        carried = Some(Good::Fish);
                    }
                }
                Errand::BuyFish {
                    seller,
                    stall,
                    tenths,
                    coins,
                } => {
                    if self.buy_fish(day, who, (by, done), (seller, stall, tenths, coins)) {
                        carried = Some(Good::Fish);
                        // Bought: a later pass of the day's errands does not buy it again.
                        if let Some(list) = self.errands.get_mut(&who.id) {
                            list.retain(|other| *other != errand);
                        }
                    }
                }
                Errand::Grain { stall, tenths } => {
                    // A shut stall sends its customers to the next one that is open.
                    let wanted = stall.map(Place::Stall);
                    let shut = wanted.and_then(|place| self.keepers.shut(place).copied());
                    let place = wanted
                        .filter(|&place| !self.hours(place).is_empty())
                        .or_else(|| {
                            let open = self.keepers.stalls.iter().map(|&k| Place::Stall(k));
                            open.clone().find(|&place| !self.hours(place).is_empty())
                        })
                        .unwrap_or(Place::Granary);
                    let because = match (shut, shut_oven) {
                        (Some(closed), _) | (None, Some(closed)) => Because::ShutDoor {
                            place: closed.place,
                            keeper: closed.keeper,
                            why: closed.why,
                        },
                        _ => Because::Meal,
                    };
                    let (from, until) = self.errand_hours(day, place, by, done);
                    let wish =
                        Wish::new(place, from, until, Doing::Buy, because).least(rule.call / 2);
                    if let Door::In { from, keeper, .. } = self.enter(day, wish) {
                        let source = self.goods.stock.get(&keeper).copied();
                        self.hand(
                            from + 1,
                            Good::Grain,
                            (keeper, who.id),
                            place,
                            Some(tenths),
                            source,
                        );
                        *self.goods.sold.entry(keeper).or_default() += tenths;
                        carried = Some(Good::Grain);
                    }
                }
                Errand::Loaf(_) => {}
            }
        }
        carried
    }

    /// From when until when a short call at a kept place is made: first thing, or once the
    /// day's work is over.
    pub(super) fn errand_hours(&self, day: &Day, place: Place, by: u16, done: bool) -> (u16, u16) {
        let from = if done {
            day.after(self.ground, place)
        } else {
            day.reach(self.ground, place)
        };
        let from = from.max(self.first_open(place).min(by));
        (from, by.min(from + rules().hours.call))
    }

    /// When a kept place first opens today (the end of the day if it never does).
    pub fn first_open(&self, place: Place) -> u16 {
        self.hours(place)
            .first()
            .map_or(super::DAY_MINUTES, |open| open.from)
    }

    /// What a stall sold is what its keeper took from the granary that morning.
    pub fn count_stock(&mut self) {
        // A share of the catch comes from a boat that landed before it was handed out.
        for (turn, &share) in self.goods.shares.iter().enumerate() {
            let minute = self.handovers[share].minute;
            let boats: Vec<usize> = self
                .goods
                .landed
                .iter()
                .copied()
                .filter(|&boat| self.handovers[boat].minute <= minute)
                .collect();
            if !boats.is_empty() {
                self.handovers[share].source = Some(boats[turn % boats.len()]);
            }
        }
        for (keeper, &at) in &self.goods.stock {
            let sold = self.goods.sold.get(keeper).copied().unwrap_or(0);
            self.handovers[at].amount = (sold > 0).then_some(sold);
        }
    }

    /// Why a door they counted on is shut, as the reason for doing something else.
    pub fn shut_because(&self, place: Place) -> Because {
        let closed = self.keepers.shut(place);
        Because::ShutDoor {
            place,
            keeper: closed.and_then(|closed| closed.keeper),
            why: closed.map_or(Shut::Nobody, |closed| closed.why),
        }
    }
}
