//! Discovery layer (DESIGN §9): techniques held by the people of each town, and eras named after
//! what is held.
//!
//! Once a year, right after medicine, each town's knowledge in every field (`data/world/
//! discoveries.json`) grows with its practitioners: guild members by their skill, scholars by
//! their wits, field hands by their number, and hunger in the past year pushes farming harder.
//! It decays by a share a year, so a field nobody practises fades, and it drifts toward the best
//! town on the island (contact; sea charts widen it). A town holds a technique while its field's
//! knowledge is at or above the threshold and the prerequisites are held there, so a technique
//! can be lost when its practitioners die or leave. Each gain or loss is a chronicle event.
//!
//! Eras are labels (§9.4): the era is the latest one whose required techniques are held in some
//! town (medicine tiers count too), so a world can skip or fall back. Effects go through hooks
//! that return their input unchanged while the layer is off: harvest, watch, theft, fire risk,
//! rebuilding, and a top rank that stays closed until a technique opens it in that town. No dice
//! are rolled and no coin moves.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod letters;
mod lore;
pub(super) use letters::learned_health;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    note: String,
    decay_permille: u32,
    /// Years each new era is lived before the next, in games with era steps.
    era_years: u32,
    diffusion_permille: u32,
    /// Knowledge only flows from a town this one is in contact with: not at war, and with a pact
    /// or a relation of at least this much (-1000..=1000). Without diplomacy every town is in contact.
    contact_relation: i32,
    fields: Vec<RawField>,
    techniques: Vec<RawTechnique>,
    eras: Vec<RawEra>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawField {
    id: String,
    label: String,
    sources: Vec<Source>,
    #[serde(default)]
    hunger_boost_permille: u32,
    #[serde(default)]
    max_hunger_boost_permille: u32,
}

#[derive(Deserialize, Clone)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum Source {
    /// Adults (16 to 64) living in the town, each worth `permille` / 1000 points.
    Adults { permille: u32 },
    /// Members of a career track, their skill times `permille` / 1000.
    Track { track: String, permille: u32 },
    /// People studying, their wits (first gene) times `permille` / 1000.
    Scholars { permille: u32 },
    /// Adults (16 to 64) who read, each worth `permille` / 1000 points (letters ladder only).
    Readers { permille: u32 },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawTechnique {
    id: String,
    field: String,
    label: String,
    threshold: u32,
    requires: Vec<String>,
    effects: Effects,
    #[serde(default)]
    opens_rank: Option<RawRank>,
    /// Acts only in games with the later-eras rules (`CampaignOptions::later_eras`, a save flag),
    /// so saves made before these techniques existed replay as they were played.
    #[serde(default)]
    late: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawRank {
    track: String,
    rank: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawEra {
    id: String,
    label: String,
    requires: Option<Vec<String>>,
    /// What it asks for instead in a game longer than 100 years.
    #[serde(default)]
    long_requires: Option<Vec<String>>,
}

/// What holding a technique changes in its town. Percent and per-mille shifts add up.
#[derive(Deserialize, Default, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields, default)]
pub struct Effects {
    pub harvest_permille: i64,
    pub fire_percent: i64,
    pub rebuild_percent: i64,
    pub theft_percent: i64,
    pub watch_permille: i64,
    pub diffusion_permille: i64,
    pub learning_permille: i64,
    /// Chance in a thousand that a child of the town learns to read (letters ladder).
    pub schooling_permille: i64,
    /// Shift of the yearly knowledge decay: records keep what people forget (letters ladder).
    pub decay_permille: i64,
    /// Chance in a thousand that a reader checks a false tale against the gazette (letters ladder).
    pub rumor_check_permille: i64,
}

impl Effects {
    fn add(&mut self, other: &Effects) {
        self.harvest_permille += other.harvest_permille;
        self.fire_percent += other.fire_percent;
        self.rebuild_percent += other.rebuild_percent;
        self.theft_percent += other.theft_percent;
        self.watch_permille += other.watch_permille;
        self.diffusion_permille += other.diffusion_permille;
        self.learning_permille += other.learning_permille;
        self.schooling_permille += other.schooling_permille;
        self.decay_permille += other.decay_permille;
        self.rumor_check_permille += other.rumor_check_permille;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    Technique(usize),
    /// A medicine tier, island-wide (`medicine.tN`).
    Medicine(usize),
}

pub(super) struct Field {
    pub id: String,
    pub label: String,
    sources: Vec<(Source, Option<u8>)>,
    hunger_boost: u32,
    max_hunger_boost: u32,
}

pub(super) struct Technique {
    pub id: String,
    pub label: String,
    pub field: usize,
    pub threshold: u32,
    pub requires: Vec<Need>,
    pub effects: Effects,
    pub opens: Option<(usize, usize)>,
    /// Only with the later-eras rules (see `RawTechnique::late`).
    pub late: bool,
}

pub(super) struct Era {
    pub id: String,
    pub label: String,
    /// `None`: no rule in the simulation reaches it yet.
    pub requires: Option<Vec<Need>>,
    /// What it asks for instead in a long game (`length.rs`).
    long_requires: Option<Vec<Need>>,
    /// It needs a late technique, so only games with the later-eras rules can reach it.
    pub late: bool,
}

impl Era {
    /// What the era asks for in a game of this length.
    fn needs(&self, long: bool) -> Option<&[Need]> {
        self.long_requires
            .as_ref()
            .filter(|_| long)
            .or(self.requires.as_ref())
            .map(Vec::as_slice)
    }
}

pub(super) struct Rules {
    decay: u32,
    /// How long a new era is lived before the next, with era steps.
    era_days: u32,
    diffusion: u32,
    contact_relation: i32,
    pub fields: Vec<Field>,
    pub techniques: Vec<Technique>,
    pub eras: Vec<Era>,
    /// The order a year settles techniques in: every prerequisite before what needs it.
    order: Vec<usize>,
    /// Literacy rules, with the letters ladder only.
    pub ladder: Option<letters::Ladder>,
}

fn need(id: &str, known: &[RawTechnique]) -> Result<Need, String> {
    if let Some(tier) = id.strip_prefix("medicine.t") {
        let tier: usize = tier.parse().map_err(|_| format!("bad medicine id {id}"))?;
        return (tier < medicine().tiers.len())
            .then_some(Need::Medicine(tier))
            .ok_or(format!("unknown medicine tier {id}"));
    }
    known
        .iter()
        .position(|t| t.id == id)
        .map(Need::Technique)
        .ok_or(format!("{id} is unknown"))
}

fn needs_late(need: Need, techniques: &[RawTechnique]) -> bool {
    matches!(need, Need::Technique(t) if techniques[t].late)
}

/// Every prerequisite before what needs it, ties by data order (so data already in that order
/// keeps it); `None` if the prerequisites loop.
fn settle_order(techniques: &[Technique]) -> Option<Vec<usize>> {
    let mut placed = vec![false; techniques.len()];
    let mut order = Vec::with_capacity(techniques.len());
    while order.len() < techniques.len() {
        let next = (0..techniques.len()).find(|&t| {
            !placed[t]
                && techniques[t]
                    .requires
                    .iter()
                    .all(|n| !matches!(*n, Need::Technique(p) if !placed[p]))
        })?;
        placed[next] = true;
        order.push(next);
    }
    Some(order)
}

/// Checks and compiles the base data (what saves without the letters ladder replay with).
pub(super) fn compile(json: &str) -> Result<Rules, String> {
    compile_with(json, None)
}

/// Checks and compiles the data, with the letters ladder (`data/world/letters.json`) laid over
/// it when given. Techniques keep their index; the ladder's new ones go after the rest.
pub(super) fn compile_with(json: &str, ladder: Option<&str>) -> Result<Rules, String> {
    let mut raw: Raw = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let ladder = match ladder {
        Some(text) => Some(letters::lay_over(&mut raw, text)?),
        None => None,
    };
    if raw.decay_permille == 0 || raw.decay_permille >= 1_000 || raw.diffusion_permille >= 1_000 {
        return Err("decay must be in 1..1000 and diffusion below 1000".into());
    }
    if !(-1_000..=1_000).contains(&raw.contact_relation) {
        return Err("contactRelation must be in -1000..=1000".into());
    }
    let mut fields = Vec::new();
    for f in &raw.fields {
        if fields.iter().any(|g: &Field| g.id == f.id) || f.sources.is_empty() {
            return Err(format!("field {} repeated or without sources", f.id));
        }
        let mut sources = Vec::new();
        for s in &f.sources {
            let track = match s {
                Source::Track { track, .. } => {
                    Some(careers::track_index(track).ok_or(format!("unknown track {track}"))? as u8)
                }
                _ => None,
            };
            sources.push((s.clone(), track));
        }
        fields.push(Field {
            id: f.id.clone(),
            label: f.label.clone(),
            sources,
            hunger_boost: f.hunger_boost_permille,
            max_hunger_boost: f.max_hunger_boost_permille,
        });
    }
    let mut techniques = Vec::new();
    for (i, t) in raw.techniques.iter().enumerate() {
        let field = fields
            .iter()
            .position(|f| f.id == t.field)
            .ok_or(format!("{}: unknown field {}", t.id, t.field))?;
        if raw.techniques[..i].iter().any(|u| u.id == t.id) || t.threshold == 0 {
            return Err(format!("{} repeated or with no threshold", t.id));
        }
        let requires = t
            .requires
            .iter()
            .map(|r| need(r, &raw.techniques))
            .collect::<Result<Vec<_>, _>>()?;
        if requires.contains(&Need::Technique(i)) {
            return Err(format!("{} needs itself", t.id));
        }
        if !t.late && requires.iter().any(|n| needs_late(*n, &raw.techniques)) {
            return Err(format!(
                "{} needs a late technique, so it must be late too",
                t.id
            ));
        }
        let opens = match &t.opens_rank {
            Some(r) => {
                let track =
                    careers::track_index(&r.track).ok_or(format!("unknown track {}", r.track))?;
                if !(2..=RANKS).contains(&r.rank) {
                    return Err(format!("{}: rank {} out of 2..={RANKS}", t.id, r.rank));
                }
                Some((track, r.rank))
            }
            None => None,
        };
        techniques.push(Technique {
            id: t.id.clone(),
            label: t.label.clone(),
            field,
            threshold: t.threshold,
            requires,
            effects: t.effects,
            opens,
            late: t.late,
        });
    }
    let mut eras = Vec::new();
    for (i, e) in raw.eras.iter().enumerate() {
        let compiled = |list: &Option<Vec<String>>| match list {
            Some(list) => list
                .iter()
                .map(|r| need(r, &raw.techniques))
                .collect::<Result<Vec<_>, _>>()
                .map(Some),
            None => Ok(None),
        };
        let requires = compiled(&e.requires)?;
        let long_requires = compiled(&e.long_requires)?;
        if i == 0 && requires.as_ref().is_none_or(|r| !r.is_empty()) {
            return Err("the first era needs nothing".into());
        }
        let late = requires
            .iter()
            .flatten()
            .any(|n| needs_late(*n, &raw.techniques));
        eras.push(Era {
            id: e.id.clone(),
            label: e.label.clone(),
            requires,
            long_requires,
            late,
        });
    }
    let _ = raw.note;
    let order = settle_order(&techniques).ok_or("technique prerequisites loop")?;
    let ladder = match ladder {
        Some(raw_ladder) => Some(letters::compile_ladder(raw_ladder, &fields, &techniques)?),
        None => None,
    };
    Ok(Rules {
        decay: raw.decay_permille,
        era_days: raw.era_years * DAYS_PER_YEAR,
        diffusion: raw.diffusion_permille,
        contact_relation: raw.contact_relation,
        fields,
        techniques,
        eras,
        order,
        ladder,
    })
}

const DATA: &str = include_str!("../../../../data/world/discoveries.json");

/// The base rules: games without the letters ladder.
pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| compile(DATA).expect("Strata discovery data"))
}

/// The rules with the letters ladder. Every technique of `rules()` keeps its index here.
pub(super) fn ladder_rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        compile_with(DATA, Some(letters::DATA)).expect("Strata discovery and letters data")
    })
}

/// Every technique id, the letters ladder's included: the base ones first, in data order.
pub fn technique_ids() -> Vec<&'static str> {
    ladder_rules()
        .techniques
        .iter()
        .map(|t| t.id.as_str())
        .collect()
}

/// Every era id, in data order (the first is where every game starts).
pub fn era_ids() -> Vec<&'static str> {
    rules().eras.iter().map(|e| e.id.as_str()).collect()
}

/// The name of an era by its index in `era_ids()`.
pub fn era_label(index: usize) -> Option<&'static str> {
    rules().eras.get(index).map(|era| era.label.as_str())
}

/// Whether the data gives an era requirements the simulation can meet (`requires` not null).
pub fn era_reachable(id: &str) -> bool {
    rules()
        .eras
        .iter()
        .any(|e| e.id == id && e.requires.is_some())
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DiscoveryTotals {
    pub gained: u32,
    pub lost: u32,
    pub era_changes: u32,
}

#[derive(Clone, Debug)]
pub(super) struct DiscoveryState {
    knowledge: Vec<[u32; MAX_TOWNS]>,
    pub(super) held: Vec<[Option<usize>; MAX_TOWNS]>,
    era: usize,
    era_event: Option<usize>,
    /// The day each change of era came and the era it brought. No rule reads it.
    era_days: Vec<(u32, usize)>,
    /// For each of them, the fifth of their town each person was in by purse that day.
    era_fifths: Vec<Vec<u8>>,
    hungry: [u32; MAX_TOWNS],
    totals: DiscoveryTotals,
    /// Late techniques and the eras that need them act (`CampaignOptions::later_eras`).
    later: bool,
    /// The letters ladder and literacy act (`CampaignOptions::letters`).
    letters: bool,
    /// Who reads, and each town's highest literacy milestone so far (letters ladder).
    literacy: letters::Literacy,
}

impl DiscoveryState {
    /// A promoted town starts with what its parent knows and holds.
    pub(super) fn found_town(&mut self, parent: usize, town: usize) {
        for field in &mut self.knowledge {
            field[town] = field[parent];
        }
        for technique in &mut self.held {
            technique[town] = technique[parent];
        }
        self.hungry[town] = 0;
        self.literacy.found_town(parent, town);
    }

    /// The rules this game plays with: with or without the letters ladder.
    fn rules(&self) -> &'static Rules {
        if self.letters {
            ladder_rules()
        } else {
            rules()
        }
    }

    pub(super) fn new(later: bool, letters: bool) -> Self {
        let r = if letters { ladder_rules() } else { rules() };
        Self {
            later,
            letters,
            literacy: letters::Literacy::default(),
            knowledge: vec![[0; MAX_TOWNS]; r.fields.len()],
            held: vec![[None; MAX_TOWNS]; r.techniques.len()],
            era: 0,
            era_event: None,
            era_days: Vec::new(),
            era_fifths: Vec::new(),
            hungry: [0; MAX_TOWNS],
            totals: DiscoveryTotals::default(),
        }
    }
}

impl Campaign {
    pub fn discoveries_enabled(&self) -> bool {
        self.discovery.is_some()
    }

    /// The rules this game plays with: with or without the letters ladder.
    pub(super) fn drules(&self) -> &'static Rules {
        self.discovery.as_ref().map_or_else(rules, |d| d.rules())
    }

    /// What a technique needs in this game (the letters ladder edits some), as ids (`medicine.tN` for a medicine tier); `None` if unknown.
    pub fn technique_needs(&self, id: &str) -> Option<Vec<String>> {
        let r = self.drules();
        let tech = r.techniques.iter().find(|t| t.id == id)?;
        Some(
            tech.requires
                .iter()
                .map(|n| match *n {
                    Need::Technique(t) => r.techniques[t].id.clone(),
                    Need::Medicine(tier) => format!("medicine.t{tier}"),
                })
                .collect(),
        )
    }

    /// Whether the letters ladder and literacy are on in this game.
    pub fn letters_enabled(&self) -> bool {
        self.discovery.as_ref().is_some_and(|d| d.letters)
    }

    /// Whether late techniques and eras 4 to 7 can be reached in this game.
    pub fn era_steps_enabled(&self) -> bool {
        self.era_steps_on
    }

    pub fn later_eras_enabled(&self) -> bool {
        self.discovery.as_ref().is_some_and(|d| d.later)
    }

    /// Whether a technique can be held in this game: every one but the late ones without the
    /// later-eras rules.
    pub(super) fn technique_in_play(&self, tech: &Technique) -> bool {
        !tech.late || self.later_eras_enabled()
    }

    pub fn discovery_totals(&self) -> Option<DiscoveryTotals> {
        self.discovery.as_ref().map(|d| d.totals)
    }

    /// The news by which a town came to hold a technique it holds now: its `Discovery` event.
    pub(super) fn held_since(&self, town: usize, id: &str) -> Option<usize> {
        let d = self.discovery.as_ref()?;
        let techniques = &self.drules().techniques;
        let at = techniques.iter().position(|t| t.id == id)?;
        d.held.get(at)?.get(town).copied().flatten()
    }

    /// Ids of the techniques a town holds now.
    pub fn techniques(&self, town: usize) -> Vec<&'static str> {
        let Some(d) = self.discovery.as_ref() else {
            return Vec::new();
        };
        self.drules()
            .techniques
            .iter()
            .zip(&d.held)
            .filter(|(_, held)| held[town].is_some())
            .map(|(t, _)| t.id.as_str())
            .collect()
    }

    /// Knowledge per field in a town: (field label, points).
    pub fn field_knowledge(&self, town: usize) -> Vec<(&'static str, u32)> {
        let Some(d) = self.discovery.as_ref() else {
            return Vec::new();
        };
        self.drules()
            .fields
            .iter()
            .zip(&d.knowledge)
            .map(|(f, k)| (f.label.as_str(), k[town]))
            .collect()
    }

    /// Every change of era so far: the day, and the index of the era that began. Read-only: the
    /// view rebuilds the towns from these days on.
    pub fn era_history(&self) -> &[(u32, usize)] {
        self.discovery.as_ref().map_or(&[], |d| &d.era_days)
    }

    /// How well off a person was the day the `change`th era of `era_history` began: 0 for the
    /// poorest fifth of their town to 4 for the richest, by the coins of their household.
    /// Read-only, like the history. `None` for who was not born yet.
    pub fn purse_at_era(&self, change: usize, person: usize) -> Option<u8> {
        let fifths = self.discovery.as_ref()?.era_fifths.get(change)?;
        fifths.get(person).copied()
    }

    fn purse_fifths(&self, world: &World) -> Vec<u8> {
        let mut fifths = vec![0; self.lives.len()];
        for town in 0..self.town_count {
            let mut living: Vec<(u64, usize)> = world
                .people()
                .filter(|(id, person)| {
                    person.town == town && person.died.is_none() && *id < self.lives.len()
                })
                .map(|(id, _)| (self.homes[self.lives[id].household].coins, id))
                .collect();
            living.sort_unstable();
            let all = living.len();
            for (rank, (_, id)) in living.into_iter().enumerate() {
                fifths[id] = (rank * 5 / all) as u8;
            }
        }
        fifths
    }

    /// The era the island lives in now: (id, Spanish label).
    pub fn current_era(&self) -> Option<(&'static str, &'static str)> {
        let d = self.discovery.as_ref()?;
        let era = &self.drules().eras[d.era];
        Some((era.id.as_str(), era.label.as_str()))
    }

    /// Index of the island's era in `era_ids()`; the first era when the layer is off.
    pub fn era_index(&self) -> usize {
        self.discovery.as_ref().map_or(0, |d| d.era)
    }

    /// Whether a technique is held in a town (`medicine.tN` reads the island's tier).
    pub(super) fn holds(&self, town: usize, need: Need) -> bool {
        match need {
            Need::Medicine(tier) => self.medicine_tier >= tier,
            Need::Technique(t) => self
                .discovery
                .as_ref()
                .is_some_and(|d| d.held.get(t).is_some_and(|h| h[town].is_some())),
        }
    }

    fn held_anywhere(&self, need: Need) -> bool {
        (0..self.town_count).any(|town| self.holds(town, need))
    }

    /// The summed effects of what a town holds.
    pub fn discovery_effects(&self, town: usize) -> Effects {
        self.discovery
            .as_ref()
            .map_or_else(Effects::default, |d| self.held_effects(d, town))
    }

    fn held_effects(&self, d: &DiscoveryState, town: usize) -> Effects {
        let mut sum = Effects::default();
        for (t, held) in d.rules().techniques.iter().zip(&d.held) {
            if held[town].is_some() && self.technique_acts(&t.id, town) {
                sum.add(&t.effects);
            }
        }
        sum
    }

    /// Effects the yearly step reads while the state is out of `self.discovery`. Before the
    /// letters ladder that step read none (learning and diffusion never acted); saves made
    /// without the ladder keep that, games with it read what the town holds.
    fn yearly_effects(&self, d: &DiscoveryState, town: usize) -> Effects {
        if d.letters {
            self.held_effects(d, town)
        } else {
            self.discovery_effects(town)
        }
    }

    pub(super) fn note_hunger(&mut self, town: usize) {
        if let Some(d) = self.discovery.as_mut() {
            d.hungry[town] += 1;
        }
    }

    // Hooks: each returns its input untouched while the layer is off.

    pub(super) fn discovery_harvest(&self, town: usize, permille: u64) -> u64 {
        if self.discovery.is_none() {
            return permille;
        }
        let shift = self.discovery_effects(town).harvest_permille;
        (permille as i64 * (1_000 + shift) / 1_000).max(0) as u64
    }

    pub(super) fn discovery_watch(&self, town: usize, permille: u64) -> u64 {
        if self.discovery.is_none() {
            return permille;
        }
        (permille as i64 + self.discovery_effects(town).watch_permille).clamp(0, 1_000) as u64
    }

    pub(super) fn discovery_theft(&self, town: usize, permille: u64) -> u64 {
        if self.discovery.is_none() {
            return permille;
        }
        let shift = self.discovery_effects(town).theft_percent;
        (permille as i64 * (100 + shift).max(0) / 100) as u64
    }

    pub(super) fn discovery_fire(&self, town: usize, percent: u64) -> u64 {
        if self.discovery.is_none() {
            return percent;
        }
        let shift = self.discovery_effects(town).fire_percent;
        (percent as i64 * (100 + shift).max(0) / 100) as u64
    }

    pub(super) fn discovery_rebuild(&self, town: usize, percent: u32) -> u32 {
        if self.discovery.is_none() {
            return percent;
        }
        let shift = self.discovery_effects(town).rebuild_percent;
        (i64::from(percent) * (100 + shift).max(0) / 100) as u32
    }

    /// A rank that a technique opens stays closed in a town until the town holds it.
    pub(super) fn discovery_rank_closed(&self, town: usize, track: usize, rank: usize) -> bool {
        self.discovery.is_some()
            && self
                .drules()
                .techniques
                .iter()
                .enumerate()
                .any(|(t, tech)| {
                    tech.opens == Some((track, rank)) && !self.holds(town, Need::Technique(t))
                })
    }

    /// Points a town's practitioners add to each field this year.
    fn field_points(&self, world: &World, d: &DiscoveryState) -> Vec<[u64; MAX_TOWNS]> {
        let r = d.rules();
        let mut points = vec![[0_u64; MAX_TOWNS]; r.fields.len()];
        let mut adults = [0_u64; MAX_TOWNS];
        let mut wits = [0_u64; MAX_TOWNS];
        let mut readers = [0_u64; MAX_TOWNS];
        for &id in &world.living {
            let person = &world.people[id];
            let life = &self.lives[id];
            if !(16..65).contains(&person.age(world.month)) {
                continue;
            }
            adults[person.town] += 1;
            readers[person.town] += u64::from(d.literacy.reads(id));
            if life.activity == Activity::Study {
                wits[person.town] += u64::from(life.genes[0]);
            }
        }
        let mut skill = vec![[0_u64; MAX_TOWNS]; careers::all_track_count()];
        for (&id, job) in &self.jobs {
            skill[usize::from(job.track)][world.people[id].town] += u64::from(job.skill);
        }
        for (f, field) in r.fields.iter().enumerate() {
            for town in 0..self.town_count {
                let raw: u64 = field
                    .sources
                    .iter()
                    .map(|(source, track)| match source {
                        Source::Adults { permille } => adults[town] * u64::from(*permille),
                        Source::Track { permille, .. } => {
                            skill[usize::from(track.unwrap_or(0))][town] * u64::from(*permille)
                        }
                        Source::Scholars { permille } => wits[town] * u64::from(*permille),
                        Source::Readers { permille } => readers[town] * u64::from(*permille),
                    })
                    .sum::<u64>();
                let raw = (raw + self.lore_points(r, f, town, &skill)) / 1_000;
                let boost = (u64::from(d.hungry[town]) * u64::from(field.hunger_boost))
                    .min(u64::from(field.max_hunger_boost));
                let learning = self.yearly_effects(d, town).learning_permille.max(0) as u64;
                points[f][town] = raw * (1_000 + boost) / 1_000 * (1_000 + learning) / 1_000;
            }
        }
        // A town and the towns chartered out of it learn as one district: their people still
        // trade, marry and study together, so a charter does not shrink what they can know. Each
        // town of a district earns the district's points. Without promoted towns this is a no-op.
        if self.town_count > TOWN_COUNT {
            let district: Vec<usize> = (0..self.town_count).map(|t| self.district(t)).collect();
            for field in &mut points {
                let mut pooled = [0_u64; MAX_TOWNS];
                for town in 0..self.town_count {
                    pooled[district[town]] += field[town];
                }
                for town in 0..self.town_count {
                    field[town] = pooled[district[town]];
                }
            }
        }
        points
    }

    /// The yearly step: knowledge, then what each town holds, then the era.
    pub(super) fn yearly_discoveries(&mut self, world: &mut World) {
        let Some(mut d) = self.discovery.take() else {
            return;
        };
        let r = d.rules();
        let points = self.field_points(world, &d);
        let diffusion: [i64; MAX_TOWNS] = std::array::from_fn(|town| {
            i64::from(r.diffusion) + self.yearly_effects(&d, town).diffusion_permille
        });
        // Records keep what people forget (letters ladder): each town's own decay.
        let decay: [u64; MAX_TOWNS] = std::array::from_fn(|town| {
            (i64::from(r.decay) + self.yearly_effects(&d, town).decay_permille).clamp(10, 999)
                as u64
        });
        let contact: [[bool; MAX_TOWNS]; MAX_TOWNS] =
            std::array::from_fn(|a| std::array::from_fn(|b| self.in_contact(world, a, b, r)));
        for (f, knowledge) in d.knowledge.iter_mut().enumerate() {
            let before = *knowledge;
            for town in 0..self.town_count {
                let best = (0..self.town_count)
                    .filter(|&b| contact[town][b])
                    .map(|b| before[b])
                    .max()
                    .unwrap_or(0);
                let mut k = u64::from(knowledge[town]) + points[f][town];
                let gap = u64::from(best.saturating_sub(knowledge[town]));
                k += gap * diffusion[town].clamp(0, 999) as u64 / 1_000;
                k -= k * decay[town] / 1_000;
                knowledge[town] = k.min(u64::from(u32::MAX)) as u32;
            }
        }
        d.hungry = [0; MAX_TOWNS];
        self.discovery = Some(d);
        for &t in &r.order {
            let tech = &r.techniques[t];
            if !self.technique_in_play(tech) {
                continue;
            }
            for town in 0..self.town_count {
                self.settle_technique(world, t, tech, town);
            }
        }
        self.settle_era(world);
        self.yearly_letters(world);
    }

    /// Whether knowledge can reach town `a` from town `b` this year (DESIGN §9.3: it spreads
    /// between places in contact). Empty towns teach nobody; war cuts the flow.
    fn in_contact(&self, world: &World, a: usize, b: usize, r: &Rules) -> bool {
        if a == b {
            return true;
        }
        if world.towns[b].population == 0 {
            return false;
        }
        if !self.diplomacy_enabled() {
            return true;
        }
        !self.at_war(a, b) && (self.has_pact(a, b) || self.relation(a, b) >= r.contact_relation)
    }

    fn settle_technique(&mut self, world: &mut World, t: usize, tech: &Technique, town: usize) {
        let d = self.discovery.as_ref().expect("discovery layer");
        let was = d.held[t][town];
        let knows = d.knowledge[tech.field][town] >= tech.threshold
            && world.towns[town].population > 0
            && tech.requires.iter().all(|&n| self.holds(town, n));
        let name = TOWN_NAMES[town];
        let field = &self.drules().fields[tech.field].label;
        let event = match (was, knows) {
            (None, true) => {
                let cause = tech
                    .requires
                    .iter()
                    .filter_map(|n| match n {
                        Need::Technique(p) => d.held[*p][town],
                        Need::Medicine(_) => self.institution,
                    })
                    .max();
                let text = format!("{name} domina {} ({field}).", tech.label);
                Some((cause, text, true))
            }
            (Some(gained), false) => {
                let text = format!(
                    "{name} pierde {}: no quedan bastantes que lo practiquen ({field}).",
                    tech.label
                );
                Some((Some(gained), text, false))
            }
            _ => None,
        };
        if let Some((cause, text, gained)) = event {
            let id = self.event_add(EventKind::Discovery, Some(town), &[], cause, text.clone());
            world.log(text);
            let d = self.discovery.as_mut().expect("discovery layer");
            d.held[t][town] = gained.then_some(id);
            if gained {
                d.totals.gained += 1;
            } else {
                d.totals.lost += 1;
            }
        }
    }

    /// With era steps: the era the island may enter now, when what it holds would do for `target`. An
    /// era it already lived is regained at once; a new one comes after the one before has been lived.
    fn next_step(&self, target: usize) -> usize {
        let changes = self.era_history();
        let seen = changes.iter().map(|&(_, era)| era).max().unwrap_or(0);
        if target <= seen {
            return target;
        }
        let since = changes.iter().find(|&&(_, era)| era == seen);
        let lived = self.day - since.map_or(0, |&(day, _)| day);
        seen + usize::from(lived >= self.drules().era_days)
    }

    fn settle_era(&mut self, world: &mut World) {
        let r = self.drules();
        let era = r
            .eras
            .iter()
            .rposition(|e| {
                (!e.late || self.later_eras_enabled())
                    && e.needs(self.long_game())
                        .is_some_and(|needs| needs.iter().all(|&n| self.held_anywhere(n)))
            })
            .unwrap_or(0);
        let era = if self.era_steps_on {
            self.next_step(era)
        } else {
            era
        };
        let d = self.discovery.as_ref().expect("discovery layer");
        if era == d.era {
            return;
        }
        // The cause is the newest discovery or loss among what the new era needs (or the old
        // one had), so "Why?" walks from the era to the technique that tipped it.
        let watched = if era > d.era { era } else { d.era };
        let cause = r.eras[watched]
            .needs(self.long_game())
            .into_iter()
            .flatten()
            .filter_map(|&n| match n {
                Need::Technique(t) => (0..self.town_count)
                    .filter_map(|town| d.held[t][town])
                    .max(),
                Need::Medicine(_) => self.institution,
            })
            .max()
            .or(d.era_event)
            .or_else(|| {
                self.events
                    .iter()
                    .rev()
                    .find(|e| e.kind == EventKind::Discovery)
                    .map(|e| e.id)
            });
        let label = &r.eras[era].label;
        let text = if era > d.era {
            format!("Empieza una nueva era en la isla: {label}.")
        } else {
            format!("El saber retrocede y la isla vuelve a {label}.")
        };
        let id = self.event_add(EventKind::Era, None, &[], cause, text.clone());
        world.log(text);
        let day = self.day;
        let fifths = self.purse_fifths(world);
        let d = self.discovery.as_mut().expect("discovery layer");
        d.era = era;
        d.era_days.push((day, era));
        d.era_fifths.push(fifths);
        d.era_event = Some(id);
        d.totals.era_changes += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_data_compiles_and_names_every_era_of_the_art_line() {
        let r = rules();
        let art: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../data/art/recipes/era_signifiers.json"
        ))
        .unwrap();
        let keys: Vec<&str> = art["eras"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["key"].as_str().unwrap())
            .collect();
        let ids: Vec<&str> = r.eras.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, keys);
        assert!(r.eras.iter().all(|e| !e.label.is_empty()));
    }

    #[test]
    fn broken_data_is_refused() {
        let good = include_str!("../../../../data/world/discoveries.json");
        assert!(compile(good).is_ok());
        let cases = [
            good.replacen("\"letters.writing\"", "\"letters.nope\"", 2),
            good.replacen("\"decayPermille\": 50", "\"decayPermille\": 0", 1),
            good.replacen("\"track\": \"craft\"", "\"track\": \"piracy\"", 1),
            good.replacen("\"rank\": 6", "\"rank\": 9", 1),
            good.replacen("\"medicine.t3\"", "\"medicine.t42\"", 1),
            good.replacen("\"harvestPermille\"", "\"harvest\"", 1),
            good.replacen("\"contactRelation\": 0", "\"contactRelation\": 2000", 1),
            // The field left out, whatever the checkout's line endings.
            good.replacen("\"contactRelation\": 0,", "", 1),
        ];
        for bad in cases {
            assert!(compile(&bad).is_err());
        }
    }

    #[test]
    fn only_late_techniques_can_need_late_ones() {
        let good = include_str!("../../../../data/world/discoveries.json");
        let r = compile(good).unwrap();
        let late = |id: &str| r.techniques.iter().any(|t| t.id == id && t.late);
        assert!(late("craft.steam_engine") && late("craft.electricity"));
        assert!(!late("letters.schools"));
        // Eras 4 to 7 need late techniques; the first three never do.
        let late_eras: Vec<bool> = r.eras.iter().map(|e| e.late).collect();
        assert_eq!(late_eras, [false, false, false, true, true, true, true]);
        assert!(r.eras.iter().all(|e| e.requires.is_some()));
        // Electricity needs the steam engine: unmarked, it would be a base technique that waits
        // for a late one, which old saves could then reach.
        let at = good.find("\"id\": \"craft.electricity\"").unwrap();
        let flag = at + good[at..].find("\"late\": true").unwrap();
        let comma = good[..flag].rfind(',').unwrap();
        let bad = format!(
            "{}{}",
            &good[..comma],
            &good[flag + "\"late\": true".len()..]
        );
        assert!(compile(&bad).is_err_and(|e| e.contains("late")));
    }
}
