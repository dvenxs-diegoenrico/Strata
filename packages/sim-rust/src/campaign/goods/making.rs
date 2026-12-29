//! What a thing takes to make: somebody who knows how, materials, hands and days. The home gives
//! its own, for no wage, or pays by the day to whoever does, by name. Nothing is free to make.
use super::homes::{Owned, Skill, Thing};
use super::*;

/// How a home gets a thing, from giving everything to paying for everything. Stable order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Way {
    /// They bring the materials and build it.
    OwnHands,
    /// They bring the materials and hire who builds.
    OwnMaterials,
    /// They pay for the materials and build it.
    OwnBuilding,
    /// They pay for everything.
    Bought,
}

/// One way open to a home today.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub way: Way,
    /// Paid in all, by the day, to those who come to work.
    pub coins: u64,
    /// Days of the home's own people, without a wage.
    pub days: u32,
    pub builder: usize,
    /// What a hired day costs.
    day: u64,
    gatherer: usize,
    /// What it costs the home counting its own days at its own wage.
    worth: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Making {
    pub craft_permille: u32,
    pub strength_most: u32,
    pub built_teaches: u16,
    hire_permille: u64,
    keep_bread_days: u64,
    pub calm_days: u32,
    pub turn_months: u32,
    longest_days: u32,
    pub mend_at: u16,
    mend_part: u32,
    pub vacant_days: u32,
}

impl Making {
    pub fn valid(&self) -> bool {
        self.turn_months > 0
            && self.mend_part > 0
            && self.mend_at <= 1_000
            && self.craft_permille <= 1_000
            && self.strength_most <= 1_000
    }
}

/// A thing being made or mended.
#[derive(Debug, Clone)]
pub(super) struct Work {
    pub home: usize,
    pub town: usize,
    pub thing: Thing,
    pub mend: bool,
    pub quote: Quote,
    pub gatherer: usize,
    gather: u32,
    build: u32,
    began: u32,
}

/// Who can be hired in a town this month.
pub(super) struct Hands {
    /// With what they know of building, best first.
    pub builders: Vec<(u16, usize)>,
    /// A worker of each home, the poorest homes first.
    pub gatherers: Vec<usize>,
}

/// Days of the week a home's works go on, counted from its own.
const WORK_DAYS: [u32; 2] = [0, 3];

impl Campaign {
    /// The oven or the hand mill that a home is having made, and how far it has got. A thing that
    /// is only being mended is not here.
    pub fn raising_thing(&self, household: usize) -> Option<(Thing, Raising)> {
        let mut works = self.goods.homes.works.iter();
        let work = works.find(|work| work.home == household && !work.mend)?;
        let (gather, build) = days_of(work.thing, false);
        let raising = Raising {
            left: work.gather + work.build,
            of: gather + build,
            builder: work.quote.builder,
            helpers: vec![work.gatherer],
        };
        Some((work.thing, raising))
    }

    /// Whether a person can give days of work: of an age, and nobody's doctor.
    pub(super) fn can_work(&self, world: &World, id: usize) -> bool {
        let person = &world.people[id];
        let stage = life().stage(person.age(self.day / DAYS_PER_MONTH));
        person.died.is_none()
            && !self.lives[id].practitioner
            && self.workplace(id).is_none()
            && life().stages[stage].work_permille >= 800
    }

    /// Whose days cost the home least: its adult with the lowest wage.
    pub(super) fn own_worker(&self, world: &World, home: usize) -> Option<usize> {
        let members = self.homes[home].members.iter().copied();
        members
            .filter(|&id| self.can_work(world, id))
            .min_by_key(|&id| (self.wage_permille(id), id))
    }

    pub(super) fn hands_for_hire(&self, world: &World, town: usize) -> Hands {
        let mut homes: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&home| self.homes[home].town == town)
            .collect();
        let people = homes.iter().flat_map(|&home| &self.homes[home].members);
        let mut builders: Vec<(u16, usize)> = people
            .copied()
            .filter(|&id| self.can_work(world, id))
            .map(|id| (self.skill_in(id, Skill::Building), id))
            .collect();
        builders.sort_unstable_by_key(|&(knows, id)| (std::cmp::Reverse(knows), id));
        homes.sort_by_key(|&home| (self.purse(home), home));
        let gatherers = homes
            .into_iter()
            .filter_map(|home| self.own_worker(world, home))
            .collect();
        Hands {
            builders,
            gatherers,
        }
    }

    /// The ways open today for a home to get a thing, whether or not it can pay for them.
    pub fn quotes(&self, world: &World, household: usize, thing: Thing) -> Vec<Quote> {
        let hands = self.hands_for_hire(world, self.homes[household].town);
        self.ways(world, household, thing, false, &hands)
    }

    pub(super) fn ways(
        &self,
        world: &World,
        home: usize,
        thing: Thing,
        mend: bool,
        hands: &Hands,
    ) -> Vec<Quote> {
        let (gather, build) = days_of(thing, mend);
        let know = rules().things.of(thing).know;
        let town = self.homes[home].town;
        let average = self.goods.homes.day_wage[town].max(1);
        let hired = (average * rules().making.hire_permille / 1_000).max(1);
        let wage = |id: usize| average * u64::from(self.wage_permille(id)) / 1_000;
        let outside = |id: usize| self.lives[id].household != home;
        let busy = |id: usize| {
            let works = self.goods.homes.works.iter();
            works
                .filter(|work| work.home != home)
                .any(|work| work.quote.builder == id || work.gatherer == id)
        };
        let able = hands
            .builders
            .iter()
            .take_while(|&&(knows, _)| knows >= know);
        let able: Vec<usize> = able.map(|&(_, id)| id).collect();
        let own_builder = able.iter().copied().find(|&id| !outside(id));
        let hired_builder = able.iter().copied().find(|&id| outside(id) && !busy(id));
        let own_hand = self.own_worker(world, home);
        let hired_hand = hands
            .gatherers
            .iter()
            .copied()
            .find(|&id| outside(id) && !busy(id) && Some(id) != hired_builder);
        let ways = [
            (Way::OwnHands, own_hand, own_builder),
            (Way::OwnMaterials, own_hand, hired_builder),
            (Way::OwnBuilding, hired_hand, own_builder),
            (Way::Bought, hired_hand, hired_builder),
        ];
        // With nothing to bring, a mending is the builder's days and no more.
        let ways = ways
            .into_iter()
            .filter(|&(way, ..)| gather > 0 || matches!(way, Way::OwnHands | Way::OwnMaterials));
        ways.filter_map(|(way, gatherer, builder)| {
            let builder = builder?;
            let gatherer = if gather > 0 { gatherer? } else { builder };
            let mut quote = Quote {
                way,
                coins: 0,
                days: 0,
                builder,
                day: hired,
                gatherer,
                worth: 0,
            };
            for (id, days) in [(gatherer, gather), (builder, build)] {
                if outside(id) {
                    quote.coins += hired * u64::from(days);
                } else {
                    quote.days += days;
                    quote.worth += wage(id) * u64::from(days);
                }
            }
            quote.worth += quote.coins;
            Some(quote)
        })
        .collect()
    }

    /// Starts the cheapest way a home can take, if there is one.
    pub(super) fn start_work(
        &mut self,
        world: &World,
        home: usize,
        thing: Thing,
        mend: bool,
        hands: &mut Option<Hands>,
    ) {
        let town = self.homes[home].town;
        let wood = if mend {
            0
        } else {
            rules().things.of(thing).wood
        };
        if self.goods.homes.works.iter().any(|work| work.home == home) || !self.has_wood(town, wood)
        {
            return;
        }
        let bread = u64::from(self.markets[town].price) * self.homes[home].members.len() as u64;
        let keep = bread * rules().making.keep_bread_days;
        let Some(spare) = self.purse(home).checked_sub(keep) else {
            return;
        };
        let hands = hands.get_or_insert_with(|| self.hands_for_hire(world, town));
        let ways = self.ways(world, home, thing, mend, hands);
        let best = ways
            .into_iter()
            .filter(|quote| quote.coins <= spare)
            .min_by_key(|quote| (quote.worth, quote.way));
        let Some(quote) = best else { return };
        self.cut_wood(town, wood);
        let (gather, build) = days_of(thing, mend);
        self.goods.homes.works.push(Work {
            home,
            town,
            thing,
            mend,
            gatherer: quote.gatherer,
            quote,
            gather,
            build,
            began: self.day,
        });
    }

    /// Whether a person spends the day making something, away from the fields and unpaid by them.
    pub(in super::super) fn making_today(&self, person: usize) -> bool {
        self.goods.homes.away.contains(&person)
    }

    /// By person, whether they make a thing or serve in a workshop today; empty if nobody does.
    pub(in super::super) fn elsewhere_today(&self) -> Vec<bool> {
        let away = &self.goods.homes.away;
        if away.is_empty() && self.goods.shops.staff.is_empty() {
            return Vec::new();
        }
        let mut elsewhere = vec![false; self.lives.len()];
        for &id in away.iter().chain(self.goods.shops.staff.keys()) {
            elsewhere[id] = self.making_today(id) || self.at_shop_today(id);
        }
        elsewhere
    }

    /// The day's work on what homes are making.
    pub(in super::super) fn daily_making(&mut self, world: &mut World) {
        if !self.goods.on {
            return;
        }
        self.goods.homes.away.clear();
        let works = std::mem::take(&mut self.goods.homes.works);
        for mut work in works {
            let gone = self.homes[work.home].members.is_empty()
                || self.homes[work.home].town != work.town
                // Nobody mends what has burnt or broken.
                || (work.mend && !self.has(work.home, work.thing))
                || self.day - work.began > rules().making.longest_days;
            if gone {
                continue;
            }
            let weekday = (self.day + work.home as u32) % DAYS_PER_WEEK;
            if WORK_DAYS.contains(&weekday) {
                self.work_a_day(world, &mut work);
            }
            if work.gather + work.build == 0 {
                self.finish_thing(world, &work);
            } else {
                self.goods.homes.works.push(work);
            }
        }
        self.daily_sites(world);
    }

    fn work_a_day(&mut self, world: &World, work: &mut Work) {
        let gathering = work.gather > 0;
        let worker = if gathering {
            work.gatherer
        } else {
            work.quote.builder
        };
        let here = self.can_work(world, worker) && world.people[worker].town == work.town;
        if !here {
            self.replace_worker(world, work, gathering);
            return;
        }
        if self.goods.homes.away.contains(&worker) {
            return;
        }
        let their_home = self.lives[worker].household;
        if their_home != work.home {
            // Paid by the day: with an empty purse the work waits.
            if self.homes[work.home].coins < work.quote.day {
                return;
            }
            transfer(&mut self.homes, work.home, their_home, work.quote.day);
            self.goods.homes.totals.coins += work.quote.day;
        }
        self.goods.homes.away.insert(worker);
        if gathering {
            work.gather -= 1;
        } else {
            work.build -= 1;
        }
    }

    /// Whoever was at it has died, left or grown old: the home looks for somebody else.
    fn replace_worker(&self, world: &World, work: &mut Work, gathering: bool) {
        let hands = self.hands_for_hire(world, work.town);
        let ways = self.ways(world, work.home, work.thing, work.mend, &hands);
        let next = ways
            .into_iter()
            .min_by_key(|quote| (quote.worth, quote.way));
        let Some(next) = next else { return };
        if gathering {
            work.gatherer = next.gatherer;
        } else {
            work.quote.builder = next.builder;
        }
    }

    fn finish_thing(&mut self, world: &mut World, work: &Work) {
        let builder = work.quote.builder;
        let learnt = &mut self.goods.homes.building[builder];
        *learnt = (*learnt + rules().making.built_teaches).min(1_000);
        let day = self.day;
        let owned = self.goods.homes.owned.entry(work.home).or_default();
        if work.mend {
            if let Some(thing) = owned.iter_mut().find(|one| one.thing == work.thing) {
                thing.wear = 0;
            }
            self.goods.homes.totals.mended += 1;
            return;
        }
        if owned.iter().any(|one| one.thing == work.thing) {
            return;
        }
        owned.push(Owned {
            thing: work.thing,
            since: day,
            wear: 0,
        });
        owned.sort_by_key(|one| one.thing);
        self.goods.homes.totals.made[work.quote.way as usize] += 1;
        self.tell_made(world, work, builder);
    }

    fn tell_made(&mut self, world: &mut World, work: &Work, builder: usize) {
        let town = TOWN_NAMES[work.town];
        let name = world.people[builder].name(builder);
        let own = self.lives[builder].household == work.home;
        let members = &self.homes[work.home].members;
        let head = *members
            .iter()
            .min_by_key(|&&id| (world.people[id].born, id))
            .expect("a home with people");
        let thing = work.thing.name();
        let first = work.thing == Thing::Oven && self.goods.homes.first_told[work.town].is_none();
        // Told of every home alike, so that following somebody changes nothing; but only the first of a
        // town is the island's news.
        let kind = if first {
            EventKind::Goods
        } else {
            EventKind::Homemade
        };
        let text = match (first, own) {
            (true, true) => format!("El primer horno de {town}: {name} lo levanta en su casa."),
            (true, false) => format!(
                "El primer horno de {town}: {name} lo levanta en casa de {}.",
                world.people[head].name(head)
            ),
            (false, true) => format!("{name} hace {thing} para su casa."),
            (false, false) => format!(
                "{name} hace {thing} en casa de {}, que lo paga.",
                world.people[head].name(head)
            ),
        };
        // What let them do it: the trade they learnt, if it is one.
        let trade = self.lives[builder].history.iter().rev().copied();
        let cause = trade
            .into_iter()
            .find(|&event| self.events[event].kind == EventKind::Career);
        let actors = if head == builder {
            vec![builder]
        } else {
            vec![builder, head]
        };
        let told = self.event_add(kind, Some(work.town), &actors, cause, text.clone());
        if first {
            self.goods.homes.first_told[work.town] = Some(told);
            world.log(text);
        }
    }
}

/// Days of bringing materials and of building; a mending takes a part of the building alone.
fn days_of(thing: Thing, mend: bool) -> (u32, u32) {
    let rule = rules().things.of(thing);
    if mend {
        (0, rule.build_days.div_ceil(rules().making.mend_part))
    } else {
        (rule.gather_days, rule.build_days)
    }
}
