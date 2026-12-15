//! Monthly simulation for the native demo. This is a smaller ruleset than M5.

use crate::calendar::{Calendar, HOURS_PER_DAY, HOURS_PER_MONTH};
use crate::market::{Market, Trade};
use crate::replay::Order;
use crate::rng::{Rng, RngStreams};
use std::collections::VecDeque;

#[path = "campaign/mod.rs"]
pub mod campaign;

pub const TOWN_COUNT: usize = 5;
pub const END_MONTH: u32 = 1_200;
pub const TOWN_NAMES: [&str; TOWN_COUNT] =
    ["Puerto", "Las Terrazas", "Ribera", "La Cumbre", "Cenizal"];
pub(crate) const MAX_LIVING: u32 = 65_536;
const LOG_LIMIT: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decree {
    Bless,
    Drought,
    Shelter,
    Families,
}

impl Decree {
    pub const fn duration(self) -> u32 {
        match self {
            Self::Shelter => 6,
            _ => 12,
        }
    }

    pub const fn cost(self) -> u8 {
        match self {
            Self::Drought => 0,
            Self::Families => 2,
            _ => 1,
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Bless => "Bendición de cosecha",
            Self::Drought => "Sequía",
            Self::Shelter => "Bendición de resguardo",
            Self::Families => "Bendición de familias",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LifeAction {
    Help,
    Rest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeOrder {
    pub tick: u32,
    pub person: usize,
    pub action: LifeAction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Person {
    pub town: usize,
    pub born: i32,
    pub died: Option<u32>,
    pub parents: Option<[usize; 2]>,
    pub partner: Option<usize>,
    pub latest_child: Option<usize>,
    pub children: u16,
    pub generation: u16,
    pub female: bool,
    pub starved: bool,
    next_birth: u32,
}

impl Person {
    pub fn age(&self, month: u32) -> u32 {
        ((self.died.unwrap_or(month) as i32 - self.born) / 12) as u32
    }

    pub fn name(&self, id: usize) -> String {
        let names = if self.female {
            [
                "Mara", "Sela", "Nia", "Lumi", "Yara", "Zuri", "Edda", "Ila", "Runa", "Tilda",
                "Anwen", "Brisa", "Cora", "Dana", "Elsa", "Fenna", "Greta", "Hild", "Isra", "Jora",
                "Kaia", "Liv", "Mina", "Neve", "Orla", "Pia", "Reva", "Sunna", "Thea", "Una",
                "Vera", "Wren",
            ]
        } else {
            [
                "Tomas", "Iven", "Odo", "Kerr", "Brann", "Hale", "Alder", "Bram", "Cael", "Dorn",
                "Egil", "Finn", "Garr", "Holt", "Ivar", "Jory", "Knut", "Lorn", "Merek", "Nils",
                "Osric", "Pell", "Rurik", "Sten", "Torin", "Ulf", "Varn", "Wyl", "Yoren", "Zane",
                "Arne", "Bjorn",
            ]
        };
        // Port of the display-only lineage name hash in apps/demo/src/names.ts.
        let lineage = (id as u32).wrapping_add(1);
        let hash = lineage.wrapping_mul(0x9e3779b1) ^ 0x85ebca6b;
        let hash = (hash ^ (hash >> 15)).wrapping_mul(0x2c1b3c6d);
        let hash = (hash ^ (hash >> 12)).wrapping_mul(0x297a2d39);
        let index = (hash ^ (hash >> 15)) as usize % names.len();
        format!("{} L{}", names[index], id + 1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Town {
    pub population: u32,
    pub grain: u32,
    /// Unmet demand this month, in percent.
    pub shortage: u32,
    pub weather: u32,
    pub order: Option<(Decree, u32)>,
    pub market: Market,
    pub last_market: Option<MarketReport>,
    capacity: u32,
}

pub(crate) const DRY_CLIMATE: u32 = 82;

impl Town {
    pub fn available_capacity(&self) -> u32 {
        self.capacity.saturating_sub(self.population)
    }

    pub fn drought(&self) -> bool {
        self.weather < DRY_CLIMATE
            || self
                .order
                .is_some_and(|(decree, _)| decree == Decree::Drought)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarketReport {
    pub month: u32,
    pub weather: u32,
    pub order: Option<Decree>,
    pub trade: Trade,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub month: u32,
    pub text: String,
}

pub struct World {
    seed: u32,
    founders: u32,
    month: u32,
    people: Vec<Person>,
    living: Vec<usize>,
    towns: [Town; TOWN_COUNT],
    chronicle: VecDeque<Entry>,
    rng: RngStreams,
    providence: u8,
    generation: u16,
    famine_streak: u32,
    famine_best: u32,
    year_hungry: bool,
    births: u32,
    deaths: u32,
    orders: Vec<Order>,
    life_orders: Vec<LifeOrder>,
    campaign: Option<campaign::Campaign>,
}

impl World {
    pub fn new(seed: u32, founders: u32) -> Self {
        let founders = founders.clamp(TOWN_COUNT as u32, MAX_LIVING);
        let mut world = Self {
            seed,
            founders,
            month: 0,
            people: Vec::with_capacity(founders as usize),
            living: Vec::with_capacity(founders as usize),
            towns: std::array::from_fn(|i| {
                let people = founders / TOWN_COUNT as u32
                    + u32::from(i < (founders % TOWN_COUNT as u32) as usize);
                Town {
                    population: people,
                    grain: people * 4,
                    shortage: 0,
                    weather: 100,
                    order: None,
                    market: Market::new(people),
                    last_market: None,
                    capacity: people * 8 / 5,
                }
            }),
            chronicle: VecDeque::new(),
            rng: RngStreams::new(u64::from(seed)).expect("a u32 is always a valid seed"),
            providence: 3,
            generation: 1,
            famine_streak: 0,
            famine_best: 0,
            year_hungry: false,
            births: 0,
            deaths: 0,
            orders: Vec::new(),
            life_orders: Vec::new(),
            campaign: None,
        };
        let rng = world
            .rng
            .stream("demo.genesis")
            .expect("constant stream name");
        for i in 0..founders as usize {
            let age = if roll(rng, 100) < 76 {
                roll(rng, 600)
            } else {
                600 + roll(rng, 360)
            };
            world.people.push(Person {
                town: i % TOWN_COUNT,
                born: -(age as i32),
                died: None,
                parents: None,
                partner: None,
                latest_child: None,
                children: 0,
                generation: 1,
                female: roll(rng, 2) == 0,
                starved: false,
                next_birth: roll(rng, 24),
            });
            world.living.push(i);
        }
        world.log("Cinco pueblos despiertan en la isla.".into());
        world
    }

    pub fn seed(&self) -> u32 {
        self.seed
    }
    pub fn month(&self) -> u32 {
        self.month
    }
    pub fn tick(&self) -> u32 {
        self.campaign
            .as_ref()
            .map_or(self.month * HOURS_PER_MONTH, |campaign| {
                campaign.day() * HOURS_PER_DAY
            })
    }
    pub fn calendar(&self) -> Calendar {
        Calendar::at(self.tick())
    }
    pub(crate) fn founders(&self) -> u32 {
        self.founders
    }

    /// A summary of the world as it stands: the date, every person, every town, the random
    /// streams and, in a campaign, households, treasuries and events. A save keeps it, and loading
    /// checks that replaying the orders reached the same world. Not cryptographic.
    pub fn state_digest(&self) -> [u32; 2] {
        let mut hasher = crate::hash::Hasher::default();
        let optional = |value: Option<usize>| value.map_or(u32::MAX, |value| value as u32);
        hasher
            .u32(self.seed)
            .u32(self.founders)
            .u32(self.month)
            .u32(self.tick())
            .u32(u32::from(self.providence))
            .u32(u32::from(self.generation))
            .u32(self.famine_streak)
            .u32(self.famine_best)
            .u32(u32::from(self.year_hungry))
            .u32(self.births)
            .u32(self.deaths)
            .u32(self.people.len() as u32)
            .u32(self.living.len() as u32)
            .u32(self.chronicle.len() as u32)
            .u32(self.orders.len() as u32)
            .u32(self.life_orders.len() as u32);
        for person in &self.people {
            let [first, second] = person
                .parents
                .map_or([u32::MAX; 2], |p| p.map(|id| id as u32));
            hasher
                .u32(person.town as u32)
                .u32(person.born as u32)
                .u32(person.died.unwrap_or(u32::MAX))
                .u32(first)
                .u32(second)
                .u32(optional(person.partner))
                .u32(optional(person.latest_child))
                .u32(u32::from(person.children))
                .u32(u32::from(person.generation))
                .u32(u32::from(person.female) | u32::from(person.starved) << 1)
                .u32(person.next_birth);
        }
        for &id in &self.living {
            hasher.u32(id as u32);
        }
        for town in &self.towns {
            hasher
                .u32(town.population)
                .u32(town.grain)
                .u32(town.shortage)
                .u32(town.weather)
                .u32(town.capacity);
            town.market.hash_into(&mut hasher);
        }
        for stream in self.rng.export_states() {
            hasher.str(&stream.name);
            for word in stream.state {
                hasher.u32(word);
            }
        }
        if let Some(campaign) = &self.campaign {
            campaign.hash_into(&mut hasher);
        }
        hasher.digest_parts()
    }
    pub fn orders(&self) -> &[Order] {
        &self.orders
    }
    pub fn life_orders(&self) -> &[LifeOrder] {
        &self.life_orders
    }
    pub fn pending_life(&self) -> Option<LifeOrder> {
        self.life_orders
            .last()
            .copied()
            .filter(|order| order.tick == self.tick())
    }
    pub fn choose_life(&mut self, person: usize, action: LifeAction) -> Result<(), &'static str> {
        if self.campaign.is_some() {
            return self.decide(
                person,
                match action {
                    LifeAction::Help => campaign::Activity::Work,
                    LifeAction::Rest => campaign::Activity::Rest,
                },
            );
        }
        if self.finished() {
            return Err("La partida terminó.");
        }
        if self.pending_life().is_some() {
            return Err("Ya hay una actividad elegida para este mes.");
        }
        let resident = self.people.get(person).ok_or("Habitante desconocido.")?;
        if resident.died.is_some() {
            return Err("Esta persona ya falleció.");
        }
        if action == LifeAction::Help && !(16..70).contains(&resident.age(self.month + 1)) {
            return Err("La cosecha requiere un habitante en edad de trabajar.");
        }
        self.life_orders.push(LifeOrder {
            tick: self.tick(),
            person,
            action,
        });
        Ok(())
    }
    pub fn population(&self) -> usize {
        self.living.len()
    }
    pub fn towns(&self) -> &[Town; TOWN_COUNT] {
        &self.towns
    }
    pub fn person(&self, id: usize) -> &Person {
        &self.people[id]
    }
    pub fn try_person(&self, id: usize) -> Option<&Person> {
        self.people.get(id)
    }
    pub fn people(&self) -> impl ExactSizeIterator<Item = (usize, &Person)> {
        self.people.iter().enumerate()
    }
    pub fn children_of(&self, parent: usize) -> impl Iterator<Item = usize> + '_ {
        self.people().filter_map(move |(id, person)| {
            person
                .parents
                .is_some_and(|parents| parents.contains(&parent))
                .then_some(id)
        })
    }
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        self.chronicle.iter().rev()
    }
    pub fn providence(&self) -> u8 {
        self.providence
    }
    pub fn generation(&self) -> u16 {
        self.generation
    }
    pub fn famine_best(&self) -> u32 {
        self.famine_best
    }
    pub fn births(&self) -> u32 {
        self.births
    }
    pub fn deaths(&self) -> u32 {
        self.deaths
    }
    pub fn finished(&self) -> bool {
        self.month >= END_MONTH || self.living.is_empty()
    }

    pub fn villager(&self, town: usize, advance_from: Option<usize>) -> Option<usize> {
        let mut residents = self.residents(town);
        let first = residents.next()?;
        match advance_from {
            None => Some(first),
            Some(from) if first > from => Some(first),
            Some(from) => residents.find(|&id| id > from).or(Some(first)),
        }
    }

    pub fn residents(&self, town: usize) -> impl Iterator<Item = usize> + '_ {
        self.living
            .iter()
            .copied()
            .filter(move |&id| self.people[id].town == town)
    }

    pub fn heir(&self, id: usize) -> Option<usize> {
        self.living.iter().copied().find(|&candidate| {
            self.people[candidate]
                .parents
                .is_some_and(|parents| parents.contains(&id))
        })
    }

    pub fn decree(&mut self, town: usize, decree: Decree) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        if self
            .campaign
            .as_ref()
            .is_some_and(|campaign| campaign.inputs.len() >= campaign::MAX_INPUTS)
        {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        let place = self.towns.get_mut(town).ok_or("Pueblo inválido.")?;
        if decree == Decree::Drought
            && self.campaign.as_ref().is_some_and(|campaign| {
                campaign.drought_protection(town) == campaign::DroughtProtection::River
            })
        {
            return Err("El río protege a este pueblo de la sequía.");
        }
        if place.order.is_some() {
            return Err("Ya hay un decreto vigente en este pueblo.");
        }
        if self.providence < decree.cost() {
            return Err("Te falta providencia.");
        }
        self.providence -= decree.cost();
        if decree == Decree::Drought {
            self.providence = (self.providence + 2).min(9);
        }
        place.order = Some((decree, self.month + decree.duration()));
        self.orders.push(Order {
            tick: self.tick(),
            town,
            decree,
        });
        if let Some(campaign) = &mut self.campaign {
            campaign.decree(town, decree);
        }
        let act = match decree {
            Decree::Bless => "Cosecha bendecida",
            Decree::Drought => "Lluvias retenidas",
            other => other.name(),
        };
        if decree.duration() == 12 && matches!(decree, Decree::Bless | Decree::Drought) {
            self.log(format!("{act} en {} durante un año.", TOWN_NAMES[town]));
        } else {
            self.log(format!(
                "{act} en {}: {} meses.",
                TOWN_NAMES[town],
                decree.duration()
            ));
        }
        Ok(())
    }

    pub fn advance(&mut self) {
        if self.finished() {
            return;
        }
        if self.campaign.is_some() {
            let month = self.month;
            while self.month == month && !self.finished() {
                self.advance_day();
            }
            return;
        }
        let activity = self.pending_life();
        self.month += 1;
        self.harvest(activity);
        let deaths = self.apply_mortality(activity);
        self.match_partners();
        let births = self.apply_births();
        self.births += births;
        self.deaths += deaths;
        if self.month.is_multiple_of(12) || self.finished() {
            if self.year_hungry {
                self.famine_streak = 0;
            } else {
                self.famine_streak += 1;
            }
            self.famine_best = self.famine_best.max(self.famine_streak);
            self.year_hungry = false;
            self.log(format!(
                "Censo: {} habitantes y {} generaciones.",
                self.population(),
                self.generation
            ));
            if self.month.is_multiple_of(36) {
                self.providence = (self.providence + 1).min(9);
            }
        } else if self.month.is_multiple_of(3) {
            self.log(format!("Este mes: {births} nacimientos, {deaths} muertes."));
        }
        if let Some(order) = activity {
            let resident = &self.people[order.person];
            let action = match order.action {
                LifeAction::Help => "ayudó en la cosecha",
                LifeAction::Rest => "se tomó un mes de descanso",
            };
            self.log(format!("{} {action}.", resident.name(order.person)));
        }
        for town in &mut self.towns {
            if town.order.is_some_and(|(_, until)| until <= self.month) {
                town.order = None;
            }
        }
    }

    fn harvest(&mut self, activity: Option<LifeOrder>) {
        let mut workers = [0u32; TOWN_COUNT];
        for &id in &self.living {
            let person = &self.people[id];
            if (16..70).contains(&person.age(self.month)) {
                workers[person.town] += 1;
            }
        }
        if let Some(order) = activity {
            let resident = &self.people[order.person];
            match order.action {
                LifeAction::Help => workers[resident.town] += 1,
                LifeAction::Rest if (16..70).contains(&resident.age(self.month)) => {
                    workers[resident.town] -= 1
                }
                LifeAction::Rest => {}
            }
        }
        let weather = self
            .rng
            .stream("demo.weather")
            .expect("constant stream name");
        let mut market_news = Vec::new();
        for (index, (town, workers)) in self.towns.iter_mut().zip(workers).enumerate() {
            if self.month % 12 == 1 {
                town.weather = 72 + roll(weather, 57);
            }
            let season = [98, 102, 105, 109, 112, 113, 120, 124, 114, 95, 88, 84];
            let order = town.order.map(|(order, _)| order);
            let decree = match order {
                Some(Decree::Bless) => 145,
                Some(Decree::Drought) => 50,
                None | Some(Decree::Shelter | Decree::Families) => 100,
            };
            let produced = u64::from(workers)
                * 222
                * u64::from(town.weather)
                * season[((self.month - 1) % 12) as usize]
                * decree
                / 100_000_000;
            let trade = town.market.settle(
                town.grain,
                produced as u32,
                town.population,
                workers,
                self.month,
            );
            let unserved = trade.demand - trade.sold;
            let shortage = 100 * unserved / trade.demand.max(1);
            if shortage >= 15 && town.shortage < 15 {
                market_news.push(format!(
                    "{}: faltan {unserved} raciones.",
                    TOWN_NAMES[index]
                ));
            } else if trade.next_price / 20 > trade.price / 20 {
                market_news.push(format!(
                    "{}: el grano sube a {}.",
                    TOWN_NAMES[index], trade.next_price
                ));
            }
            town.shortage = shortage;
            town.grain = (trade.opening_stock + trade.produced - trade.sold).min(town.capacity * 8);
            town.last_market = Some(MarketReport {
                month: self.month,
                weather: town.weather,
                order,
                trade,
            });
            self.year_hungry |= town.shortage >= 15 && town.population != 0;
        }
        for message in market_news {
            self.log(message);
        }
    }

    fn apply_mortality(&mut self, activity: Option<LifeOrder>) -> u32 {
        let rng = self
            .rng
            .stream("demo.mortality")
            .expect("constant stream name");
        let before = self.living.len();
        self.living.retain(|&id| {
            let person = &mut self.people[id];
            let town = &mut self.towns[person.town];
            let age = person.age(self.month);
            let mut baseline: u32 = match age {
                0 => 5,
                1..=15 => 1,
                16..=49 => 2,
                50..=64 => 7,
                65..=79 => 24,
                _ => 72,
            };
            if activity.is_some_and(|order| order.person == id && order.action == LifeAction::Rest)
            {
                baseline = baseline.div_ceil(2);
            }
            if matches!(town.order, Some((Decree::Shelter, _))) {
                baseline = (baseline * 3).div_ceil(4);
            }
            let shortage = town.shortage;
            let roll = roll(rng, 1_000);
            if roll >= baseline + shortage {
                return true;
            }
            person.starved = roll >= baseline;
            person.died = Some(self.month);
            town.population -= 1;
            false
        });
        (before - self.living.len()) as u32
    }

    fn match_partners(&mut self) {
        let mut waiting: [[VecDeque<usize>; 2]; TOWN_COUNT] = Default::default();
        for &id in &self.living {
            let person = &self.people[id];
            if !(18..48).contains(&person.age(self.month))
                || person
                    .partner
                    .is_some_and(|partner| self.people[partner].died.is_none())
            {
                continue;
            }
            let sides = &mut waiting[person.town];
            let side = usize::from(person.female);
            if let Some(peer) = sides[1 - side].pop_front() {
                if related(id, peer, &self.people) {
                    sides[1 - side].push_back(peer);
                    sides[side].push_back(id);
                    continue;
                }
                self.people[peer].partner = Some(id);
                self.people[id].partner = Some(peer);
            } else {
                sides[side].push_back(id);
            }
        }
    }

    fn apply_births(&mut self) -> u32 {
        let rng = self
            .rng
            .stream("demo.births")
            .expect("constant stream name");
        let original_count = self.living.len();
        for index in 0..original_count {
            if self.living.len() as u32 >= MAX_LIVING {
                break;
            }
            let id = self.living[index];
            let person = &self.people[id];
            if !person.female
                || !(18..43).contains(&person.age(self.month))
                || person.next_birth > self.month
            {
                continue;
            }
            let Some(partner) = person.partner else {
                continue;
            };
            if self.people[partner].died.is_some() {
                continue;
            }
            let town_index = person.town;
            let town = &mut self.towns[town_index];
            let birth_chance = if matches!(town.order, Some((Decree::Families, _))) {
                34
            } else {
                22
            };
            if town.shortage >= 10
                || town.population >= town.capacity
                || roll(rng, 100) >= birth_chance
            {
                continue;
            }
            let generation = 1 + person.generation.max(self.people[partner].generation);
            self.generation = self.generation.max(generation);
            let child = self.people.len();
            self.people[id].next_birth = self.month + 26 + roll(rng, 10);
            for parent in [id, partner] {
                self.people[parent].children += 1;
                self.people[parent].latest_child = Some(child);
            }
            self.people.push(Person {
                town: town_index,
                born: self.month as i32,
                died: None,
                parents: Some([id, partner]),
                partner: None,
                latest_child: None,
                children: 0,
                generation,
                female: roll(rng, 2) == 0,
                starved: false,
                next_birth: 0,
            });
            self.living.push(child);
            town.population += 1;
        }
        (self.living.len() - original_count) as u32
    }

    fn log(&mut self, text: String) {
        if self.chronicle.len() == LOG_LIMIT {
            self.chronicle.pop_front();
        }
        self.chronicle.push_back(Entry {
            month: self.month,
            text,
        });
    }
}

fn roll(rng: &mut Rng, bound: u64) -> u32 {
    rng.next_int(bound)
        .expect("demo sampling bounds are constant and nonzero")
}

fn related(a: usize, b: usize, people: &[Person]) -> bool {
    let parents_a = people[a].parents.unwrap_or([usize::MAX; 2]);
    let parents_b = people[b].parents.unwrap_or([usize::MAX; 2]);
    parents_a.contains(&b)
        || parents_b.contains(&a)
        || (people[a].parents.is_some()
            && people[b].parents.is_some()
            && parents_a.iter().any(|parent| parents_b.contains(parent)))
}
