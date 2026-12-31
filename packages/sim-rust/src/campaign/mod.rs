//! The daily campaign keeps its own rules while sharing the native world's public view.
use super::{
    related, roll, Decree, MarketReport, Person, World, DRY_CLIMATE, MAX_LIVING, MAX_TOWNS,
    TOWN_COUNT, TOWN_NAMES,
};
use crate::calendar::{DAYS_PER_MONTH, DAYS_PER_WEEK, HOURS_PER_DAY};
use crate::rng::RngStreams;
use crate::terrain::{MapRules, Terrain};
use ledger::{pay_wages, transfer, TownEconomy};
use rules::{life, medicine, verbs};
use std::collections::BTreeMap;

mod aftermath;
mod balance;
mod building;
mod cards;
mod careers;
mod charters;
mod childhood;
mod climate;
mod codes;
mod council;
mod credit;
mod customs;
mod daily_bread;
mod damage;
mod diet;
mod diplomacy;
mod discoveries;
mod discovery_view;
mod diseases;
mod districts;
mod drive;
mod ecology;
mod economy;
mod epidemics;
mod era_layer;
mod era_repeal;
mod era_rules;
mod era_set;
mod fame;
mod fire;
mod fish_trade;
mod floods;
mod funerals;
mod goods;
mod govern_ai;
mod hamlets;
mod hands;
mod holdings;
mod husbandry;
mod indexation;
mod intervention;
mod justice;
mod largesse;
mod ledger;
mod length;
mod lineage;
mod migration;
mod minors;
mod mint;
mod moments;
mod necessity;
mod offices;
mod onlooker;
mod people;
mod politics;
mod polity;
mod posito;
mod posts;
mod provision;
mod psyche;
mod rebellion;
mod refuge;
mod relocation;
mod remembrance;
mod rules;
mod rumors;
mod scene;
mod settlement;
mod shipping;
mod spoilage;
mod state;
mod survival;
mod ties;
mod trade;
mod traits;
mod unrest;
mod volcano;
mod weather;
mod wording;
mod wounds;
mod years;
pub use aftermath::AftermathTotals;
pub use balance::{BALANCE_REVISION, LATEST_REVISION};
pub use building::BuildingTotals;
pub use cards::{Card, CardOption, Obligation, Risk, AUDIENCES};
pub use careers::{
    all_track_count, locked_titles, rank_title, track_count, track_name, Job, RANKS,
};
pub use charters::{Charter, CharterTotals};
pub use childhood::Expecting;
pub use climate::{climate_year, ClimatePhase, ClimateYear};
pub use council::{Clout, CouncilTotals, GROUPS, STATUTE_COUNT};
pub use credit::{BankView, Claims, CreditTotals, Lender, Loan, Manner, Purpose, TownCredit};
pub use customs::{Custom, CustomKind, CustomTotals, Table};
pub use damage::{DamageTotals, TownDamage};
pub use diplomacy::{DiplomacyTotals, War};
pub use discoveries::{
    era_ids, era_label, era_reachable, technique_ids, DiscoveryTotals, Effects as DiscoveryEffects,
};
pub use discovery_view::FieldProgress;
pub use diseases::{disease_ids, DiseaseTotals};
pub use ecology::{EcologyTotals, StockState};
pub use economy::{EconomyMonth, HungerDeaths, PriceResponse};
pub use era_layer::EraTotals;
pub use era_rules::{compile as compile_era_rules, FINGERPRINT_BITS as ERA_FINGERPRINT_BITS};
pub use fame::{Fact, Fame, FameKind, FameSaid, FameTotals, Heard, Unit};
pub use husbandry::HusbandryTotals;
pub use provision::{Policy, ProvisionTotals, TownDebt};
pub use refuge::RefugeTotals;
pub use remembrance::{Calamity, DayPart, Held, Keeping, KeptDay, Remembering, RemembranceTotals};
pub use survival::{way_name, way_told, Fend, Odds, Reason, SurvivalTotals, WAYS};
pub use ties::{Acquaintance, Act};
pub use wounds::WoundTotals;
pub use years::{LeaningOption, YearPage, NO_DAYS};

/// Fingerprint of the embedded era bundle, as saves record it.
pub fn era_fingerprint() -> u32 {
    era_rules::embedded().fingerprint
}

/// Whether a save's era fingerprint names a bundle this program can replay (today's or archived).
pub fn era_fingerprint_known(fingerprint: u32) -> bool {
    fingerprint == era_fingerprint() || era_set::set_for(fingerprint).is_some()
}
pub use epidemics::{EpidemicTotals, EpidemicWatch, OutbreakCase};
pub use fire::{FireTotals, FireWatch};
pub use fish_trade::{Buyer, FishDay, FishDeal, FishPlace, FishStep, FishTotals};
pub use floods::{FloodTotals, FloodWatch};
pub use funerals::FuneralTotals;
pub use goods::{
    Absence, BeerTotals, BossTotals, BreadWay, BreadWays, GoodsStep, GoodsTotals, HomeTotals,
    Missing, Order, Owned, Quote, Raising, ShopMatter, ShopTotals, Skill, Style, Thing, Way,
    Workshop, WorkshopKind,
};
pub use hamlets::{Hamlet, HamletTotals};
pub use hands::{Area, HandOrders};
pub use holdings::{
    rent_limits, Ending, Holding, HoldingKind, Mercy, Owing, Owner, Part, Roof, Standing,
};
pub use intervention::RATIONS_COST;
pub use justice::JusticeTotals;
pub use ledger::{FoodReport, Household, TownDeaths};
pub use lineage::{Candidate, LineageRisk, Relation};
pub use migration::MigrationTotals;
pub use minors::{MinorTotals, Reason as TheftReason, Record, Sentence};
pub use mint::MintTotals;
pub use moments::{
    Answers, ChoiceTotals, Concern, MomentKind, Stakes, TableCard, YoungTotals, SURPRISE_LEVEL,
};
pub use onlooker::{FendSeen, Left, PlaySeen, TaleSeen, WeekSeen};
pub(crate) use people::MADE_FRIENDS;
pub use people::{Condition, DeathCause, Life};
pub use polity::{PolityTotals, Seat};
pub use posts::{Holder, Post, PostCandidate, PostTotals};
pub use psyche::{
    Again, Blame, Coping, Crisis, Disposition, Extreme, Feeling, FeelingLine, InnerNews, Load,
    Memory, MemoryLine, Mind, MindPart, MindView, MourningLine, MourningTotals, Told,
};
pub use rebellion::{Rebellion, RebellionTotals};
pub use relocation::Relocation;
pub use rumors::{RumorTotals, Tale};
pub use scene::{Animal, AnimalKind, Casualty, Dwelling, DwellingState, Fall, Hazard, SceneTotals};
pub use settlement::{Work, WorkKind};
pub use shipping::{island_of, sea_travel_days, MerchantTrip, SeaCargo, ISLAND_NAMES};
pub use state::{CampaignOptions, StateTotals};
pub use trade::{MerchantRecord, TradeFlow, TradeTotals};
pub use traits::Trait;
pub use unrest::{UnrestParts, UnrestTotals};
pub use volcano::{VolcanoTotals, VolcanoWatch};
pub use weather::{DroughtProtection, DroughtWatch, WeatherStatus, WellStatus, IRRIGATION_COST};

const DAYS_PER_YEAR: u32 = 12 * DAYS_PER_MONTH;
const MAX_OPTIONS: usize = 13;
/// The hunger from which it is told as an event, and what a day's food takes off it.
const HUNGER_TOLD: u8 = 40;
const HUNGER_FED: u8 = 5;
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
    Choice {
        tick: u32,
        person: usize,
        option: u8,
    },
    Career {
        tick: u32,
        person: usize,
        track: u8,
    },
    Dikes {
        tick: u32,
        town: usize,
    },
    Quarantine {
        tick: u32,
        town: usize,
    },
    Evacuate {
        tick: u32,
        town: usize,
    },
    Firebreak {
        tick: u32,
        town: usize,
    },
    /// The followed life's year (`years.rs`): a leaning in or out, and the year begun.
    Lean {
        tick: u32,
        person: usize,
        leaning: u8,
        on: bool,
    },
    Begin {
        tick: u32,
        person: usize,
    },
    /// A moment answered, `None` by character, and a kind left to character or taken back.
    Answer {
        tick: u32,
        person: usize,
        option: Option<u8>,
    },
    Delegate {
        tick: u32,
        person: usize,
        kind: MomentKind,
        on: bool,
    },
    /// Something the followed life does with someone it knows.
    /// How the followed life finds food, and what it does if left alone.
    Fend {
        tick: u32,
        person: usize,
        choice: Fend,
    },
    Talk {
        tick: u32,
        person: usize,
        peer: usize,
        act: Act,
    },
    /// Someone the followed life is to see often, or no longer.
    See {
        tick: u32,
        person: usize,
        peer: usize,
        on: bool,
    },
    /// Government orders: open the pósito, strike coin, grant a charter.
    Posito {
        tick: u32,
        town: usize,
    },
    Mint {
        tick: u32,
        town: usize,
    },
    Charter {
        tick: u32,
        town: usize,
    },
    /// A town's hands moved towards these shares, and forced labour begun or ended.
    Hands {
        tick: u32,
        town: usize,
        targets: [u32; 5],
    },
    ForceLabour {
        tick: u32,
        town: usize,
        on: bool,
    },
    /// Orders about workshops: open or close one, forbid brewing or allow it.
    Workshop {
        tick: u32,
        town: usize,
        kind: WorkshopKind,
        open: bool,
    },
    BanBrewing {
        tick: u32,
        town: usize,
        on: bool,
    },
    /// The followed household sells something it owns, buys something, sets a rent, or answers a
    /// tenant who owes it.
    Sell {
        tick: u32,
        holding: usize,
        buyer: usize,
    },
    Buy {
        tick: u32,
        holding: usize,
        buyer: usize,
    },
    Rent {
        tick: u32,
        holding: usize,
        rent: u16,
    },
    Arrears {
        tick: u32,
        holding: usize,
        answer: Mercy,
    },
    /// A person put at the head of a post, or a post taken back.
    Name {
        tick: u32,
        town: usize,
        post: Post,
        person: usize,
    },
    Dismiss {
        tick: u32,
        town: usize,
        post: Post,
    },
    Relocate {
        tick: u32,
        resident: usize,
        destination: usize,
    },
    /// Waiting to be born to a mother, and going on after someone small died (`childhood.rs`).
    Expect {
        tick: u32,
        mother: usize,
    },
    CarryOn {
        tick: u32,
        person: usize,
    },
    ExpectNext {
        tick: u32,
        town: usize,
    },
    Follow {
        tick: u32,
        person: usize,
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

/// «de el» and «a el» as they are said, for texts made of pieces.
pub fn contracted(text: &str) -> String {
    text.replace(" de el ", " del ").replace(" a el ", " al ")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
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
    Choice,
    Career,
    Relocation,
    SeaDeparture,
    SeaArrival,
    Levy,
    Crime,
    Justice,
    Rumor,
    Unrest,
    Politics,
    Law,
    War,
    Diplomacy,
    Funeral,
    Flood,
    Epidemic,
    Volcano,
    Fire,
    Rebuild,
    Relief,
    Succession,
    Blight,
    Founding,
    WorkStarted,
    WorkFinished,
    /// A faction event or world modifier from the era rule bundle.
    EraRule,
    /// A town gains or loses a technique (discovery layer).
    Discovery,
    /// The island enters another era (discovery layer).
    Era,
    /// A town's pósito sells or gives out its grain (`posito.rs`).
    Granary,
    /// A crowded town founds a hamlet (`hamlets.rs`).
    Hamlet,
    /// A hamlet becomes a town (`charters.rs`).
    Charter,
    /// A fish stock or a town's woods changed state (`ecology.rs`).
    Ecology,
    /// A ruler strikes coin (`mint.rs`).
    Mint,
    /// A town's tables lose their fish, milk and meat, or get them back (`diet.rs`).
    Diet,
    /// A town's households borrow to buy bread, or a riot burns their debts (`credit.rs`).
    Credit,
    /// A loan came due unpaid (`credit.rs`).
    Default,
    /// A town's bank could not pay its depositors and failed (`credit/bank.rs`).
    BankRun,
    /// What a town makes for sale, and who makes it (`goods.rs`).
    Goods,
    /// Someone's character has changed for all to see (`psyche.rs`).
    Feeling,
    /// A home got its own oven or hand mill: news for those who live there, not for the island.
    Homemade,
    /// A field or a house gets an owner, changes hands or is lost (`holdings.rs`).
    Holding,
    /// Something two people did that mattered to one of them (`ties.rs`). The place of each kind is
    /// in the digest of a save: the next one goes at the end.
    Talk,
    /// Somebody goes out to find food, or came of age that way (`survival.rs`).
    Survival,
    /// Who takes in those with nobody to keep them, and the houses of the towns (`refuge.rs`).
    Refuge,
    /// A town keeps a day of its past (`remembrance.rs`).
    Remembrance,
    /// What happened between somebody and whoever runs the workshop they work or learn in: news for
    /// them, not for the island (`goods/workshops/bosses.rs`).
    Work,
    /// A town takes up another way of selling its fish, or loses it (`fish_trade.rs`).
    Fish,
    /// A table laid every year for whoever is hungry (`customs.rs`).
    Custom,
    /// A town begins to tell of somebody, tells of another or forgets them (`fame.rs`).
    Fame,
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

#[derive(Clone, Debug)]
pub struct Campaign {
    day: u32,
    difficulty: Difficulty,
    map_rules: MapRules,
    terrain: Terrain,
    pub(super) lives: Vec<Life>,
    homes: Vec<Household>,
    rations: Vec<u32>,
    active_homes: Vec<usize>,
    markets: [TownEconomy; MAX_TOWNS],
    practitioners: [u32; MAX_TOWNS],
    knowledge: u32,
    medicine_tier: usize,
    weather_causes: [Option<usize>; MAX_TOWNS],
    weather: weather::Weather,
    decree_causes: [Option<usize>; MAX_TOWNS],
    shortage_causes: [Option<usize>; MAX_TOWNS],
    ration_orders: [Option<RationOrder>; MAX_TOWNS],
    sent_on: [Option<u32>; MAX_TOWNS],
    deaths_by_town: [TownDeaths; MAX_TOWNS],
    last_relocation: [Option<u32>; MAX_TOWNS],
    relocations: u32,
    sea_cargo: Vec<SeaCargo>,
    settlement: settlement::Settlement,
    institution: Option<usize>,
    events: Vec<Event>,
    pub(crate) inputs: Vec<Input>,
    pending: BTreeMap<usize, Pending>,
    obligations: BTreeMap<usize, Obligation>,
    card_cooldown: BTreeMap<usize, u32>,
    standing: BTreeMap<usize, [i8; 2]>,
    strained: std::collections::BTreeSet<usize>,
    careers: bool,
    /// Land ladders on top of the four base careers (`careers.rs`, `careers_land.json`).
    land: bool,
    /// State and Force ladders after the land ones (`offices.rs`, `careers_offices.json`).
    offices: bool,
    /// Bonus of each town's guards and tax collectors, in permille (`offices.rs`).
    office_levels: [[u64; 2]; MAX_TOWNS],
    jobs: BTreeMap<usize, Job>,
    falls: BTreeMap<usize, careers::Fall>,
    trade: bool,
    trade_book: BTreeMap<usize, MerchantRecord>,
    trade_totals: TradeTotals,
    state: bool,
    treasury: [u64; MAX_TOWNS],
    state_totals: StateTotals,
    justice: bool,
    watch: [u64; MAX_TOWNS],
    justice_totals: JusticeTotals,
    rumors: bool,
    tales: Vec<Tale>,
    hearsay: BTreeMap<usize, Vec<rumors::Hearsay>>,
    rumor_totals: RumorTotals,
    unrest_on: bool,
    unrest: [u32; MAX_TOWNS],
    unrest_parts: [unrest::UnrestParts; MAX_TOWNS],
    protesting: [bool; MAX_TOWNS],
    last_unrest: [Option<usize>; MAX_TOWNS],
    /// The protest or riot that opened the current unrest episode's chain (chronicle only);
    /// `last_unrest` keeps the latest unrest event for depositions, risings and wars.
    unrest_episode: [Option<usize>; MAX_TOWNS],
    /// Town slots in use: the founding towns plus those promoted from hamlets. Per-town loops
    /// stop here; the slots after it are empty.
    town_count: usize,
    /// The island of each town in use, and the town each promoted one came from.
    town_island: [usize; MAX_TOWNS],
    town_parent: [Option<usize>; MAX_TOWNS],
    /// Houses, disaster dead and herds as an onlooker sees them (`scene.rs`); no rule reads it.
    scene: scene::Scene,
    /// What the game chose and forgot the same day (`onlooker.rs`); no rule reads it.
    onlooker: onlooker::Onlooker,
    levied: [u64; MAX_TOWNS],
    /// Levies paid after a question (`moments/levy.rs`), felt with next month's.
    late_levy: [u64; MAX_TOWNS],
    relief: [u64; MAX_TOWNS],
    unrest_totals: UnrestTotals,
    riots_month: [u32; MAX_TOWNS],
    /// Riots per town since the start (read-only view for reports).
    riots_by_town: [u32; MAX_TOWNS],
    polity: bool,
    seats: [Option<Seat>; MAX_TOWNS],
    polity_totals: PolityTotals,
    council: bool,
    /// Rulers bring their group's agenda to the council (`council.rs`, `CampaignOptions::politics`).
    politics: bool,
    /// Reading helps health (`letters.json` health; `CampaignOptions::learned_health`).
    learned_health: bool,
    /// Treasury rules (`state.rs`, `CampaignOptions::treasury`).
    treasury_rules: bool,
    /// Municipal granaries (`posito.rs`): the grain each town holds back, and gave out this month.
    posito_on: bool,
    /// Hamlets (`hamlets.rs`): those founded, and the months each town has been crowded.
    hamlets_on: bool,
    price_signal_on: bool,
    hamlets: Vec<Hamlet>,
    /// The last day of the game (`length.rs`).
    end_day: u32,
    crowded_months: [u32; MAX_TOWNS],
    hamlet_totals: HamletTotals,
    /// Building costs (`building.rs`): the households that have paid for a house.
    building_on: bool,
    housed: std::collections::BTreeSet<usize>,
    building_totals: BuildingTotals,
    /// Husbandry (`husbandry.rs`) and wounds (`wounds.rs`).
    husbandry_on: bool,
    husbandry_totals: HusbandryTotals,
    wounds_on: bool,
    wound_totals: WoundTotals,
    posito: [u32; MAX_TOWNS],
    posito_month: [u32; MAX_TOWNS],
    /// Day until which a town's pósito feeds the penniless free, conceded after a riot.
    posito_open: [u32; MAX_TOWNS],
    /// The day the player last ordered each pósito open.
    posito_ordered: [Option<u32>; MAX_TOWNS],
    /// Grain the pósito gave free this month.
    posito_free: [u32; MAX_TOWNS],
    posito_totals: posito::PositoTotals,
    /// Accession largesse (`largesse.rs`): on, and the day until which each town's street pays no levy.
    largesse_on: bool,
    /// Town charters (`charters.rs`): the hamlets that became towns.
    charters_on: bool,
    /// Districts (`districts.rs`).
    districts_on: bool,
    /// Hamlet houses can be left empty too (`scene.rs`).
    empty_hamlets_on: bool,
    /// Indexation (`indexation.rs`): coin per living resident for every 1 000 at the start.
    indexation_on: bool,
    coin_index: u64,
    people_index: u64,
    /// Minting (`mint.rs`): coin not yet issued, what each town struck and when, and the coin
    /// the game started with.
    mint_on: bool,
    mint_vault: u64,
    mint_start: u64,
    minted: [u64; MAX_TOWNS],
    mint_last: [Option<u32>; MAX_TOWNS],
    mint_totals: MintTotals,
    /// Coin each town paid merchants from elsewhere, and its own merchants brought home.
    trade_flow: [trade::TradeFlow; MAX_TOWNS],
    charters: Vec<Charter>,
    /// Living ecology (`ecology.rs`): fish stocks and woods per town, as the town knows them.
    ecology_on: bool,
    fish_stock: [u64; MAX_TOWNS],
    fish_state: [StockState; MAX_TOWNS],
    fish_event: [Option<usize>; MAX_TOWNS],
    forest: [u64; MAX_TOWNS],
    forest_state: [StockState; MAX_TOWNS],
    forest_event: [Option<usize>; MAX_TOWNS],
    ecology_totals: EcologyTotals,
    /// Disease ecology (`diseases.rs`): who is immune to what, each disease's tally, and the day
    /// a flood last struck each town.
    diseases_on: bool,
    immune_to: Vec<std::collections::BTreeSet<usize>>,
    disease_totals: Vec<DiseaseTotals>,
    flooded_on: [Option<u32>; MAX_TOWNS],
    /// Climate cycles (`climate.rs`): on, the world's seed (the cycle is a function of it) and
    /// the last island-wide climate event.
    climate_on: bool,
    world_seed: u32,
    climate_event: Option<usize>,
    /// Diet (`diet.rs`): what each person eats and what it does to them.
    diet: diet::Diet,
    /// Credit and debt (`credit.rs`): the loan book.
    lending: credit::Book,
    /// Decisions made by people (`CampaignOptions::choices`).
    choices_on: bool,
    /// A town's workers shared among areas (`hands.rs`), and who runs each (`posts.rs`).
    hands_on: bool,
    posts_on: bool,
    hands: hands::Hands,
    posts: posts::Holders,
    post_totals: PostTotals,
    /// What homes and towns make (`goods.rs`).
    goods: goods::Goods,
    /// Until when a town is left as the player ordered it, the month's thefts nobody saw, and
    /// whether rulers keep still (tests only).
    player_until: [u32; MAX_TOWNS],
    unseen_thefts: [u32; MAX_TOWNS],
    quiet_rulers: bool,
    /// The year the followed life is in (`years.rs`), `None` without the layer.
    year: Option<Box<years::Year>>,
    /// Decisions waiting, delegated and counted (`moments.rs`).
    moments: moments::Moments,
    /// Necessity (`necessity.rs`): people choose their week by their household's hunger.
    necessity_on: bool,
    /// Wages, work and rents that put the day's bread first (`daily_bread.rs`).
    daily_bread_on: bool,
    /// Drive (`drive.rs`): the purse, not comfort, says what people do.
    drive_on: bool,
    /// Era steps (`discoveries.rs`): no era is skipped.
    era_steps_on: bool,
    /// Lore (`discoveries/lore.rs`): every trade teaches its town.
    lore_on: bool,
    /// Who owns each field and house (`holdings.rs`).
    holdings: holdings::Holdings,
    /// Ties (`ties.rs`): whom people visit, and what the followed life does with whom it knows.
    ties: ties::Ties,
    /// The days towns keep (`remembrance.rs`) and who holds them.
    remembrance: remembrance::Remembrance,
    /// The tables towns lay every year (`customs.rs`).
    customs: customs::Customs,
    /// Who each town tells its children of (`fame.rs`), and who holds it.
    fames: fame::Fames,
    /// Promotions (`careers/promotions.rs`): who gives each seat of a trade, and why.
    promotions: careers::Promotions,
    /// Surprises (`moments.rs`): five more kinds of moment; needs `choices_on`.
    surprises_on: bool,
    /// Which rules of surprises (`moments/rules.rs`), 0 without them.
    surprise_level: u8,
    /// Grain bought from other towns, as rulers see fit (`provision.rs`).
    provision: provision::Provision,
    /// What everyone knows of finding food for themselves (`survival.rs`).
    survival: survival::Survival,
    /// Who takes in those with nobody to keep them (`refuge.rs`).
    refuge: refuge::Refuge,
    /// Whose the catch is, and who sells it to whom (`fish_trade.rs`).
    fish: fish_trade::FishTrade,
    /// Children who break the law, and how it answers (`minors.rs`).
    minors: minors::Minors,
    /// The inner life of every resident (`psyche.rs`).
    psyche: psyche::Psyche,
    /// Childhood (`childhood.rs`): whom the seat waits for, and children who play.
    childhood: childhood::Childhood,
    charter_totals: CharterTotals,
    levy_remit_until: [u32; MAX_TOWNS],
    clouts: [Clout; MAX_TOWNS],
    council_totals: CouncilTotals,
    rebellion_on: bool,
    rebellions: [Option<Rebellion>; MAX_TOWNS],
    seething: [u32; MAX_TOWNS],
    rebellion_totals: RebellionTotals,
    diplomacy_on: bool,
    relations: [[i32; MAX_TOWNS]; MAX_TOWNS],
    pacts: [[bool; MAX_TOWNS]; MAX_TOWNS],
    traffic: [[u32; MAX_TOWNS]; MAX_TOWNS],
    wars: Vec<War>,
    war_ended: [Option<u32>; MAX_TOWNS],
    diplomacy_totals: DiplomacyTotals,
    migration_on: bool,
    crisis: [u32; MAX_TOWNS],
    moved: std::collections::BTreeMap<usize, u32>,
    migration_totals: MigrationTotals,
    funerals_on: bool,
    funerals: Vec<(u32, usize, usize)>,
    repute: std::collections::BTreeMap<usize, i32>,
    funeral_totals: FuneralTotals,
    floods_on: bool,
    floods: Vec<floods::Flood>,
    silt: [u32; MAX_TOWNS],
    flood_totals: FloodTotals,
    spoilage_on: bool,
    economy_on: bool,
    traits_on: bool,
    codes_on: bool,
    lessons: [[u32; 4]; MAX_TOWNS],
    flood_seen: [usize; MAX_TOWNS],
    trait_ids: [usize; MAX_TOWNS],
    war_lost: [u32; MAX_TOWNS],
    flood_hits: [Vec<u32>; MAX_TOWNS],
    hunger_seen: [u32; MAX_TOWNS],
    followed: Option<usize>,
    economy: Vec<EconomyMonth>,
    hunger_split: HungerDeaths,
    spoiled: [u64; MAX_TOWNS],
    epidemics_on: bool,
    outbreaks: Vec<epidemics::Outbreak>,
    immune: std::collections::BTreeSet<usize>,
    epidemic_totals: EpidemicTotals,
    volcano_on: bool,
    eruptions: Vec<volcano::Eruption>,
    soil: [i32; MAX_TOWNS],
    fertile_day: [u32; MAX_TOWNS],
    volcano_totals: VolcanoTotals,
    fire_on: bool,
    blazes: Vec<fire::Blaze>,
    safe_until: [u32; MAX_TOWNS],
    fire_totals: FireTotals,
    damage_on: bool,
    damage: [TownDamage; MAX_TOWNS],
    damage_totals: DamageTotals,
    aftermath_on: bool,
    grievance: [u32; MAX_TOWNS],
    credit: [i64; MAX_TOWNS],
    disaster_cause: [Option<usize>; MAX_TOWNS],
    fresh_disaster: [bool; MAX_TOWNS],
    aftermath_totals: AftermathTotals,
    /// The era-rules layer, `None` when it is off.
    era: Option<Box<era_layer::EraState>>,
    /// The discovery layer, `None` when it is off.
    discovery: Option<Box<discoveries::DiscoveryState>>,
    /// Balance revision the game is played under (`balance.rs`).
    revision: u8,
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
            practitioners: [0; MAX_TOWNS],
            knowledge: 0,
            medicine_tier: 0,
            weather_causes: [None; MAX_TOWNS],
            weather,
            decree_causes: [None; MAX_TOWNS],
            shortage_causes: [None; MAX_TOWNS],
            ration_orders: [None; MAX_TOWNS],
            sent_on: [None; MAX_TOWNS],
            deaths_by_town: [TownDeaths::default(); MAX_TOWNS],
            last_relocation: [None; MAX_TOWNS],
            relocations: 0,
            sea_cargo: Vec::new(),
            settlement: settlement::Settlement::default(),
            institution: None,
            events: Vec::new(),
            inputs: Vec::new(),
            pending: BTreeMap::new(),
            obligations: BTreeMap::new(),
            card_cooldown: BTreeMap::new(),
            standing: BTreeMap::new(),
            strained: Default::default(),
            careers: false,
            land: false,
            offices: false,
            office_levels: [[0; 2]; MAX_TOWNS],
            jobs: BTreeMap::new(),
            falls: BTreeMap::new(),
            trade: false,
            trade_book: BTreeMap::new(),
            trade_totals: TradeTotals::default(),
            state: false,
            treasury: [0; MAX_TOWNS],
            state_totals: StateTotals::default(),
            justice: false,
            watch: [0; MAX_TOWNS],
            justice_totals: JusticeTotals::default(),
            rumors: false,
            tales: Vec::new(),
            hearsay: BTreeMap::new(),
            rumor_totals: RumorTotals::default(),
            unrest_on: false,
            unrest: [0; MAX_TOWNS],
            unrest_parts: [unrest::UnrestParts::default(); MAX_TOWNS],
            protesting: [false; MAX_TOWNS],
            last_unrest: [None; MAX_TOWNS],
            unrest_episode: [None; MAX_TOWNS],
            town_count: TOWN_COUNT,
            town_island: shipping::founding_islands(),
            town_parent: [None; MAX_TOWNS],
            scene: scene::Scene::default(),
            onlooker: onlooker::Onlooker::default(),
            levied: [0; MAX_TOWNS],
            late_levy: [0; MAX_TOWNS],
            relief: [0; MAX_TOWNS],
            unrest_totals: UnrestTotals::default(),
            riots_month: [0; MAX_TOWNS],
            riots_by_town: [0; MAX_TOWNS],
            polity: false,
            council: false,
            politics: false,
            learned_health: false,
            treasury_rules: false,
            posito_on: false,
            hamlets_on: false,
            price_signal_on: false,
            hamlets: Vec::new(),
            end_day: length::CLASSIC_END_DAY,
            crowded_months: [0; MAX_TOWNS],
            hamlet_totals: HamletTotals::default(),
            building_on: false,
            housed: std::collections::BTreeSet::new(),
            building_totals: BuildingTotals::default(),
            husbandry_on: false,
            husbandry_totals: HusbandryTotals::default(),
            wounds_on: false,
            wound_totals: WoundTotals::default(),
            posito: [0; MAX_TOWNS],
            posito_month: [0; MAX_TOWNS],
            posito_open: [0; MAX_TOWNS],
            posito_ordered: [None; MAX_TOWNS],
            posito_free: [0; MAX_TOWNS],
            posito_totals: posito::PositoTotals::default(),
            largesse_on: false,
            charters_on: false,
            districts_on: false,
            empty_hamlets_on: false,
            indexation_on: false,
            coin_index: 1_000,
            people_index: 1_000,
            mint_on: false,
            mint_vault: 0,
            mint_start: 0,
            minted: [0; MAX_TOWNS],
            mint_last: [None; MAX_TOWNS],
            mint_totals: MintTotals::default(),
            trade_flow: [trade::TradeFlow::default(); MAX_TOWNS],
            charters: Vec::new(),
            ecology_on: false,
            fish_stock: [0; MAX_TOWNS],
            fish_state: [StockState::Unseen; MAX_TOWNS],
            fish_event: [None; MAX_TOWNS],
            forest: [0; MAX_TOWNS],
            forest_state: [StockState::Unseen; MAX_TOWNS],
            forest_event: [None; MAX_TOWNS],
            ecology_totals: EcologyTotals::default(),
            diseases_on: false,
            immune_to: Vec::new(),
            disease_totals: Vec::new(),
            flooded_on: [None; MAX_TOWNS],
            climate_on: false,
            world_seed: world.seed,
            climate_event: None,
            diet: diet::Diet::default(),
            lending: credit::Book::default(),
            choices_on: false,
            hands_on: false,
            posts_on: false,
            hands: hands::Hands::default(),
            posts: Default::default(),
            post_totals: PostTotals::default(),
            goods: goods::Goods::default(),
            player_until: [0; MAX_TOWNS],
            unseen_thefts: [0; MAX_TOWNS],
            quiet_rulers: false,
            year: None,
            moments: moments::Moments::default(),
            necessity_on: false,
            daily_bread_on: false,
            drive_on: false,
            era_steps_on: false,
            lore_on: false,
            holdings: holdings::Holdings::default(),
            ties: ties::Ties::default(),
            remembrance: remembrance::Remembrance::default(),
            customs: customs::Customs::default(),
            fames: fame::Fames::default(),
            promotions: careers::Promotions::default(),
            surprises_on: false,
            surprise_level: 0,
            provision: provision::Provision::default(),
            survival: survival::Survival::default(),
            refuge: refuge::Refuge::default(),
            fish: fish_trade::FishTrade::default(),
            minors: minors::Minors::default(),
            psyche: psyche::Psyche::default(),
            childhood: childhood::Childhood::default(),
            charter_totals: CharterTotals::default(),
            levy_remit_until: [0; MAX_TOWNS],
            seats: [None; MAX_TOWNS],
            polity_totals: PolityTotals::default(),
            clouts: [Clout::default(); MAX_TOWNS],
            council_totals: CouncilTotals::default(),
            rebellion_on: false,
            rebellions: [None; MAX_TOWNS],
            seething: [0; MAX_TOWNS],
            rebellion_totals: RebellionTotals::default(),
            diplomacy_on: false,
            relations: [[0; MAX_TOWNS]; MAX_TOWNS],
            pacts: [[false; MAX_TOWNS]; MAX_TOWNS],
            traffic: [[0; MAX_TOWNS]; MAX_TOWNS],
            wars: Vec::new(),
            war_ended: [None; MAX_TOWNS],
            diplomacy_totals: DiplomacyTotals::default(),
            migration_on: false,
            crisis: [0; MAX_TOWNS],
            moved: std::collections::BTreeMap::new(),
            migration_totals: MigrationTotals::default(),
            funerals_on: false,
            funerals: Vec::new(),
            repute: std::collections::BTreeMap::new(),
            funeral_totals: FuneralTotals::default(),
            floods_on: false,
            floods: Vec::new(),
            silt: [0; MAX_TOWNS],
            flood_totals: FloodTotals::default(),
            spoilage_on: false,
            economy_on: false,
            traits_on: false,
            codes_on: false,
            lessons: [[0; 4]; MAX_TOWNS],
            flood_seen: [0; MAX_TOWNS],
            trait_ids: [0; MAX_TOWNS],
            war_lost: [0; MAX_TOWNS],
            flood_hits: Default::default(),
            hunger_seen: [0; MAX_TOWNS],
            followed: None,
            economy: Vec::new(),
            hunger_split: HungerDeaths::default(),
            spoiled: [0; MAX_TOWNS],
            epidemics_on: false,
            outbreaks: Vec::new(),
            immune: std::collections::BTreeSet::new(),
            epidemic_totals: EpidemicTotals::default(),
            volcano_on: false,
            eruptions: Vec::new(),
            soil: [0; MAX_TOWNS],
            fertile_day: [0; MAX_TOWNS],
            volcano_totals: VolcanoTotals::default(),
            fire_on: false,
            blazes: Vec::new(),
            safe_until: [0; MAX_TOWNS],
            fire_totals: FireTotals::default(),
            damage_on: false,
            damage: [TownDamage::default(); MAX_TOWNS],
            damage_totals: DamageTotals::default(),
            aftermath_on: false,
            grievance: [0; MAX_TOWNS],
            credit: [0; MAX_TOWNS],
            disaster_cause: [None; MAX_TOWNS],
            fresh_disaster: [false; MAX_TOWNS],
            aftermath_totals: AftermathTotals::default(),
            era: None,
            discovery: None,
            revision: BALANCE_REVISION,
        };
        let mut rng = RngStreams::new(world.seed.into()).expect("campaign seed");
        let rng = rng.stream("campaign.founders").expect("founder stream");
        let mut town_home: [Option<usize>; MAX_TOWNS] = [None; MAX_TOWNS];
        for (id, person) in world.people.iter().enumerate() {
            let town = person.town;
            let home = match town_home[town] {
                Some(home) if campaign.homes[home].members.len() < 4 => home,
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
        campaign.scene_found(world);
        campaign.building_found();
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

    /// Whether years and crossroads are decided by people (`CampaignOptions::choices`).
    pub fn choices_enabled(&self) -> bool {
        self.choices_on
    }

    pub fn hands_enabled(&self) -> bool {
        self.hands_on
    }

    pub fn posts_enabled(&self) -> bool {
        self.posts_on
    }

    /// Town slots in use (see `MAX_TOWNS`).
    pub fn town_count(&self) -> usize {
        self.town_count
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
            + self.hamlet_harvest(town)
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
            + self.treasury.iter().sum::<u64>()
            + self.mint_vault
            + self.bank_coin()
            + self.shop_coins()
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
        if due > self.end_day {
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
        self.psyche_dawn(world);
        self.day += 1;
        self.settle_moments(world);
        self.update_weather(world);
        self.daily_floods(world);
        self.daily_epidemics(world);
        self.daily_volcano(world);
        self.daily_fire(world);
        self.daily_blight(world);
        self.unload_ships(world);
        self.merchant_voyages(world);
        self.provision_day(world);
        self.make_decisions(world);
        self.finish_works();
        self.daily_making(world);
        self.survival_day(world);
        self.feed(world);
        self.settle_debts(world);
        self.daily_funerals(world);
        let mut offences = self.weekly_crime(world);
        offences.extend(self.weekly_young_thefts(world));
        self.weekly_rumors(world, offences);
        if self.day.is_multiple_of(DAYS_PER_WEEK) {
            let band = self.price_band(world.founders());
            let band = self.indexed_band(band);
            let reference_days = self.price_reference_days();
            for (i, market) in self.markets.iter_mut().enumerate().take(self.town_count) {
                market.quote(
                    world.towns[i].population,
                    world.month,
                    self.difficulty,
                    band,
                    reference_days,
                );
            }
        }
        if self.day.is_multiple_of(DAYS_PER_WEEK) {
            self.weekly_rebuild(world);
            self.weekly_beer(world);
        }
        self.health(world);
        self.psyche_partings(world);
        world.month = self.day / DAYS_PER_MONTH;
        if self.day.is_multiple_of(DAYS_PER_MONTH) {
            self.monthly_credit(world);
            self.repay_towns(world);
            self.monthly_mint(world);
            self.update_coin_index(world);
            self.monthly_state(world);
            self.monthly_unrest(world);
            self.monthly_polity(world);
            self.monthly_council(world);
            self.monthly_rulers(world);
            self.monthly_rebellion(world);
            self.monthly_diplomacy(world);
            self.monthly_migration(world);
            self.monthly_hamlets(world);
            self.monthly_charters(world);
            self.monthly_aftermath(world);
            self.monthly_era_rules(world);
            self.monthly_spoilage();
            self.monthly_posito(world);
            self.monthly_ecology(world);
            self.monthly_posts(world);
            self.monthly_hands(world);
            self.monthly_rents(world);
            self.monthly_diet(world);
            self.families(world);
            self.guardians(world, None);
            self.grown_alone(world);
            self.monthly_goods(world);
            self.monthly_careers(world);
            self.close_spells(world);
            self.begin_customs(world);
            self.close_month(world);
            self.record_economy(world);
            for market in &mut self.markets {
                market.start_month();
            }
        }
        self.end_posts(world);
        self.refresh_markets(world);
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            self.medicine(world);
            self.yearly_discoveries(world);
        }
        self.scene_day(world);
        let thought = self.thought_before_tables(world);
        self.lay_tables(world);
        self.psyche_fed(thought);
        self.keep_days(world);
        self.tell_fames(world);
        self.watch_cradle(world);
        self.turn_year(world);
        self.daily_visits(world);
        self.property_evening(world);
        self.customs_evening(world);
        self.shop_evening(world);
        self.monthly_pleas(world);
        self.monthly_leavings(world);
        self.young_evening(world);
        self.close_records(world);
        self.psyche_evening(world);
    }

    fn refresh_markets(&self, world: &mut World) {
        let mut balances = [0; MAX_TOWNS];
        for &id in &self.active_homes {
            let home = &self.homes[id];
            balances[home.town] += home.coins;
        }
        for (i, town) in world.towns.iter_mut().enumerate().take(self.town_count) {
            let market = &self.markets[i];
            town.grain = market.grain;
            town.market.sync(balances[i], market.firm, market.price);
        }
    }

    fn close_month(&mut self, world: &mut World) {
        let mut changes = Vec::new();
        let mut famine = false;
        for (i, town) in world.towns.iter_mut().enumerate().take(self.town_count) {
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
        let kept: [u64; MAX_TOWNS] =
            std::array::from_fn(|town| self.kept_from_wages(world.towns[town].population));
        let mut workers = [0; MAX_TOWNS];
        let mut pay_workers = [0; MAX_TOWNS];
        let mut at_work = [0; MAX_TOWNS];
        let elsewhere = self.elsewhere_today();
        let mut pay = Vec::with_capacity(world.living.len());
        self.rations.resize(self.lives.len(), 0);
        self.diet.morning(self.lives.len());
        let wages = self.wages_permille();
        for &id in &world.living {
            let person = &world.people[id];
            let life = &self.lives[id];
            let age = person.age(world.month);
            let stage = &rules::life().stages[rules::life().stage(age)];
            let works = life.activity.works() || life.practitioner;
            // Somebody making a thing, or in a workshop, is paid for that.
            let weight = if works && !elsewhere.get(id).is_some_and(|&away| away) {
                at_work[person.town] += 1;
                stage.work_permille
            } else {
                0
            };
            workers[person.town] += weight;
            // Rank moves a worker's share of the wage pool, never the pool or the harvest.
            // So does the body a childhood left (diet rules).
            let share = self.diet.strength(id, age, weight * wages[id] / 1_000);
            // And so does the ground they work (property rules).
            let share = if self.holdings.on && share > 0 {
                share * self.land_weight(id) / 1_000
            } else {
                share
            };
            pay_workers[person.town] += share;
            pay.push(share);
            self.rations[id] = (stage.ration_permille / 100).max(1);
        }
        let mut pays = [0; MAX_TOWNS];
        let mut fish_left = [0; MAX_TOWNS];
        let irrigation: [bool; MAX_TOWNS] = std::array::from_fn(|town| self.irrigated_today(town));
        let fertility: [u32; MAX_TOWNS] = std::array::from_fn(|town| self.grain_percent(town));
        let drought_yield: [u32; MAX_TOWNS] =
            std::array::from_fn(|town| self.drought_decree_yield(town));
        let reserved = self.grain_in_transit();
        let cuts: Vec<u32> = (0..self.town_count)
            .map(|i| {
                let damage = self.harvest_cut(i, world.towns[i].population);
                let blight = self.blight_cut(world.seed(), i);
                (100 - (100 - damage) * (100 - blight) / 100).min(95)
            })
            .collect();
        let mut lost_harvest = 0u64;
        let (land_harvest, land_catch) = self.land_food(world);
        let trait_mult: [u64; MAX_TOWNS] = std::array::from_fn(|i| {
            self.era_harvest(i, self.trait_harvest(i, 1_000)) * land_harvest[i] / 1_000
        });
        let caps: [u32; MAX_TOWNS] = std::array::from_fn(|i| self.granary_cap(&world.towns[i]));
        let crew = if self.crew_busy() {
            self.crew_percent()
        } else {
            0
        };
        let fishery = self.finished_work_bonus(WorkKind::Fishery);
        let field_hands: [u64; MAX_TOWNS] = std::array::from_fn(|town| self.field_permille(town));
        let sea_hands: [u64; MAX_TOWNS] =
            std::array::from_fn(|town| self.worked(town, Area::Sea, 1_000));
        let fish_rule: [(u32, u64); MAX_TOWNS] = std::array::from_fn(|town| self.fish_rule(town));
        for (i, market) in self.markets.iter_mut().enumerate().take(self.town_count) {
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
                fishing_grounds += fishery;
                (workers[i] - workers[i] * crew / 100, 100 + fishery)
            } else {
                (workers[i], 100)
            };
            let fishing_workers = available * (fishing_grounds / 45).min(15) / 100;
            // With the ecology rules the cap follows effort and the catch how thick the fish are.
            let (effort_cap, thick) = fish_rule[i];
            // The hands at sea catch; the fields still count without those the grounds call for.
            let at_sea = (u64::from(fishing_workers) * sea_hands[i] / 1_000) as u32;
            fish_left[i] =
                (at_sea / 32).min(fishing_grounds / 2 * effort_cap / 100) * catch_percent / 100;
            fish_left[i] = (u64::from(fish_left[i]) * land_catch[i] / 1_000 * thick / 1_000) as u32;
            market.daily.fish_caught = fish_left[i];
            let potential = u64::from(available - fishing_workers)
                * multiplier
                * season
                * u64::from(fertility[i]);
            let potential = if self.economy_on {
                potential * economy::rules().harvest_permille / 1_000
            } else {
                potential
            };
            let potential = potential * trait_mult[i] / 1_000 * field_hands[i] / 1_000;
            let cut = cuts[i];
            let potential = potential * u64::from(100 - cut) / 100;
            let room = caps[i].saturating_sub(market.grain + reserved[i]);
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
            if cut > 0 {
                lost_harvest += u64::from(stored) * u64::from(cut) / u64::from(100 - cut);
            }
            market.daily.harvest = stored;
            market.month.produced += stored;
            market.grain += stored;
            if workers[i] > 0 {
                pays[i] = (market.firm / 3).saturating_sub(kept[i]);
            }
        }
        self.fish_landed(&fish_left);
        self.note_harvest_lost(lost_harvest);
        let mut paid = [0; MAX_TOWNS];
        let mut paid_weight = [0; MAX_TOWNS];
        for (&id, weight) in world.living.iter().zip(pay) {
            let j = world.people[id].town;
            if weight > 0 {
                paid_weight[j] += weight;
                let total = pays[j] * u64::from(paid_weight[j]) / u64::from(pay_workers[j]);
                pay_wages(
                    self.lives[id].household,
                    j,
                    total - paid[j],
                    &mut self.homes,
                    &mut self.markets,
                );
                let mut wage = total - paid[j];
                if self.holdings.on {
                    wage = self.pay_owners(id, wage);
                }
                self.credit_earned(self.lives[id].household, wage);
                paid[j] = total;
            }
        }
        self.pay_shops(world);
        self.note_day_wages(at_work, &paid);
        self.withhold_wages();
        // With the fish trade the catch of a town with boats is theirs, not everybody's.
        self.fish_morning(world, &mut fish_left);
        let count = self.active_homes.len();
        let mut hunger_events = Vec::new();
        let mut wild = self.wild_today();
        for i in 0..count {
            let index = self.active_homes[(i + self.day as usize) % count];
            if self.credit_enabled() {
                self.borrow_for_bread(index);
            }
            // What the wild gave today, already on the table.
            let mut found = self.seek_food(world, index, &mut wild);
            let just = self.indexed(u64::from(posito::just_price())).max(1);
            let mut home = &mut self.homes[index];
            let market = &mut self.markets[home.town];
            let price = u64::from(market.price);
            let members = home.members.len();
            for j in 0..members {
                let id = home.members[(j + self.day as usize) % members];
                let need = self.rations[id];
                market.daily.demand += need;
                let resident = &mut self.lives[id];
                if found > 0 {
                    found -= 1;
                    market.month.demand += need;
                    resident.received_ration = false;
                    resident.hunger = resident.hunger.saturating_sub(HUNGER_FED);
                    if resident.hunger == 0 {
                        resident.unfed_no_grain = 0;
                        resident.unfed_unaffordable = 0;
                    }
                    market.daily.severe_hunger += u32::from(resident.hunger >= 70);
                    continue;
                }
                // Fish with an owner: the home's own, given away at the landing, or bought.
                let owned = self.fish.on && {
                    // Never dearer than the bread this meal would be: in a dearth the pósito
                    // sells at the just price to whoever cannot pay the market's.
                    let reserve = if self.posito_on {
                        self.posito[home.town].min(market.grain)
                    } else {
                        0
                    };
                    let buys = market.grain - reserve >= need && home.coins >= price;
                    let dear = if reserve >= need && price > just && !buys {
                        just
                    } else {
                        price
                    };
                    let served = self.fish.serve(&mut self.homes, index, need, (price, dear));
                    home = &mut self.homes[index];
                    served
                };
                if owned || fish_left[home.town] >= need {
                    if !owned {
                        fish_left[home.town] -= need;
                        self.fish.shared(home.town, need);
                    }
                    self.diet.ate_fish(id, need);
                    market.daily.fish_served += need;
                    market.month.fish_served += need;
                    resident.received_ration = false;
                    resident.hunger = resident.hunger.saturating_sub(HUNGER_FED);
                    if resident.hunger == 0 {
                        resident.unfed_no_grain = 0;
                        resident.unfed_unaffordable = 0;
                    }
                    market.daily.severe_hunger += u32::from(resident.hunger >= 70);
                    continue;
                }
                // The pósito's reserve is not for sale (zero without the pósito rules).
                let reserve = if self.posito_on {
                    self.posito[home.town].min(market.grain)
                } else {
                    0
                };
                let in_stock = market.grain - reserve >= need;
                let can_buy = in_stock && home.coins >= price;
                let can_receive = in_stock && self.ration_orders[home.town].is_some();
                // Alms: a town with funds pays the ration of a household with no coins.
                let alms = self.state
                    && in_stock
                    && !can_buy
                    && !can_receive
                    && self.treasury[home.town] >= price;
                // In dearth the pósito sells its reserve at the just price to whoever cannot pay
                // the market's.
                let pantry = !(can_buy || can_receive || alms)
                    && reserve >= need
                    && price > just
                    && home.coins >= just;
                // After a riot the council opens it free to the penniless for a month.
                let conceded = !(can_buy || can_receive || alms || pantry)
                    && reserve >= need
                    && self.day < self.posito_open[home.town];
                market.month.demand += need;
                let was_hungry = resident.hunger;
                resident.received_ration = !can_buy && can_receive;
                if pantry || conceded {
                    self.posito[home.town] = reserve - need;
                    self.posito_month[home.town] += need;
                    self.posito_totals.rations += 1;
                    self.posito_totals.served += u64::from(need);
                }
                if conceded {
                    self.posito_free[home.town] += need;
                }
                if can_buy || can_receive || alms || pantry || conceded {
                    if pantry {
                        home.coins -= just;
                        market.firm += just;
                        market.month.sold += need;
                        market.month.paid += just;
                    } else if can_buy {
                        home.coins -= price;
                        market.firm += price;
                        market.month.sold += need;
                        market.month.paid += price;
                    } else if alms {
                        self.treasury[home.town] -= price;
                        self.state_totals.alms += price;
                        self.relief[home.town] += price;
                        market.firm += price;
                        market.month.sold += need;
                        market.month.paid += price;
                    } else {
                        market.month.distributed += need;
                        market.daily.distributed += need;
                    }
                    market.grain -= need;
                    let coins = can_buy.then_some(home.coins);
                    self.diet.ate_bread(id, home.town, need, coins);
                    resident.hunger = resident.hunger.saturating_sub(HUNGER_FED);
                    if resident.hunger == 0 {
                        resident.unfed_no_grain = 0;
                        resident.unfed_unaffordable = 0;
                    }
                } else {
                    if in_stock {
                        market.daily.unaffordable += need;
                        resident.unfed_unaffordable = resident.unfed_unaffordable.saturating_add(1);
                    } else {
                        market.daily.missing_grain += need;
                        resident.unfed_no_grain = resident.unfed_no_grain.saturating_add(1);
                    }
                    let penalty = if self.difficulty == Difficulty::Gentle {
                        3
                    } else {
                        5
                    };
                    resident.hunger = resident.hunger.saturating_add(penalty).min(100);
                    if was_hungry < HUNGER_TOLD && resident.hunger >= HUNGER_TOLD {
                        hunger_events.push((id, home.town, market.grain < need));
                    }
                }
                market.daily.severe_hunger += u32::from(resident.hunger >= 70);
            }
        }
        self.fish_evening(&fish_left);
        for (town, ration_order) in self
            .ration_orders
            .iter_mut()
            .enumerate()
            .take(self.town_count)
        {
            if let Some(order) = ration_order {
                order.distributed += self.markets[town].daily.distributed;
            }
        }
        for town in 0..self.town_count {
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
            for i in 0..self.town_count {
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
        for &(_, town, _) in &hunger_events {
            self.note_hunger(town);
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
            self.note_hungry(id, event);
        }
    }

    fn medicine(&mut self, world: &mut World) {
        let mut candidates: [Vec<usize>; MAX_TOWNS] = Default::default();
        self.practitioners = [0; MAX_TOWNS];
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
        let k = &medicine().knowledge;
        self.knowledge += scholar_int * self.scholar_points(k.per_scholar_points) / 128;
        // Books of physic: with the learned-health rules every adult reader adds to the
        // island's medical knowledge.
        if let Some((readers, health)) =
            discoveries::learned_health(&self.discovery, self.learned_health)
        {
            let adults_reading = world
                .living
                .iter()
                .filter(|&&id| {
                    readers.contains(&id) && (16..65).contains(&world.people[id].age(world.month))
                })
                .count() as u32;
            self.knowledge += adults_reading * health.reader_medicine_permille / 1_000;
        }
        self.knowledge -=
            self.knowledge * self.knowledge_decay_permille(k.decay_permille_per_year) / 1_000;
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
    /// Run this game with another era bundle (a candidate under test). Only before the first
    /// day of a game with the era-rules layer; saves of such a game will not load.
    pub fn use_era_bundle(&mut self, json: &str) -> Result<(), String> {
        self.campaign
            .as_mut()
            .ok_or_else(|| "era bundle: not a campaign".to_string())?
            .use_era_bundle(json)
    }

    pub fn new_campaign(seed: u32, founders: u32, difficulty: Difficulty) -> Self {
        Self::campaign_with_map(seed, founders, difficulty, MapRules::Original)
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

    /// Play this game under an earlier balance revision (to compare rules). Only before the first
    /// day; saves record it and replay with it.
    pub fn use_balance_revision(&mut self, revision: u8) -> Result<(), &'static str> {
        self.campaign
            .as_mut()
            .ok_or("No es una campaña.")?
            .set_balance_revision(revision)
    }

    /// For `replay::restore` only: set what the save header says before the first day.
    pub(crate) fn campaign_mut_for_replay(&mut self) -> Option<&mut Campaign> {
        self.campaign.as_mut()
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
