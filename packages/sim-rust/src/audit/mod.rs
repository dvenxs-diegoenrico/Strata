//! Headless balance audit: runs one seed month by month, samples what the simulation really has
//! and folds many seeds into a report with anomaly flags (`flags.rs`). Pure and single-threaded
//! like the rest of the sim; `bin/strata-audit.rs` adds threads and wall-clock timing.
//!
//! Endings are classified after the run from the thresholds in `data/registries/registries.json`
//! (the sim has no ending trigger yet), over the **last `ENDING_WINDOW_YEARS`** of the run: an
//! ending is how a town stands at the end. Over a whole century nearly every town passes a bad
//! quarter (half of them in the founding famine), so a whole-run test called every seed a civil
//! war. Per town the worst of civil war, deposition, famine, riot cycle, else continuity; a seed
//! takes its worst town. `ending_years` still records when each condition first held in the run.
//! Since 2026-12-25 a famine needs a drought year in which at least 1 % of the town starved (before,
//! any drought year counted, even with nobody hungry), and empty towns are not sampled (a drought
//! over an abandoned town made a famine ending). With the rebellion layer a civil war is a rising
//! under way for at least 3 months; before, three months of mood under a weak ruler was enough, and
//! one short spell in any of five towns marked the whole game.
use crate::campaign::{CampaignOptions, Difficulty, PriceResponse, RANKS, STATUTE_COUNT};
use crate::demo_world::{World, LONG_END_MONTH, MAX_TOWNS};
use crate::hash::Hasher;
use crate::wealth::wealth;
use serde::Serialize;
use std::collections::BTreeMap;

pub mod census;
pub mod flags;
pub mod inner;
pub mod life;

pub const DAYS_PER_MONTH: u32 = 28;
/// The longest game there is (`demo_world::LONG_END_MONTH`). Past 100 years an audit plays long
/// games, which end at year 200; up to 100 it plays the classic ones.
pub const MAX_YEARS: u32 = LONG_END_MONTH / 12;
pub const MEDICINE_TIERS: usize = 7;
pub const ENDINGS: [&str; 5] = [
    "civil_war",
    "deposition",
    "famine",
    "riot_cycle",
    "continuity",
];

// Ending thresholds, copied from the registry's `endings[].params` (see the module comment).
const DEPOSED_BELOW: u32 = 200;
const SEETHING_AT: u32 = 500;
const SEETHING_MONTHS: u32 = 3;
const SEETHING_LEGITIMACY: u32 = 400;
/// With the rebellion layer, a civil war is a rising that fought on for at least this many months.
const FIGHTING_MONTHS: u32 = 3;
const FAMINE_YIELD_BELOW: u32 = 70;
const FAMINE_MONTHS: u32 = 12;
/// A lean year is a famine only if at least this share of the town (per mille) starved in it.
const STARVATION_PERMILLE: u32 = 10;
const RIOT_CYCLES: u32 = 3;
pub const ENDING_WINDOW_YEARS: u32 = 10;

/// Everything measured for one seed. Equal seeds and rules give equal values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SeedAudit {
    pub seed: u32,
    pub revision: u8,
    /// Which map the world was built on: `juego` (the generated settlement map new games use)
    /// or `original` (the fixed map of the Lab and most tests; every baseline before 2026-12-23).
    pub map: &'static str,
    pub months: u32,
    pub population: u32,
    pub population_min: u32,
    pub extinct_year: Option<u32>,
    pub births: u32,
    pub deaths: u32,
    pub hunger_no_grain: u32,
    pub hunger_unaffordable: u32,
    pub medicine_tier: usize,
    /// Year each medicine tier was first known (tier 0 at year 0).
    pub medicine_year: [Option<u32>; MEDICINE_TIERS],
    /// Living people by rank, all tracks together (`[rank - 1]`), at the end.
    pub ranks: [u32; RANKS],
    /// Highest rank anyone held at any month.
    pub top_rank: usize,
    pub median_wealth: u64,
    pub top10_percent: u32,
    pub gini_permille: u32,
    pub treasuries: u64,
    pub riots: u32,
    pub protests: u32,
    pub depositions: u32,
    pub risings: u32,
    pub rebel_wins: u32,
    pub government_wins: u32,
    /// Risings that ended with no side winning.
    pub stalemates: u32,
    pub thefts: u32,
    pub wars: u32,
    pub pacts: u32,
    pub migrants: u32,
    pub floods: u32,
    pub fires: u32,
    pub eruptions: u32,
    pub epidemic_dead: u32,
    pub homes_destroyed: u32,
    /// Credit layer: loans made, defaults, coins still owed at the end, and coins lenders lost
    /// (written off or burned by riots). All zero without the layer.
    pub credit_loans: u32,
    pub credit_defaults: u32,
    pub credit_debt: u64,
    pub credit_lost: u64,
    /// Final option of each statute in each town, `[town][statute]`.
    /// One entry per town in use at the end of the run.
    pub statutes: Vec<[u8; STATUTE_COUNT]>,
    pub votes_passed: u32,
    pub votes_failed: u32,
    /// Lowest and highest monthly grain price over all towns (economy layer only).
    pub price_min: u32,
    pub price_max: u32,
    /// How the price answered droughts, good harvests and empty granaries.
    pub price_response: PriceResponse,
    pub town_endings: Vec<&'static str>,
    /// Per town, the year each ending's condition first held: civil war, deposition, famine, riots.
    pub ending_years: Vec<[Option<u32>; 4]>,
    pub ending: &'static str,
    /// Era laws in force per town (era-rules layer only).
    pub era_laws: Vec<Vec<String>>,
    /// Discovery layer only (empty otherwise): year each era was first reached, in
    /// `campaign::era_ids()` order, and the era at the end.
    pub era_year: Vec<Option<u32>>,
    pub era_final: Option<&'static str>,
    /// Year each technique was first held anywhere, in `campaign::technique_ids()` order.
    pub technique_year: Vec<Option<u32>>,
    pub discoveries_gained: u32,
    pub discoveries_lost: u32,
    /// Adults of the island who read at the end, in permille (0 without the letters ladder).
    pub literacy_permille: u32,
    /// Techniques each town holds at the end.
    pub town_techniques: Vec<Vec<&'static str>>,
    pub events: BTreeMap<String, u32>,
    /// Hash of the final state: people, households, treasuries and every chronicle line.
    pub state_hash: String,
    /// Founding against promoted towns, in games where a town was chartered (`census.rs`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub census: Option<census::Census>,
    /// What people do with their weeks, and what goes on inside them.
    pub inner: inner::Inner,
}

/// One town's month, as the ending watch reads it.
#[derive(Clone, Copy)]
struct Month {
    year: u32,
    unrest: u32,
    legitimacy: Option<u32>,
    weather: u32,
    riots: u32,
    /// Hunger deaths in the town this month.
    starved: u32,
    people: u32,
    /// A rebellion is under way in the town (`None` without the rebellion layer).
    fighting: Option<bool>,
}

#[derive(Default, Clone, Copy)]
struct TownWatch {
    /// Year of the first month each ending's condition held: civil war, deposition, famine, riots.
    first: [Option<u32>; 4],
    deposed: bool,
    seething: u32,
    /// Months a rebellion has been under way.
    fighting: u32,
    civil_war: bool,
    lean: u32,
    famine: bool,
    /// Hunger deaths in the town over the last twelve months, one slot per month.
    starved: [u32; 12],
    /// Riots counted by the sim since this watch began.
    riot_cycles: u32,
}

impl TownWatch {
    fn sample(&mut self, m: Month) {
        let Month {
            year,
            unrest,
            legitimacy,
            weather,
            riots,
            starved,
            people,
            fighting,
        } = m;
        if let Some(l) = legitimacy {
            self.deposed |= l < DEPOSED_BELOW;
            self.seething = if unrest >= SEETHING_AT && l < SEETHING_LEGITIMACY {
                self.seething + 1
            } else {
                0
            };
            // With rebellions simulated, a civil war is fighting that lasts a season; without them,
            // the mood that would start one.
            match fighting {
                Some(at_war) => {
                    self.fighting += u32::from(at_war);
                    self.civil_war |= self.fighting >= FIGHTING_MONTHS;
                }
                None => self.civil_war |= self.seething >= SEETHING_MONTHS,
            }
        }
        self.lean = if weather < FAMINE_YIELD_BELOW {
            self.lean + 1
        } else {
            0
        };
        self.starved.rotate_left(1);
        self.starved[11] = starved;
        // A drought year is a famine when people starve in it, not only when the rain fails.
        let dead: u32 = self.starved.iter().sum();
        self.famine |=
            self.lean >= FAMINE_MONTHS && dead * 1_000 >= STARVATION_PERMILLE * people.max(1);
        self.riot_cycles += riots;
        let held = [
            self.civil_war,
            self.deposed,
            self.famine,
            self.riot_cycles >= RIOT_CYCLES,
        ];
        for (first, held) in self.first.iter_mut().zip(held) {
            if held {
                first.get_or_insert(year);
            }
        }
    }

    fn ending(&self) -> &'static str {
        if self.civil_war {
            "civil_war"
        } else if self.deposed {
            "deposition"
        } else if self.famine {
            "famine"
        } else if self.riot_cycles >= RIOT_CYCLES {
            "riot_cycle"
        } else {
            "continuity"
        }
    }
}

/// Run one seed for `years` (at most `MAX_YEARS`) and measure it.
pub fn run_seed(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    options: CampaignOptions,
) -> SeedAudit {
    run_seed_at(
        seed,
        years,
        difficulty,
        options,
        crate::campaign::BALANCE_REVISION,
    )
}

/// The map a seed is audited on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditMap {
    /// The generated settlement map, as a new game starts (`World::new_seeded_campaign`).
    Game,
    /// The fixed original map of the Lab (`World::new_campaign_with_options`).
    Original,
}

impl AuditMap {
    pub fn name(self) -> &'static str {
        match self {
            AuditMap::Game => "juego",
            AuditMap::Original => "original",
        }
    }
}

/// As `run_seed`, under a given balance revision (0 = the rules before any revision).
pub fn run_seed_at(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    options: CampaignOptions,
    revision: u8,
) -> SeedAudit {
    run_seed_on(
        seed,
        years,
        difficulty,
        options,
        revision,
        AuditMap::Original,
    )
}

/// As `run_seed_at`, on the chosen map.
pub fn run_seed_on(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    options: CampaignOptions,
    revision: u8,
    map: AuditMap,
) -> SeedAudit {
    let founders = crate::lab::FOUNDERS;
    let mut world = match map {
        AuditMap::Game => World::new_seeded_campaign(seed, founders, difficulty, options),
        AuditMap::Original => World::new_campaign_with_options(seed, founders, difficulty, options),
    };
    world
        .use_balance_revision(revision)
        .expect("a known revision at day 0");
    world
        .last_at_least(years.min(MAX_YEARS))
        .expect("a campaign at day 0");
    let mut ever = [TownWatch::default(); MAX_TOWNS];
    let mut watch = [TownWatch::default(); MAX_TOWNS];
    let mut riots_seen = [0u32; MAX_TOWNS];
    let mut events_seen = 0usize;
    let window_start = (years.min(MAX_YEARS) * 12).saturating_sub(ENDING_WINDOW_YEARS * 12) + 1;
    let mut medicine_year = [None; MEDICINE_TIERS];
    medicine_year[0] = Some(0);
    let (mut population_min, mut top_rank, mut extinct_year) = (world.population() as u32, 0, None);
    let mut counter = census::Counter::default();
    let mut people = inner::Watch::new(&world);
    let mut found = Found::new(world.campaign().is_some_and(|c| c.discoveries_enabled()));
    for month in 1..=years.min(MAX_YEARS) * 12 {
        for day in 1..=DAYS_PER_MONTH {
            world.advance_day();
            if day.is_multiple_of(7) {
                people.week(&world);
            }
        }
        if month.is_multiple_of(12) {
            people.year(&world, month / 12);
        }
        let c = world.campaign().expect("audit runs campaigns");
        let year = month.div_ceil(12);
        for slot in medicine_year.iter_mut().take(c.medicine_tier() + 1) {
            slot.get_or_insert(year);
        }
        found.sample(c, year);
        counter.sample(&world, month);
        top_rank = top_rank.max(
            c.rank_histogram()
                .iter()
                .map(|r| r.iter().rposition(|&n| n > 0).map_or(0, |i| i + 1))
                .max()
                .unwrap_or(0),
        );
        if month == window_start {
            watch = [TownWatch::default(); MAX_TOWNS];
        }
        let mut starved = [0u32; MAX_TOWNS];
        for event in c.events().skip(events_seen) {
            events_seen += 1;
            let hunger = event.kind == crate::campaign::EventKind::Death
                && event.actors.first().is_some_and(|&id| {
                    c.life(id)
                        .is_some_and(|l| l.death == Some(crate::campaign::DeathCause::Hunger))
                });
            if let (true, Some(town)) = (hunger, event.town) {
                starved[town] += 1;
            }
        }
        for t in 0..world.town_count() {
            let people = world.towns()[t].population;
            // An empty town has no story left to end: it is not sampled.
            if people == 0 {
                riots_seen[t] = c.town_riots(t);
                continue;
            }
            let riots = c.town_riots(t) - riots_seen[t];
            riots_seen[t] = c.town_riots(t);
            let (u, l, w) = (
                c.unrest(t),
                c.seat(t).map(|s| s.legitimacy),
                world.towns()[t].weather,
            );
            let m = Month {
                year,
                unrest: u,
                legitimacy: l,
                weather: w,
                riots,
                starved: starved[t],
                people,
                fighting: c.rebellion_enabled().then(|| c.rebellion(t).is_some()),
            };
            ever[t].sample(m);
            watch[t].sample(m);
        }
        population_min = population_min.min(world.population() as u32);
        if world.population() == 0 {
            extinct_year = Some(year);
            break;
        }
        if world.finished() {
            break;
        }
    }
    let mut audit = measure(
        &world,
        seed,
        population_min,
        extinct_year,
        medicine_year,
        top_rank,
        &watch,
        &ever,
        found,
        map,
    );
    audit.census = counter.finish(&world);
    audit.inner = people.finish(&world);
    audit
}

/// First years of eras and techniques (discovery layer only).
struct Found {
    era: Vec<Option<u32>>,
    technique: Vec<Option<u32>>,
}

impl Found {
    fn new(enabled: bool) -> Self {
        let (eras, techniques) = if enabled {
            (crate::campaign::era_ids(), crate::campaign::technique_ids())
        } else {
            (Vec::new(), Vec::new())
        };
        let mut era = vec![None; eras.len()];
        if let Some(first) = era.first_mut() {
            *first = Some(0);
        }
        Self {
            era,
            technique: vec![None; techniques.len()],
        }
    }

    fn sample(&mut self, c: &crate::campaign::Campaign, year: u32) {
        if self.era.is_empty() {
            return;
        }
        if let Some((now, _)) = c.current_era() {
            let index = crate::campaign::era_ids().iter().position(|&e| e == now);
            if let Some(slot) = index.and_then(|i| self.era.get_mut(i)) {
                slot.get_or_insert(year);
            }
        }
        let ids = crate::campaign::technique_ids();
        for t in 0..c.town_count() {
            for held in c.techniques(t) {
                if let Some(i) = ids.iter().position(|&id| id == held) {
                    self.technique[i].get_or_insert(year);
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)] // One call site; the values are what one seed's run measured.
fn measure(
    world: &World,
    seed: u32,
    population_min: u32,
    extinct_year: Option<u32>,
    medicine_year: [Option<u32>; MEDICINE_TIERS],
    top_rank: usize,
    watch: &[TownWatch; MAX_TOWNS],
    ever: &[TownWatch; MAX_TOWNS],
    found: Found,
    map: AuditMap,
) -> SeedAudit {
    let c = world.campaign().expect("audit runs campaigns");
    let mut ranks = [0; RANKS];
    for track in c.rank_histogram() {
        for (r, n) in track.iter().enumerate() {
            ranks[r] += n;
        }
    }
    let w = wealth(world);
    let (mut price_min, mut price_max) = (u32::MAX, 0);
    for month in c.economy_series() {
        for &p in &month.price {
            price_min = price_min.min(p);
            price_max = price_max.max(p);
        }
    }
    let mut events = BTreeMap::new();
    let mut hash = Hasher::default();
    for e in c.events() {
        *events.entry(format!("{:?}", e.kind)).or_insert(0) += 1;
        hash.u32(e.day).str(&e.text);
    }
    for (id, person) in world.people() {
        hash.u32(id as u32)
            .u32(person.town as u32)
            .u32(u32::from(person.died.is_some()));
        if let Some(home) = c.life(id).and_then(|l| c.household(l.household)) {
            hash.u32(home.coins as u32).u32((home.coins >> 32) as u32);
        }
    }
    for t in 0..world.town_count() {
        hash.u32(c.treasury(t) as u32).u32(c.unrest(t));
    }
    let in_use = world.town_count();
    let town_endings: Vec<&'static str> = (0..in_use).map(|t| watch[t].ending()).collect();
    let ending = ENDINGS
        .iter()
        .copied()
        .find(|e| town_endings.contains(e))
        .unwrap_or("continuity");
    let (unrest, polity, rebellion) = (c.unrest_totals(), c.polity_totals(), c.rebellion_totals());
    let (council, hunger, damage) = (c.council_totals(), c.hunger_deaths(), c.damage_totals());
    SeedAudit {
        seed,
        revision: c.balance_revision(),
        map: map.name(),
        months: world.month(),
        population: world.population() as u32,
        population_min,
        extinct_year,
        births: world.births(),
        deaths: world.deaths(),
        hunger_no_grain: hunger.no_grain,
        hunger_unaffordable: hunger.unaffordable,
        medicine_tier: c.medicine_tier(),
        medicine_year,
        ranks,
        top_rank,
        median_wealth: w.median,
        top10_percent: w.top10_percent,
        gini_permille: w.gini_permille,
        treasuries: w.treasury_coins,
        riots: unrest.riots,
        protests: unrest.protests,
        depositions: polity.depositions,
        risings: rebellion.risings,
        rebel_wins: rebellion.rebel_wins,
        government_wins: rebellion.government_wins,
        stalemates: rebellion.stalemates,
        thefts: c.justice_totals().thefts,
        wars: c.diplomacy_totals().wars,
        pacts: c.diplomacy_totals().pacts_signed,
        migrants: c.migration_totals().people,
        floods: c.flood_totals().floods,
        fires: c.fire_totals().fires,
        eruptions: c.volcano_totals().eruptions,
        epidemic_dead: c.epidemic_totals().dead,
        homes_destroyed: damage.homes_destroyed,
        credit_loans: c.credit_totals().loans,
        credit_defaults: c.credit_totals().defaults,
        credit_debt: c.credit_books().0,
        credit_lost: c.credit_totals().written_off + c.credit_totals().forgiven,
        statutes: (0..in_use)
            .map(|t| c.seat(t).map_or([0; STATUTE_COUNT], |s| s.laws))
            .collect(),
        votes_passed: council.votes_passed,
        votes_failed: council.votes_failed + council.referendums_failed,
        price_min: if price_max == 0 { 0 } else { price_min },
        price_max,
        price_response: c.price_response(),
        town_endings,
        ending_years: (0..in_use).map(|t| ever[t].first).collect(),
        ending,
        era_laws: (0..world.town_count())
            .map(|t| c.era_law_ids(t).iter().map(|s| s.to_string()).collect())
            .collect(),
        era_final: c.current_era().map(|(id, _)| id),
        discoveries_gained: c.discovery_totals().map_or(0, |t| t.gained),
        discoveries_lost: c.discovery_totals().map_or(0, |t| t.lost),
        literacy_permille: c.island_literacy_permille(world).unwrap_or(0),
        town_techniques: if c.discoveries_enabled() {
            (0..world.town_count()).map(|t| c.techniques(t)).collect()
        } else {
            Vec::new()
        },
        era_year: found.era,
        technique_year: found.technique,
        events,
        state_hash: hash.digest(),
        census: None,
        inner: inner::Inner::default(),
    }
}

/// Where two runs of the same seed differ, field by field (empty when identical).
pub fn diff(a: &SeedAudit, b: &SeedAudit) -> Vec<String> {
    let (ja, jb) = (
        serde_json::to_value(a).unwrap_or_default(),
        serde_json::to_value(b).unwrap_or_default(),
    );
    let (Some(ma), Some(mb)) = (ja.as_object(), jb.as_object()) else {
        return vec!["no comparable".into()];
    };
    ma.iter()
        .filter(|(k, v)| mb.get(*k) != Some(*v))
        .map(|(k, v)| format!("{k}: {v} ≠ {}", mb.get(k).cloned().unwrap_or_default()))
        .collect()
}
