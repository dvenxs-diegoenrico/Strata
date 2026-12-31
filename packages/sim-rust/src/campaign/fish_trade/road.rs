//! The road (`data/world/fish_road.json`): the third step of fish with an owner. A town that sells
//! its fish at stalls and keeps accounts sends a stallholder each day to the town of its island
//! where fish is cheapest, when it is dear enough at home. They buy at that landing, at that
//! town's price and before its stalls, come back by night and sell it at their own stall the next
//! day; what is left that evening is lost, having had its night.
//!
//! Whoever travels keeps no stall that day, and whoever sells what they brought does not travel.
//! No dice and no coin made. Switched on per game (`CampaignOptions::fish_road`, bit 27 of the
//! save's second flag word); it needs `fish_trade`.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RoadRules {
    #[serde(default)]
    note: String,
    techniques: Vec<String>,
    /// Percent of the other town's price that fish must fetch at home for the trip.
    dearer_percent: u64,
    /// Lots one stallholder brings back, and the fewest worth the walk.
    load: u32,
    least: u32,
    /// Percent of what the boats of a town offer that visitors may take, all together.
    take_percent: u32,
    opens: String,
    closes: String,
}

fn road_rules() -> &'static RoadRules {
    static RULES: OnceLock<RoadRules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: RoadRules =
            serde_json::from_str(include_str!("../../../../../data/world/fish_road.json"))
                .expect("Strata fish road data");
        let known = discoveries::technique_ids();
        assert!(
            rules
                .techniques
                .iter()
                .all(|id| known.contains(&id.as_str())),
            "fish road techniques"
        );
        assert!(
            rules.dearer_percent > 100
                && rules.least > 0
                && rules.load >= rules.least
                && (1..=100).contains(&rules.take_percent)
                && rules.opens.contains("{town}")
                && rules.opens.contains("{from}")
                && rules.closes.contains("{town}"),
            "fish road data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// The techniques the road needs, for the tests that hand them to a town.
#[cfg(test)]
pub(super) fn techniques() -> &'static [String] {
    &road_rules().techniques
}

/// A stallholder's day on the road for fish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FishTrip {
    pub carrier: usize,
    /// The home that paid, as it stood that morning.
    pub home: usize,
    /// The town they live in and sell in tomorrow, and the town whose landing they went to.
    pub town: usize,
    pub to: usize,
    /// What they bought there, in tenths of a ration: nothing when the boats had none left.
    pub tenths: u32,
    pub coins: u64,
}

/// The island's fish by road since the game began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FishRoadTotals {
    /// Days on the road, and those that came back with nothing.
    pub trips: u32,
    pub empty: u32,
    /// Tenths of a ration carried from one town to another; those nobody bought the next day;
    /// and those given away at the landing because whoever brought them kept no stall that day.
    pub carried: u64,
    pub spoiled: u64,
    pub given: u64,
    /// Coins paid to the homes of the boats of the other town.
    pub coins: u64,
    /// Times a town took up the road, and times one left it.
    pub opened: u32,
    pub closed: u32,
}

/// What a stallholder brought home last night: sold today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Load {
    pub(super) tenths: u32,
    /// The town it is in, and the one it came from.
    pub(super) town: usize,
    pub(super) from: usize,
}

#[derive(Debug, Clone, Default)]
pub(in super::super) struct Road {
    pub(in super::super) on: bool,
    /// The news by which each town held the road techniques, the last morning it held them all.
    grounds: [Vec<usize>; MAX_TOWNS],
    /// By stallholder, what they came back with tonight: sold tomorrow.
    loads: BTreeMap<usize, Load>,
    /// By stallholder, what they sell today of last night's, and in which town. Only for the day.
    pub(super) selling: BTreeMap<usize, (u32, usize)>,
    totals: FishRoadTotals,
    /// For the onlooker, never read by a rule: today's trips of each town's stallholders, and
    /// what each sells today that came by road: (stallholder, town it came from, tenths).
    trips: [Vec<FishTrip>; MAX_TOWNS],
    brought: [Vec<(usize, usize, u32)>; MAX_TOWNS],
}

impl Road {
    pub(super) fn spoil(&mut self, tenths: u32) {
        self.totals.spoiled += u64::from(tenths);
    }
}

impl Campaign {
    pub fn fish_road_enabled(&self) -> bool {
        self.fish.road.on
    }

    pub fn fish_road_totals(&self) -> FishRoadTotals {
        self.fish.road.totals
    }

    /// Today's trips for fish of the stallholders of `town`. No rule reads them.
    pub fn fish_trips(&self, town: usize) -> &[FishTrip] {
        self.fish.road.trips.get(town).map_or(&[], Vec::as_slice)
    }

    /// What is sold in `town` today that came by road last night: (stallholder, the town it came
    /// from, tenths of a ration). No rule reads them.
    pub fn fish_brought(&self, town: usize) -> &[(usize, usize, u32)] {
        self.fish.road.brought.get(town).map_or(&[], Vec::as_slice)
    }

    /// What the road holds from one day to the next, for the digest of a save.
    pub(super) fn road_told(&self, out: &mut Vec<u32>) {
        let road = &self.fish.road;
        if !road.on {
            return;
        }
        for (&keeper, load) in &road.loads {
            out.extend([
                keeper as u32,
                load.tenths,
                load.town as u32,
                load.from as u32,
            ]);
        }
        let FishRoadTotals {
            trips,
            empty,
            carried,
            spoiled,
            given,
            coins,
            opened,
            closed,
        } = road.totals;
        out.extend([trips, empty, opened, closed]);
        for total in [carried, spoiled, given, coins] {
            out.extend([total as u32, (total >> 32) as u32]);
        }
    }

    /// The morning of the road, after every town landed its catch and before any stall buys.
    /// Last night's loads go to their stalls (`selling`, read by `stock_stalls`), or to the
    /// town's giving when whoever brought them keeps no stall today. Then each town that may
    /// sends one of today's stallholders (taken out of `keepers`) to buy at another landing.
    pub(super) fn road_morning(
        &mut self,
        world: &mut World,
        keepers: &mut [Vec<(u8, u16, usize)>; MAX_TOWNS],
    ) {
        if !self.fish.road.on {
            return;
        }
        let rule = road_rules();
        let lot = rules().lot;
        for town in 0..self.town_count {
            self.fish.road.trips[town].clear();
            self.fish.road.brought[town].clear();
        }
        // Last night's fish.
        self.fish.road.selling.clear();
        for (keeper, load) in std::mem::take(&mut self.fish.road.loads) {
            let town = load.town;
            self.fish.book[town].arrived += load.tenths;
            let keeps = self.fish.step[town] >= FishStep::Stalls
                && keepers[town].iter().any(|&(_, _, id)| id == keeper);
            if keeps {
                self.fish.road.selling.insert(keeper, (load.tenths, town));
                self.fish.road.brought[town].push((keeper, load.from, load.tenths));
            } else {
                // Ill, resting, gone: it is given away at the landing with yesterday's.
                self.fish.free[town] += load.tenths;
                self.fish.road.totals.given += u64::from(load.tenths);
            }
        }
        // The lots each landing has for visitors today: a part of the whole lots its boats
        // offer, so that each of them is on some boat's table.
        let mut room = [0_u32; MAX_TOWNS];
        for (town, room) in room.iter_mut().enumerate().take(self.town_count) {
            let tables = self.fish.tables[town].iter();
            let whole: u32 = tables.map(|table| table.offer / lot).sum();
            *room = (u64::from(whole) * u64::from(rule.take_percent) / 100) as u32;
        }
        // Who goes where: nobody for less than is worth the walk.
        let mut left = room;
        let mut going: Vec<(usize, usize, usize)> = Vec::new();
        for town in 0..self.town_count {
            let since: Vec<usize> = rule
                .techniques
                .iter()
                .filter_map(|id| self.held_since(town, id))
                .collect();
            let held = since.len() == rule.techniques.len();
            if held {
                self.fish.road.grounds[town] = since;
            }
            let step = self.fish.step[town];
            if step == FishStep::Road && !held {
                self.road_step(world, town, None, held);
            }
            if step < FishStep::Stalls || !held {
                continue;
            }
            let Some(to) = self.road_market(town, &left) else {
                continue;
            };
            // The least of those who could keep a stall today and have nothing to sell from
            // yesterday; never the only one.
            let list = &mut keepers[town];
            list.sort_unstable_by(|a, b| (b.0, b.1, a.2).cmp(&(a.0, a.1, b.2)));
            let free = |&(_, _, id): &(u8, u16, usize)| !self.fish.road.selling.contains_key(&id);
            let Some(at) = list.iter().rposition(free).filter(|_| list.len() >= 2) else {
                continue;
            };
            let carrier = list[at].2;
            let home = self.lives[carrier].household;
            // Not without the coin for that much over the day's bread of their home.
            let least = self.fish.price[to] * u64::from(rule.least);
            if self.homes[home].coins < least + self.bread_cost(home) {
                continue;
            }
            list.remove(at);
            left[to] -= left[to].min(rule.load);
            going.push((to, town, carrier));
            if step == FishStep::Stalls {
                self.road_step(world, town, Some(to), held);
            }
        }
        // They buy, by town they went to and then by the town they came from.
        going.sort_unstable();
        let mut at = 0;
        while at < going.len() {
            let to = going[at].0;
            let mut turn = 0;
            while at < going.len() && going[at].0 == to {
                let (_, town, carrier) = going[at];
                at += 1;
                let (tenths, coins) = self.road_buy(to, carrier, &mut room[to], &mut turn);
                let home = self.lives[carrier].household;
                let road = &mut self.fish.road;
                road.totals.trips += 1;
                road.totals.empty += u32::from(tenths == 0);
                road.totals.carried += u64::from(tenths);
                road.totals.coins += coins;
                road.trips[town].push(FishTrip {
                    carrier,
                    home,
                    town,
                    to,
                    tenths,
                    coins,
                });
                if tenths > 0 {
                    let load = Load {
                        tenths,
                        town,
                        from: to,
                    };
                    road.loads.insert(carrier, load);
                }
            }
        }
    }

    /// Where the stallholders of `town` would go for fish today: the town of their island, not at
    /// war with theirs, whose landing has enough left for a visitor (`left`, in lots) and where
    /// it is cheapest, if it is cheap enough.
    fn road_market(&self, town: usize, left: &[u32; MAX_TOWNS]) -> Option<usize> {
        let rule = road_rules();
        let fish = &self.fish;
        let near = |&to: &usize| {
            to != town
                && self.town_island[to] == self.town_island[town]
                && !self.at_war(town, to)
                && left[to] >= rule.least
                && fish.price[town] * 100 >= fish.price[to] * rule.dearer_percent
        };
        (0..self.town_count)
            .filter(near)
            .min_by_key(|&to| (fish.price[to], to))
    }

    /// `carrier` buys at the landing of `to`, a lot at a time and of each boat in turn, at that
    /// town's price: up to a load, while `room` is left for visitors and their home keeps the
    /// day's bread. Returns the tenths and what they cost.
    fn road_buy(
        &mut self,
        to: usize,
        carrier: usize,
        room: &mut u32,
        turn: &mut usize,
    ) -> (u32, u64) {
        let (rule, lot) = (road_rules(), rules().lot);
        let home = self.lives[carrier].household;
        let keep = self.bread_cost(home);
        let price = self.fish.price[to];
        let count = self.fish.tables[to].len();
        let mut lots = vec![0_u32; count];
        let mut bought = 0;
        while bought < rule.load && *room > 0 && self.homes[home].coins >= price + keep {
            let fish = &self.fish;
            let sells =
                |&at: &usize| fish.tables[to][at].offer >= lot && fish.tables[to][at].home != home;
            let Some(at) = (0..count).map(|k| (*turn + k) % count).find(sells) else {
                break;
            };
            let table = &mut self.fish.tables[to][at];
            table.offer -= lot;
            transfer(&mut self.homes, home, table.home, price);
            lots[at] += 1;
            bought += 1;
            *room -= 1;
            *turn = at + 1;
        }
        let fish = &mut self.fish;
        for (table, &lots) in fish.tables[to].iter().zip(&lots) {
            if lots == 0 {
                continue;
            }
            let coins = u64::from(lots) * price;
            fish.book[to].coins += coins;
            fish.totals.to_boats += coins;
            fish.deals[to].push(FishDeal {
                seller: table.seller,
                seller_home: table.home,
                buyer: Buyer::Visitor(carrier),
                tenths: lots * lot,
                coins,
                place: FishPlace::Landing,
            });
        }
        fish.book[to].sent += bought * lot;
        (bought * lot, u64::from(bought) * price)
    }

    /// A town that fetched fish by road is back at the shore: with its stalls it leaves the road
    /// too, and says so; `cause` is the news of the stalls closing.
    pub(super) fn road_lost(&mut self, world: &mut World, town: usize, cause: usize) {
        self.fish.road.totals.closed += 1;
        let text = road_rules().closes.replace("{town}", TOWN_NAMES[town]);
        self.event_add(EventKind::Fish, Some(town), &[], Some(cause), text.clone());
        world.log(text);
    }

    /// A town takes up the road (`to` is where its first trip goes) or leaves it.
    fn road_step(&mut self, world: &mut World, town: usize, to: Option<usize>, held: bool) {
        let rule = road_rules();
        let grounds = &self.fish.road.grounds[town];
        let (step, text, cause) = match to {
            Some(to) => {
                let text = rule.opens.replace("{from}", TOWN_NAMES[to]);
                (FishStep::Road, text, grounds.iter().copied().max())
            }
            None => {
                let undone = |e: &&Event| {
                    e.kind == EventKind::Discovery
                        && e.town == Some(town)
                        && e.cause.is_some_and(|cause| grounds.contains(&cause))
                };
                let cause = match held {
                    true => None,
                    false => self.events.iter().rev().find(undone).map(|e| e.id),
                };
                (FishStep::Stalls, rule.closes.clone(), cause)
            }
        };
        self.fish.step[town] = step;
        let totals = &mut self.fish.road.totals;
        match step {
            FishStep::Road => totals.opened += 1,
            _ => totals.closed += 1,
        }
        let text = text.replace("{town}", TOWN_NAMES[town]);
        self.event_add(EventKind::Fish, Some(town), &[], cause, text.clone());
        world.log(text);
    }
}
