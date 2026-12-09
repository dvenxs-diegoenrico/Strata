//! The daily campaign keeps its own rules while sharing the native world's public view.
use super::{
    related, roll, Decree, MarketReport, Person, World, DRY_CLIMATE, END_MONTH, MAX_LIVING,
    TOWN_COUNT, TOWN_NAMES,
};
use crate::calendar::{DAYS_PER_MONTH, DAYS_PER_WEEK, HOURS_PER_DAY};
use crate::rng::RngStreams;
use crate::terrain::{MapRules, Terrain};
use ledger::{pay_wages, transfer, TownEconomy};
use rules::{life, medicine, verbs};
use std::collections::BTreeMap;

mod intervention;
mod ledger;
mod people;
mod relocation;
mod rules;
mod settlement;
mod shipping;
mod weather;
pub use intervention::RATIONS_COST;
pub use ledger::{FoodReport, Household, TownDeaths};
pub use people::{Condition, DeathCause, Life};
pub use relocation::Relocation;
pub use settlement::{Work, WorkKind};
pub use shipping::{island_of, sea_travel_days, SeaCargo, ISLAND_NAMES};
pub use weather::{DroughtProtection, DroughtWatch, WeatherStatus, WellStatus, IRRIGATION_COST};

const DAYS_PER_YEAR: u32 = 12 * DAYS_PER_MONTH;
const END_DAY: u32 = END_MONTH * DAYS_PER_MONTH;
const MAX_OPTIONS: usize = 13;
pub(crate) const MAX_INPUTS: usize = 250_000;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Difficulty {
    #[default]
    Gentle,
    Historical,
}

impl Difficulty {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gentle => "Benigna",
            Self::Historical => "Histórica",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Activity {
    Work,
    Thrift,
    Rest,
    Loaf,
    Socialize,
    Help,
    Spend,
    Pray,
    Study,
    Quarrel,
    Play,
    Learn,
    Chore,
}

impl Activity {
    pub const ALL: [Self; MAX_OPTIONS] = [
        Self::Work,
        Self::Thrift,
        Self::Rest,
        Self::Loaf,
        Self::Socialize,
        Self::Help,
        Self::Spend,
        Self::Pray,
        Self::Study,
        Self::Quarrel,
        Self::Play,
        Self::Learn,
        Self::Chore,
    ];

    pub const fn key(self) -> &'static str {
        [
            "work",
            "thrift",
            "rest",
            "loaf",
            "socialize",
            "help",
            "spend",
            "pray",
            "study",
            "quarrel",
            "play",
            "learn",
            "chore",
        ][self as usize]
    }

    pub const fn name(self) -> &'static str {
        [
            "Trabajar la tierra",
            "Trabajar y ahorrar",
            "Descansar",
            "Pasear",
            "Visitar vecinos",
            "Ayudar a un vecino",
            "Comprar comodidades",
            "Rezar",
            "Estudiar",
            "Discutir",
            "Jugar",
            "Aprender",
            "Hacer tareas",
        ][self as usize]
    }

    pub fn works(self) -> bool {
        verbs()[self as usize].works
    }

    pub fn coins_spent(self, balance: u64) -> u64 {
        let verb = &verbs()[self as usize];
        (u128::from(balance) * u128::from(verb.coins_percent) / 100)
            .min(u128::from(balance.saturating_sub(verb.reserve))) as u64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Decision {
    pub tick: u32,
    pub person: usize,
    pub activity: Activity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Input {
    Decree(crate::replay::Order),
    Activity(Decision),
    Grain {
        tick: u32,
        from: usize,
        to: usize,
    },
    Rations {
        tick: u32,
        town: usize,
    },
    Irrigate {
        tick: u32,
        town: usize,
    },
    Relocate {
        tick: u32,
        resident: usize,
        destination: usize,
    },
    Sail {
        tick: u32,
        from: usize,
        to: usize,
    },
    Found {
        tile: usize,
    },
    Build {
        tick: u32,
        tile: usize,
        kind: WorkKind,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Decree,
    Weather,
    Harvest,
    Price,
    Order,
    Decision,
    Shortage,
    Hunger,
    Bond,
    Recovery,
    Illness,
    Marriage,
    Birth,
    Death,
    Medicine,
    GrainTransfer,
    Rations,
    RationsDelivered,
    WeatherWarning,
    Irrigation,
    Relocation,
    SeaDeparture,
    SeaArrival,
    Founding,
    WorkStarted,
    WorkFinished,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: usize,
    pub day: u32,
    pub kind: EventKind,
    pub town: Option<usize>,
    pub actors: Vec<usize>,
    pub cause: Option<usize>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Pending {
    activity: Activity,
    event: usize,
    age_day: u32,
}

#[derive(Debug, Clone, Copy)]
struct RationOrder {
    until: u32,
    distributed: u32,
    event: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct House {
    pub founder_home: usize,
    pub living: u32,
    pub recorded: u32,
    pub wealth: u64,
}

#[derive(Debug)]
pub struct Campaign {
    day: u32,
    difficulty: Difficulty,
    map_rules: MapRules,
    terrain: Terrain,
    pub(super) lives: Vec<Life>,
    homes: Vec<Household>,
    rations: Vec<u32>,
    active_homes: Vec<usize>,
    markets: [TownEconomy; TOWN_COUNT],
    practitioners: [u32; TOWN_COUNT],
    knowledge: u32,
    medicine_tier: usize,
    weather_causes: [Option<usize>; TOWN_COUNT],
    weather: weather::Weather,
    decree_causes: [Option<usize>; TOWN_COUNT],
    shortage_causes: [Option<usize>; TOWN_COUNT],
    ration_orders: [Option<RationOrder>; TOWN_COUNT],
    sent_on: [Option<u32>; TOWN_COUNT],
    deaths_by_town: [TownDeaths; TOWN_COUNT],
    last_relocation: [Option<u32>; TOWN_COUNT],
    relocations: u32,
    sea_cargo: Vec<SeaCargo>,
    settlement: settlement::Settlement,
    institution: Option<usize>,
    events: Vec<Event>,
    pub(crate) inputs: Vec<Input>,
    pending: BTreeMap<usize, Pending>,
}

impl Campaign {
    fn new(world: &World, difficulty: Difficulty, map_rules: MapRules) -> Self {
        let terrain = match map_rules {
            MapRules::Original => Terrain::generate(world.seed.into()),
            MapRules::Archipelago => Terrain::archipelago(world.seed),
            MapRules::Varied => Terrain::world(world.seed),
            MapRules::Watersheds | MapRules::RiverClimate | MapRules::Settlement => {
                Terrain::watersheds(world.seed)
            }
        };
        let weather = weather::Weather::new(world.seed, &terrain);
        let mut campaign = Self {
            day: 0,
            difficulty,
            map_rules,
            terrain,
            lives: Vec::with_capacity(world.people.len()),
            homes: Vec::new(),
            rations: Vec::with_capacity(world.people.len()),
            active_homes: Vec::new(),
            markets: std::array::from_fn(|i| TownEconomy::new(world.towns[i].population)),
            practitioners: [0; TOWN_COUNT],
            knowledge: 0,
            medicine_tier: 0,
            weather_causes: [None; TOWN_COUNT],
            weather,
            decree_causes: [None; TOWN_COUNT],
            shortage_causes: [None; TOWN_COUNT],
            ration_orders: [None; TOWN_COUNT],
            sent_on: [None; TOWN_COUNT],
            deaths_by_town: [TownDeaths::default(); TOWN_COUNT],
            last_relocation: [None; TOWN_COUNT],
            relocations: 0,
            sea_cargo: Vec::new(),
            settlement: settlement::Settlement::default(),
            institution: None,
            events: Vec::new(),
            inputs: Vec::new(),
            pending: BTreeMap::new(),
        };
        let mut rng = RngStreams::new(world.seed.into()).expect("campaign seed");
        let rng = rng.stream("campaign.founders").expect("founder stream");
        let mut town_home = [None; TOWN_COUNT];
        for (id, person) in world.people.iter().enumerate() {
            let town = person.town;
            let home = match town_home[town] {
                Some(home) if campaign.homes[home as usize].members.len() < 4 => home,
                _ => {
                    let home = campaign.new_home(town);
                    town_home[town] = Some(home);
                    home
                }
            };
            campaign.homes[home].coins += 2_000;
            campaign.homes[home].members.push(id);
            campaign
                .lives
                .push(Life::founder(home, id, person.age(0), rng));
        }
        campaign
    }

    fn new_home(&mut self, town: usize) -> usize {
        let id = self.homes.len();
        self.homes.push(Household {
            town,
            coins: 0,
            members: Vec::new(),
        });
        self.active_homes.push(id);
        id
    }

    pub fn day(&self) -> u32 {
        self.day
    }
    pub fn difficulty(&self) -> Difficulty {
        self.difficulty
    }
    pub fn terrain(&self) -> &Terrain {
        &self.terrain
    }
    pub fn uses_archipelago(&self) -> bool {
        self.map_rules != MapRules::Original
    }
    pub(crate) fn map_rules(&self) -> MapRules {
        self.map_rules
    }
    pub fn grain_percent(&self, town: usize) -> u32 {
        let terrain = self
            .terrain
            .towns
            .get(town)
            .map_or(100, |site| match self.map_rules {
                MapRules::Watersheds | MapRules::RiverClimate | MapRules::Settlement => {
                    (88 + site.yields.food / 145).min(112) + self.freshwater_bonus(town)
                }
                MapRules::Original => (80 + site.land_points / 125).clamp(90, 115),
                _ => (96 + site.yields.food / 200).min(115),
            });
        terrain
            + if town == 0 {
                self.finished_work_bonus(WorkKind::Farm)
            } else {
                0
            }
    }
    pub fn freshwater_bonus(&self, town: usize) -> u32 {
        self.terrain.towns.get(town).map_or(0, |site| {
            (100 * site.yields.freshwater_food / site.yields.food.max(500)).min(24)
        })
    }
    pub fn medicine_tier(&self) -> usize {
        self.medicine_tier
    }
    pub fn knowledge(&self) -> u32 {
        self.knowledge
    }
    pub fn practitioners(&self, town: usize) -> u32 {
        self.practitioners[town]
    }
    pub fn life(&self, id: usize) -> Option<&Life> {
        self.lives.get(id)
    }
    pub fn household(&self, id: usize) -> Option<&Household> {
        self.homes.get(id)
    }
    pub fn event(&self, id: usize) -> Option<&Event> {
        self.events.get(id)
    }
    pub fn events(&self) -> impl DoubleEndedIterator<Item = &Event> {
        self.events.iter()
    }
    pub fn decisions(&self) -> impl Iterator<Item = Decision> + '_ {
        self.inputs.iter().filter_map(|input| match input {
            Input::Activity(decision) => Some(*decision),
            _ => None,
        })
    }

    pub fn food_report(&self, town: usize) -> Option<FoodReport> {
        self.markets
            .get(town)
            .filter(|_| self.day > 0)
            .map(|market| market.daily)
    }

    pub fn town_deaths(&self, town: usize) -> TownDeaths {
        self.deaths_by_town.get(town).copied().unwrap_or_default()
    }

    pub fn relocations(&self) -> u32 {
        self.relocations
    }

    pub fn ration_days(&self, town: usize) -> u32 {
        self.ration_orders
            .get(town)
            .and_then(|order| order.map(|rations| rations.until.saturating_sub(self.day)))
            .unwrap_or(0)
    }

    pub fn shipped_today(&self, town: usize) -> bool {
        self.sent_on
            .get(town)
            .is_some_and(|&sent| sent == Some(self.day))
    }

    pub fn activity_due(&self, id: usize) -> Option<(Activity, u32)> {
        self.pending
            .get(&id)
            .map(|pending| (pending.activity, pending.age_day))
    }

    pub fn total_coins(&self) -> u64 {
        self.homes.iter().map(|home| home.coins).sum::<u64>()
            + self.markets.iter().map(|market| market.firm).sum::<u64>()
    }

    pub fn houses(&self, world: &World) -> Vec<House> {
        let mut houses = BTreeMap::new();
        let mut wealth_shares = vec![0; self.homes.len()];
        for &home in &self.active_homes {
            let household = &self.homes[home];
            if !household.members.is_empty() {
                wealth_shares[home] = household.coins / household.members.len() as u64;
            }
        }
        for (id, life) in self.lives.iter().enumerate() {
            let house = houses.entry(life.house).or_insert(House {
                founder_home: life.house,
                living: 0,
                recorded: 0,
                wealth: 0,
            });
            house.recorded += 1;
            if world.person(id).died.is_none() {
                house.wealth += wealth_shares[life.household];
                house.living += 1;
            }
        }
        houses.into_values().collect()
    }

    pub fn options(&self, id: usize, age: u32) -> impl Iterator<Item = Activity> {
        let stage = life().stage(age);
        let valid = id < self.lives.len();
        Activity::ALL
            .into_iter()
            .filter(move |activity| valid && verbs()[*activity as usize].allows(stage))
    }

    fn event_add(
        &mut self,
        kind: EventKind,
        town: Option<usize>,
        actors: &[usize],
        cause: Option<usize>,
        text: String,
    ) -> usize {
        let id = self.events.len();
        self.events.push(Event {
            id,
            day: self.day,
            kind,
            town,
            actors: actors.into(),
            cause,
            text,
        });
        for actor in actors {
            self.lives[*actor].history.push(id);
        }
        id
    }

    pub(super) fn decree(&mut self, town: usize, decree: Decree) {
        self.inputs.push(Input::Decree(crate::replay::Order {
            tick: self.day * HOURS_PER_DAY,
            town,
            decree,
        }));
        self.decree_causes[town] = Some(self.event_add(
            EventKind::Decree,
            Some(town),
            &[],
            None,
            format!("{} en {}.", decree.name(), TOWN_NAMES[town]),
        ));
    }

    pub(super) fn queue(
        &mut self,
        person: usize,
        resident: &Person,
        activity: Activity,
    ) -> Result<(), &'static str> {
        if self.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        if self.pending.contains_key(&person) {
            return Err("Ya hay una decisión pendiente para esta persona.");
        }
        let offset = self.lives[person].offset;
        let days_until =
            1 + (offset + DAYS_PER_WEEK - (self.day + 1) % DAYS_PER_WEEK) % DAYS_PER_WEEK;
        let due = self.day + days_until;
        if due > END_DAY {
            return Err("No queda una actividad semanal antes del final.");
        }
        let age = resident.age(due / DAYS_PER_MONTH);
        if !verbs()[activity as usize].allows(life().stage(age)) {
            return Err("Esta actividad no corresponde a su etapa de vida.");
        }
        let event = self.event_add(
            EventKind::Order,
            Some(resident.town),
            &[person],
            None,
            format!(
                "Elegiste «{}» para {}.",
                activity.name(),
                resident.name(person)
            ),
        );
        self.pending.insert(
            person,
            Pending {
                activity,
                event,
                age_day: due,
            },
        );
        self.inputs.push(Input::Activity(Decision {
            tick: self.day * HOURS_PER_DAY,
            person,
            activity,
        }));
        Ok(())
    }

    pub(super) fn advance(&mut self, world: &mut World) {
        self.day += 1;
        self.update_weather(world);
        self.unload_ships(world);
        self.make_decisions(world);
        self.finish_works();
        self.feed(world);
        if self.day.is_multiple_of(DAYS_PER_WEEK) {
            for (i, market) in self.markets.iter_mut().enumerate() {
                market.quote(world.towns[i].population, world.month, self.difficulty);
            }
        }
        self.health(world);
        world.month = self.day / DAYS_PER_MONTH;
        if self.day.is_multiple_of(DAYS_PER_MONTH) {
            self.families(world);
            self.guardians(world);
            self.close_month(world);
            for market in &mut self.markets {
                market.start_month();
            }
        }
        self.refresh_markets(world);
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            self.medicine(world);
        }
    }

    fn refresh_markets(&self, world: &mut World) {
        let mut balances = [0; TOWN_COUNT];
        for &id in &self.active_homes {
            let home = &self.homes[id];
            balances[home.town] += home.coins;
        }
        for (i, town) in world.towns.iter_mut().enumerate() {
            let market = &self.markets[i];
            town.grain = market.grain;
            town.market.sync(balances[i], market.firm, market.price);
        }
    }

    fn close_month(&mut self, world: &mut World) {
        let mut changes = Vec::new();
        let mut famine = false;
        for (i, town) in world.towns.iter_mut().enumerate() {
            let market = &self.markets[i];
            let orders = town.order.map(|(decree, _)| decree);
            let trade = market.month.trade(market.price);
            let old_shortage = town.shortage;
            let fish = market.month.fish_served;
            town.shortage = 100 * (trade.demand - trade.sold - trade.distributed)
                / (trade.demand + fish).max(1);
            town.last_market = Some(MarketReport {
                month: world.month,
                weather: town.weather,
                order: orders,
                trade,
            });
            let effect = if matches!(orders, Some(Decree::Bless | Decree::Drought)) {
                self.decree_causes[i]
            } else {
                self.weather_causes[i]
            };
            let mut harvest_text = format!(
                "{} almacenó {} unidades de grano con clima al {} %.",
                TOWN_NAMES[i], trade.produced, town.weather
            );
            if fish > 0 {
                harvest_text.push_str(&format!(" La pesca aportó {fish} unidades de alimento."));
            }
            let harvest = self.event_add(EventKind::Harvest, Some(i), &[], effect, harvest_text);
            if trade.price != trade.next_price {
                self.event_add(
                    EventKind::Price,
                    Some(i),
                    &[],
                    Some(harvest),
                    format!(
                        "{} cerró el mes con grano a {} monedas; empezó a {}.",
                        TOWN_NAMES[i], trade.next_price, trade.price
                    ),
                );
            }
            famine |= town.shortage >= 15;
            if town.shortage >= 15 && old_shortage < 15 {
                changes.push(format!(
                    "{} entra en escasez ({} %).",
                    TOWN_NAMES[i], town.shortage
                ));
            }
            if town.order.is_some_and(|(_, until)| until <= world.month) {
                town.order = None;
                self.decree_causes[i] = None;
            }
        }
        world.year_hungry |= famine;
        for text in changes {
            world.log(text);
        }
        if world.month.is_multiple_of(12) {
            if world.year_hungry {
                world.famine_streak = 0;
            } else {
                world.famine_streak += 1;
            }
            world.famine_best = world.famine_best.max(world.famine_streak);
            world.year_hungry = false;
            world.log(format!(
                "Censo: {} habitantes y {} generaciones.",
                world.population(),
                world.generation
            ));
            if world.month.is_multiple_of(36) {
                world.providence = (world.providence + 1).min(9);
            }
        }
    }

    fn feed(&mut self, world: &mut World) {
        let mut workers = [0; TOWN_COUNT];
        let mut work = Vec::with_capacity(world.living.len());
        self.rations.resize(self.lives.len(), 0);
        for &id in &world.living {
            let person = &world.people[id];
            let life = &self.lives[id];
            let age = person.age(world.month);
            let stage = &rules::life().stages[rules::life().stage(age)];
            let weight = if life.activity.works() || life.practitioner {
                stage.work_permille
            } else {
                0
            };
            workers[person.town] += weight;
            work.push(weight);
            self.rations[id] = (stage.ration_permille / 100).max(1);
        }
        let mut pays = [0; TOWN_COUNT];
        let mut fish_left = [0; TOWN_COUNT];
        let irrigation: [bool; TOWN_COUNT] = std::array::from_fn(|town| self.irrigated_today(town));
        let fertility: [u32; TOWN_COUNT] = std::array::from_fn(|town| self.grain_percent(town));
        let drought_yield: [u32; TOWN_COUNT] =
            std::array::from_fn(|town| self.drought_decree_yield(town));
        let reserved = self.grain_in_transit();
        let crew = if self.crew_busy() {
            self.crew_percent()
        } else {
            0
        };
        let fishery = self.finished_work_bonus(WorkKind::Fishery);
        for (i, market) in self.markets.iter_mut().enumerate() {
            market.daily = FoodReport::default();
            let town = &world.towns[i];
            // Villages store cereals in tenth-rations so ages can have different portions.
            let season =
                [81, 82, 89, 103, 119, 131, 150, 157, 123, 88, 74, 70][(world.month % 12) as usize];
            let order = town.order.map(|(decree, _)| decree);
            let decree = match order {
                Some(Decree::Bless) => 145,
                Some(Decree::Drought) => drought_yield[i],
                _ => 100,
            };
            let multiplier = if self.difficulty == Difficulty::Gentle {
                34
            } else {
                25
            };
            let mut fishing_grounds = self.terrain.towns.get(i).map_or(0, |site| site.yields.fish);
            let (available, catch_percent) = if i == 0 {
                // A fishery can work water just beyond the territory boundary.
                fishing_grounds += fishery;
                (workers[i] - workers[i] * crew / 100, 100 + fishery)
            } else {
                (workers[i], 100)
            };
            let fishing_workers = available * (fishing_grounds / 45).min(15) / 100;
            fish_left[i] = (fishing_workers / 32).min(fishing_grounds / 2) * catch_percent / 100;
            market.daily.fish_caught = fish_left[i];
            let potential = u64::from(available - fishing_workers)
                * multiplier
                * season
                * u64::from(fertility[i]);
            let room = (town.capacity * 2_800).saturating_sub(market.grain + reserved[i]);
            let store = |weather, decree| {
                ((potential * u64::from(weather) * u64::from(decree) / 100_000_000_000) as u32)
                    .min(room)
            };
            let normal = store(town.weather, decree);
            let mut stored = normal;
            if town.drought() {
                if irrigation[i] {
                    stored = if order == Some(Decree::Drought) {
                        store(town.weather, (decree + 20).min(100))
                    } else {
                        store((town.weather + 20).min(100), decree)
                    };
                    market.daily.irrigation_gain = stored.saturating_sub(normal);
                }
                let reference_climate = if town.weather < DRY_CLIMATE {
                    100
                } else {
                    town.weather
                };
                let reference_decree = if order == Some(Decree::Drought) {
                    100
                } else {
                    decree
                };
                market.daily.drought_loss =
                    store(reference_climate, reference_decree).saturating_sub(stored);
            }
            market.daily.harvest = stored;
            market.month.produced += stored;
            market.grain += stored;
            if workers[i] > 0 {
                pays[i] = (market.firm / 3).saturating_sub(1_000);
            }
        }
        let mut paid = [0; TOWN_COUNT];
        let mut paid_weight = [0; TOWN_COUNT];
        for (&id, weight) in world.living.iter().zip(work) {
            let j = world.people[id].town;
            if weight > 0 {
                paid_weight[j] += weight;
                let total = pays[j] * u64::from(paid_weight[j]) / u64::from(workers[j]);
                pay_wages(
                    self.lives[id].household,
                    j,
                    total - paid[j],
                    &mut self.homes,
                    &mut self.markets,
                );
                paid[j] = total;
            }
        }
        let count = self.active_homes.len();
        let mut hunger_events = Vec::new();
        for i in 0..count {
            let index = self.active_homes[(i + self.day as usize) % count];
            let home = &mut self.homes[index];
            let market = &mut self.markets[home.town];
            let price = u64::from(market.price);
            let members = home.members.len();
            for j in 0..members {
                let id = home.members[(j + self.day as usize) % members];
                let need = self.rations[id];
                market.daily.demand += need;
                let resident = &mut self.lives[id];
                if fish_left[home.town] >= need {
                    fish_left[home.town] -= need;
                    market.daily.fish_served += need;
                    market.month.fish_served += need;
                    resident.received_ration = false;
                    resident.hunger = resident.hunger.saturating_sub(5);
                    market.daily.severe_hunger += u32::from(resident.hunger >= 70);
                    continue;
                }
                let in_stock = market.grain >= need;
                let can_buy = in_stock && home.coins >= price;
                let can_receive = in_stock && self.ration_orders[home.town].is_some();
                market.month.demand += need;
                let was_hungry = resident.hunger;
                resident.received_ration = !can_buy && can_receive;
                if can_buy || can_receive {
                    if can_buy {
                        home.coins -= price;
                        market.firm += price;
                        market.month.sold += need;
                        market.month.paid += price;
                    } else {
                        market.month.distributed += need;
                        market.daily.distributed += need;
                    }
                    market.grain -= need;
                    resident.hunger = resident.hunger.saturating_sub(5);
                } else {
                    if in_stock {
                        market.daily.unaffordable += need;
                    } else {
                        market.daily.missing_grain += need;
                    }
                    let penalty = if self.difficulty == Difficulty::Gentle {
                        3
                    } else {
                        5
                    };
                    resident.hunger = resident.hunger.saturating_add(penalty).min(100);
                    if was_hungry < 40 && resident.hunger >= 40 {
                        hunger_events.push((id, home.town, market.grain < need));
                    }
                }
                market.daily.severe_hunger += u32::from(resident.hunger >= 70);
            }
        }
        for (town, ration_order) in self.ration_orders.iter_mut().enumerate() {
            if let Some(order) = ration_order {
                order.distributed += self.markets[town].daily.distributed;
            }
        }
        for town in 0..TOWN_COUNT {
            if let Some(order) = self.ration_orders[town].filter(|order| self.day == order.until) {
                self.ration_orders[town] = None;
                let text = format!(
                    "{} cerró el reparto con {} unidades de grano entregadas.",
                    TOWN_NAMES[town], order.distributed,
                );
                self.event_add(
                    EventKind::RationsDelivered,
                    Some(town),
                    &[],
                    Some(order.event),
                    text.clone(),
                );
                world.log(text);
            }
        }
        if self.day.is_multiple_of(DAYS_PER_WEEK) || !hunger_events.is_empty() {
            for i in 0..TOWN_COUNT {
                let daily = self.markets[i].daily;
                let shortage = daily.demand - daily.covered();
                if daily.shortage_percent() >= 10 {
                    if self.shortage_causes[i].is_none() {
                        let drought = world.towns[i]
                            .order
                            .is_some_and(|(decree, _)| decree == Decree::Drought);
                        let cause = if drought {
                            self.decree_causes[i]
                        } else {
                            self.weather_causes[i]
                        };
                        let event = self.event_add(
                            EventKind::Shortage,
                            Some(i),
                            &[],
                            cause,
                            format!(
                                "{}: {} de {} décimas de ración quedaron sin cubrir.",
                                TOWN_NAMES[i], shortage, daily.demand
                            ),
                        );
                        self.shortage_causes[i] = Some(event);
                    }
                } else {
                    self.shortage_causes[i] = None;
                }
            }
        }
        for (id, town, lack) in hunger_events {
            let reason = if lack {
                "se agotó el grano"
            } else {
                "su hogar no pudo pagar la ración"
            };
            let event = self.event_add(
                EventKind::Hunger,
                Some(town),
                &[id],
                self.shortage_causes[town],
                format!("{} pasó hambre: {reason}.", world.people[id].name(id)),
            );
            self.lives[id].hunger_cause = Some(event);
        }
    }

    fn medicine(&mut self, world: &mut World) {
        let mut candidates = [Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        self.practitioners = [0; TOWN_COUNT];
        let mut scholar_int = 0;
        for &id in &world.living {
            let person = &world.people[id];
            let life = &mut self.lives[id];
            let age = person.age(world.month);
            if life.activity == Activity::Study {
                scholar_int += u32::from(life.genes[0]);
            }
            life.practitioner &= age < 65;
            if life.practitioner {
                self.practitioners[person.town] += 1;
            } else if (16..65).contains(&age)
                && life.genes[0] >= 110
                && matches!(life.activity, Activity::Study | Activity::Help)
            {
                candidates[person.town].push(id);
            }
        }
        self.knowledge += scholar_int * 5 / 128;
        self.knowledge -= self.knowledge * 15 / 1_000;
        let tier = medicine()
            .tiers
            .partition_point(|tier| tier.unlock_knowledge <= self.knowledge)
            - 1;
        if tier != self.medicine_tier {
            self.medicine_tier = tier;
            let text = format!(
                "Medicina T{tier} · {} puntos de conocimiento.",
                self.knowledge
            );
            self.institution = Some(self.event_add(
                EventKind::Medicine,
                None,
                &[],
                self.institution,
                text.clone(),
            ));
            world.log(text);
        }
        for (i, people) in candidates.iter().enumerate() {
            let population = world.towns[i].population;
            let target = (population * 8 / 1_000).max(u32::from(population >= 50));
            for &id in people
                .iter()
                .take(target.saturating_sub(self.practitioners[i]) as usize)
            {
                self.lives[id].practitioner = true;
                self.practitioners[i] += 1;
            }
        }
    }
}

impl World {
    pub fn new_campaign(seed: u32, founders: u32, difficulty: Difficulty) -> Self {
        Self::campaign_with_map(seed, founders, difficulty, MapRules::Settlement)
    }

    pub(crate) fn campaign_with_map(
        seed: u32,
        founders: u32,
        difficulty: Difficulty,
        map_rules: MapRules,
    ) -> Self {
        let mut world = Self::new(seed, founders);
        let campaign = Campaign::new(&world, difficulty, map_rules);
        campaign.refresh_markets(&mut world);
        world.campaign = Some(campaign);
        world
    }

    pub fn campaign(&self) -> Option<&Campaign> {
        self.campaign.as_ref()
    }

    pub fn advance_day(&mut self) {
        if self.finished() {
            return;
        }
        if let Some(mut campaign) = self.campaign.take() {
            campaign.advance(self);
            self.campaign = Some(campaign);
        } else {
            self.advance();
        }
    }

    pub fn decide(&mut self, person: usize, activity: Activity) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        let resident = self.people.get(person).ok_or("Habitante desconocido.")?;
        if resident.died.is_some() {
            return Err("Esta persona ya falleció.");
        }
        self.campaign
            .as_mut()
            .ok_or("Esta partida usa las reglas mensuales.")?
            .queue(person, resident, activity)
    }

    pub fn score(&self) -> u8 {
        u8::from(self.population() >= 500)
            + u8::from(self.generation >= 7)
            + u8::from(self.famine_best >= 25)
            + u8::from(
                self.campaign()
                    .is_some_and(|campaign| campaign.medicine_tier() >= 3),
            )
    }
}
