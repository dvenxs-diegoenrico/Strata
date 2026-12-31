//! A day of fish: the morning at the landing, every meal, and the evening.
use super::*;

impl Campaign {
    /// Before the homes eat: who the boats and the stallholders of each town are today, whose the
    /// catch is, what each boat's home keeps and offers, and what the stalls buy of it. A town
    /// with boats has nothing left in `catch`; one without shares it as ever.
    pub(in super::super) fn fish_morning(
        &mut self,
        world: &mut World,
        catch: &mut [u32; MAX_TOWNS],
    ) {
        if !self.fish.on {
            return;
        }
        let rule = rules();
        let fisher = careers::track_by_id(&rule.fisher_track);
        let trader = careers::track_by_id(&rule.trader_track);
        // (person, weight), in ascending id as the jobs are.
        let mut boats: [Vec<(usize, u64)>; MAX_TOWNS] = Default::default();
        // (rank, skill, person) of the traders who can keep a stall today.
        let mut keepers: [Vec<(u8, u16, usize)>; MAX_TOWNS] = Default::default();
        // Traders of the rank, at work or not.
        let mut traders = [0_u32; MAX_TOWNS];
        for (&id, job) in &self.jobs {
            let track = Some(usize::from(job.track));
            if track != fisher && track != trader {
                continue;
            }
            let life = &self.lives[id];
            let town = world.people[id].town;
            if life.death.is_some()
                || town >= self.town_count
                || self.homes[life.household].town != town
            {
                continue;
            }
            let able = life.activity.works() && life.condition.is_none();
            if track == fisher {
                if able {
                    boats[town].push((id, rule.skill_base + u64::from(job.skill)));
                }
            } else if job.rank >= rule.stall_rank {
                traders[town] += 1;
                if able {
                    keepers[town].push((job.rank, job.skill, id));
                }
            }
        }
        self.fish.tab_of = None;
        self.fish.tab.clear();
        for town in 0..self.town_count {
            let price = self.fish_price_now(town);
            let fish = &mut self.fish;
            fish.price[town] = price;
            fish.book[town] = FishDay {
                caught: catch[town],
                ..FishDay::default()
            };
            fish.tables[town].clear();
            fish.stalls[town].clear();
            fish.deals[town].clear();
            fish.landings[town].clear();
            fish.short[town] = u32::MAX;
            // A town takes up the stalls on a day its boats land fish for them to buy.
            let lands = !boats[town].is_empty() && catch[town] > 0;
            let working = lands && !keepers[town].is_empty();
            self.fish_step_today(world, town, traders[town], working);
            if !lands {
                boats[town].clear();
                continue;
            }
            self.land_catch(town, &boats[town], std::mem::take(&mut catch[town]));
        }
        // Whoever goes to another town for fish buys before the stalls there (`road.rs`).
        self.road_morning(world, &mut keepers);
        for town in 0..self.town_count {
            // The stalls buy of the boats that landed; one with fish from the road is set up
            // on any day.
            let brought = |&(_, at): &(u32, usize)| at == town;
            let stocked = !boats[town].is_empty() || self.fish.road.selling.values().any(brought);
            if stocked && self.fish.step[town] >= FishStep::Stalls {
                self.stock_stalls(town, &mut keepers[town]);
            }
        }
    }

    /// The step of a town today. It opens the day a trader of the rank works and its boats land
    /// fish (`working`) while the town holds the techniques, and lasts while it holds them and has such a trader, at work or not: a
    /// week of rest sends the fish back to the landing, not the town back a step.
    fn fish_step_today(&mut self, world: &mut World, town: usize, traders: u32, working: bool) {
        let rule = rules();
        let before = self.fish.step[town];
        // The news of each technique the stalls need, while the town holds it.
        let since: Vec<usize> = rule
            .stall_techniques
            .iter()
            .filter_map(|id| self.held_since(town, id))
            .collect();
        let held = since.len() == rule.stall_techniques.len();
        if held {
            self.fish.grounds[town] = since;
        }
        let knows = traders > 0 && held;
        let now = match before {
            FishStep::Shore if knows && working => FishStep::Stalls,
            FishStep::Stalls | FishStep::Road if knows => before,
            _ => FishStep::Shore,
        };
        if now == before {
            return;
        }
        self.fish.step[town] = now;
        let text = if now != FishStep::Shore {
            self.fish.totals.opened += 1;
            &rule.opens
        } else {
            self.fish.totals.closed += 1;
            &rule.closes
        };
        let text = text.replace("{town}", TOWN_NAMES[town]);
        // Why: the stalls open on the news of the last technique they needed; they close on
        // the news of losing one, which itself points at the news it undoes. A town that goes
        // back to the shore still knowing how has lost its last trader of the rank: no one
        // news tells of that.
        let grounds = &self.fish.grounds[town];
        let cause = if now != FishStep::Shore {
            grounds.iter().copied().max()
        } else if held {
            None
        } else {
            let undone = |e: &&Event| {
                e.kind == EventKind::Discovery
                    && e.town == Some(town)
                    && e.cause.is_some_and(|cause| grounds.contains(&cause))
            };
            self.events.iter().rev().find(undone).map(|e| e.id)
        };
        let told = self.event_add(EventKind::Fish, Some(town), &[], cause, text.clone());
        world.log(text);
        if before == FishStep::Road {
            self.road_lost(world, town, told);
        }
    }

    /// The catch goes to the boats by weight, the remainder to the first, and each boat's share
    /// to the table of its home: what its members will eat today, and the rest for sale.
    fn land_catch(&mut self, town: usize, boats: &[(usize, u64)], caught: u32) {
        let whole: u64 = boats.iter().map(|boat| boat.1).sum();
        let mut shares: Vec<u32> = boats
            .iter()
            .map(|boat| (u64::from(caught) * boat.1 / whole) as u32)
            .collect();
        shares[0] += caught - shares.iter().sum::<u32>();
        let mut tables: BTreeMap<usize, Table> = BTreeMap::new();
        for (&(id, _), &share) in boats.iter().zip(&shares) {
            self.fish.landings[town].push((id, share));
            let home = self.lives[id].household;
            let table = tables.entry(home).or_insert(Table {
                home,
                seller: id,
                own: 0,
                offer: 0,
            });
            table.offer += share;
        }
        for table in tables.values_mut() {
            let members = &self.homes[table.home].members;
            let eaten = |&id: &usize| self.rations.get(id).copied().unwrap_or(0);
            table.own = table.offer.min(members.iter().map(eaten).sum());
            table.offer -= table.own;
        }
        self.fish.tables[town].extend(tables.into_values());
    }

    /// The stallholders buy what the boats offer, a lot at a time and in turn, while their home
    /// can pay it and they are under what they sold yesterday and a little over.
    fn stock_stalls(&mut self, town: usize, keepers: &mut Vec<(u8, u16, usize)>) {
        let rule = rules();
        // (Whoever came back with fish last night sells it today, whatever their rank.)
        let selling = self.fish.road.selling.clone();
        let load = |keeper: usize| selling.get(&keeper).map_or(0, |load| load.0);
        keepers.sort_unstable_by(|a, b| {
            (load(b.2) > 0, b.0, b.1, a.2).cmp(&(load(a.2) > 0, a.0, a.1, b.2))
        });
        keepers.truncate(rule.max_stalls);
        if keepers.is_empty() {
            return;
        }
        // What each stallholder's home keeps back: its bread of today.
        let keep: Vec<u64> = keepers
            .iter()
            .map(|&(_, _, keeper)| self.bread_cost(self.lives[keeper].household))
            .collect();
        let fish = &mut self.fish;
        let mut stalls: Vec<Stall> = keepers
            .iter()
            .map(|&(_, _, keeper)| Stall {
                keeper,
                home: self.lives[keeper].household,
                stock: load(keeper),
                sold: 0,
                old: load(keeper),
            })
            .collect();
        let lot = u64::from(rule.lot);
        let mut room: Vec<u64> = stalls
            .iter()
            .map(|stall| {
                let sold = u64::from(fish.sold.get(&stall.keeper).copied().unwrap_or(0));
                let most = sold * rule.cap_percent / 100 / lot + rule.cap_floor;
                most.saturating_sub(u64::from(stall.old) / lot)
            })
            .collect();
        let wholesale = Self::wholesale_price(fish.price[town]);
        let count = stalls.len();
        let mut turn = 0;
        for table in &mut fish.tables[town] {
            let mut lots = vec![0_u32; count];
            while table.offer >= rule.lot {
                let takes = |&at: &usize| {
                    room[at] > 0
                        && stalls[at].home != table.home
                        && self.homes[stalls[at].home].coins >= wholesale + keep[at]
                };
                let Some(at) = (0..count).map(|k| (turn + k) % count).find(takes) else {
                    break;
                };
                transfer(&mut self.homes, stalls[at].home, table.home, wholesale);
                table.offer -= rule.lot;
                stalls[at].stock += rule.lot;
                room[at] -= 1;
                lots[at] += 1;
                turn = at + 1;
            }
            for (stall, &lots) in stalls.iter().zip(&lots) {
                if lots == 0 {
                    continue;
                }
                let coins = u64::from(lots) * wholesale;
                fish.book[town].coins += coins;
                fish.totals.wholesale += u64::from(lots * rule.lot);
                fish.totals.to_boats += coins;
                fish.deals[town].push(FishDeal {
                    seller: table.seller,
                    seller_home: table.home,
                    buyer: Buyer::Stall(stall.keeper),
                    tenths: lots * rule.lot,
                    coins,
                    place: FishPlace::Landing,
                });
            }
        }
        stalls.sort_unstable_by_key(|stall| stall.keeper);
        fish.stalls[town] = stalls;
    }

    /// After the homes ate: what is unsold, on the boats' tables and at the stalls, is kept for
    /// tomorrow's giving, and what was left of today's is lost. `shared` is what nobody ate of the
    /// catch of the towns with no boats.
    pub(in super::super) fn fish_evening(&mut self, shared: &[u32; MAX_TOWNS]) {
        if !self.fish.on {
            return;
        }
        let fish = &mut self.fish;
        fish.sold.clear();
        for town in 0..self.town_count {
            let tables = fish.tables[town]
                .iter()
                .map(|table| table.own + table.offer);
            let stalls = fish.stalls[town]
                .iter()
                .map(|stall| stall.stock - stall.old);
            // What came by road and did not sell has had its night.
            let old: u32 = fish.stalls[town].iter().map(|stall| stall.old).sum();
            fish.road.spoil(old);
            let book = &mut fish.book[town];
            book.kept = tables.chain(stalls).sum();
            book.spoiled = fish.free[town] + shared[town] + old;
            fish.free[town] = book.kept;
            for stall in &fish.stalls[town] {
                fish.sold.insert(stall.keeper, stall.sold);
            }
            fish.totals.caught += u64::from(book.caught);
            fish.totals.own += u64::from(book.own);
            fish.totals.bought += u64::from(book.bought);
            fish.totals.given += u64::from(book.given);
            fish.totals.spoiled += u64::from(book.spoiled);
        }
    }
}

impl FishTrade {
    /// A meal of `need` tenths for a member of `home`, when there is fish for it: the home's own
    /// catch or stall, yesterday's given away to who cannot pay `bread`, or bought, never for
    /// more than `dear`, what this meal would cost them as bread. `false` leaves everything as
    /// it was.
    pub(in super::super) fn serve(
        &mut self,
        homes: &mut [Household],
        home: usize,
        need: u32,
        (bread, dear): (u64, u64),
    ) -> bool {
        let town = homes[home].town;
        let (tables, stalls) = (&mut self.tables[town], &mut self.stalls[town]);
        if tables.is_empty() && stalls.is_empty() && self.free[town] < need {
            return false;
        }
        let book = &mut self.book[town];
        let mine = tables.binary_search_by_key(&home, |table| table.home).ok();
        if let Some(table) = mine
            .map(|at| &mut tables[at])
            .filter(|table| table.own >= need)
        {
            table.own -= need;
            book.own += need;
            return true;
        }
        let own = |stall: &&mut Stall| stall.home == home && stall.stock >= need;
        if let Some(stall) = stalls.iter_mut().find(own) {
            stall.stock -= need;
            stall.old = stall.old.saturating_sub(need);
            book.own += need;
            return true;
        }
        if self.free[town] >= need && homes[home].coins < bread {
            self.free[town] -= need;
            book.given += need;
            return true;
        }
        let other = |stall: &Stall| stall.home != home && stall.stock >= need;
        let stall = stalls.iter().position(other);
        let table = match stall {
            Some(_) => None,
            None if need >= self.short[town] => None,
            None => {
                let sells = |table: &Table| table.home != home && table.offer >= need;
                let found = tables.iter().position(sells);
                // Offers only shrink: once no boat has this much, none will today.
                if found.is_none() && mine.is_none_or(|at| tables[at].offer < need) {
                    self.short[town] = need;
                }
                found
            }
        };
        let (seller, seller_home, place) = match (stall, table) {
            (Some(at), _) => (
                stalls[at].keeper,
                stalls[at].home,
                FishPlace::Stall(stalls[at].keeper),
            ),
            (None, Some(at)) => (tables[at].seller, tables[at].home, FishPlace::Landing),
            (None, None) => return false,
        };
        // What this home already took of this seller today: the rule's own tab.
        if self.tab_of != Some(home) {
            self.tab_of = Some(home);
            self.tab.clear();
        }
        let same = |line: &(usize, FishPlace, u32, u64)| line.0 == seller && line.1 == place;
        let line = self.tab.iter().position(same);
        let (had, paid) = line.map_or((0, 0), |at| (self.tab[at].2, self.tab[at].3));
        let due = cost(had + need, self.price[town]) - paid;
        if due > dear || homes[home].coins < due {
            return false;
        }
        transfer(homes, home, seller_home, due);
        match (stall, table) {
            (Some(at), _) => {
                stalls[at].stock -= need;
                stalls[at].old = stalls[at].old.saturating_sub(need);
                stalls[at].sold += need;
                self.totals.at_stalls += u64::from(need);
                self.totals.to_stalls += due;
            }
            (None, Some(at)) => {
                tables[at].offer -= need;
                self.totals.to_boats += due;
            }
            (None, None) => {}
        }
        book.bought += need;
        book.coins += due;
        match line {
            Some(at) => {
                self.tab[at].2 += need;
                self.tab[at].3 += due;
            }
            None => self.tab.push((seller, place, need, due)),
        }
        // For the onlooker only: a home eats in one go, so its sales are the last of the list.
        let deals = &mut self.deals[town];
        let theirs = |deal: &&FishDeal| deal.buyer == Buyer::Home(home);
        let same = |deal: &FishDeal| deal.seller == seller && deal.place == place;
        let known = deals.iter().rev().take_while(theirs).position(same);
        match known.map(|back| deals.len() - 1 - back) {
            Some(at) => {
                deals[at].tenths += need;
                deals[at].coins += due;
            }
            None => deals.push(FishDeal {
                seller,
                seller_home,
                buyer: Buyer::Home(home),
                tenths: need,
                coins: due,
                place,
            }),
        }
        true
    }

    /// A meal from the shared catch of a town with no boats: given, as it always was.
    pub(in super::super) fn shared(&mut self, town: usize, need: u32) {
        if self.on {
            self.book[town].given += need;
            self.book[town].shared += need;
            self.totals.shared += u64::from(need);
        }
    }
}
