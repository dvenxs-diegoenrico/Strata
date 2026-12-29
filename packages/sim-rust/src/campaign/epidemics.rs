//! Epidemics (DESIGN §3.5), a **SIR** outbreak inside a town. Months before the first case, word
//! of a sickness in a far port is a **warning** (a possibility: not every one reaches the town).
//! Then a few people fall ill. Each sick person meets their household and a few neighbours every
//! day and may pass the disease on (**S**usceptible → **I**nfected). After 8-17 days they either
//! die (more likely for the old, the hungry) or recover and become **R**emoved: immune for good.
//! The player may order a **quarantine** while the outbreak lasts: the town pays labourers to stay
//! home (coins move to households, none vanish) and contact spreads 65 % less.
//!
//! Its own stream (`campaign.epidemic`) is drawn only when the rule set is on, and the order is a
//! timestamped command in the replay log, so earlier games replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    chance_permille: u64,
    earliest_day: u64,
    latest_day: u64,
    warning_days: u32,
    hit_permille: u64,
    seed_cases: usize,
    contacts_per_day: u32,
    contact_permille: u64,
    min_days: u32,
    span_days: u64,
    death_base_permille: u32,
    death_hunger_permille: u32,
    vulnerable_age: u32,
    vulnerable_extra_permille: u32,
    quarantine_cost_per_resident: u64,
    quarantine_cut_percent: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/epidemics.json"))
                .expect("Strata epidemic data");
        assert!(rules.earliest_day < rules.latest_day && rules.span_days > 0);
        assert!(rules.quarantine_cut_percent <= 100 && rules.seed_cases > 0);
        rules
    })
}

/// An outbreak as the town can know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EpidemicWatch {
    pub town: usize,
    pub day: u32,
    /// True once the first cases have appeared.
    pub started: bool,
    pub sick: u32,
    pub quarantine: bool,
}

/// Someone sick in an outbreak.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutbreakCase {
    pub town: usize,
    /// Its id and its name, in games whose outbreaks have one.
    pub disease: Option<(&'static str, &'static str)>,
}

#[derive(Debug, Clone)]
pub(super) struct Outbreak {
    town: usize,
    day: u32,
    hits: bool,
    started: bool,
    quarantine: bool,
    warning: Option<usize>,
    first: Option<usize>,
    /// Sick people and the day their illness ends.
    cases: BTreeMap<usize, u32>,
    dead: u32,
    /// The named disease (`diseases.rs`); `None` is the single disease of games without them.
    disease: Option<usize>,
    /// People who came through this outbreak: they do not catch it again while it lasts, even
    /// where the disease leaves no lasting immunity. Without this such a disease never burns out.
    spared: BTreeSet<usize>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct EpidemicTotals {
    pub warnings: u32,
    pub outbreaks: u32,
    pub averted: u32,
    pub infected: u32,
    pub recovered: u32,
    pub dead: u32,
    pub quarantines: u32,
}

impl Outbreak {
    /// An outbreak that arrived by sea and begins today.
    pub(super) fn imported(town: usize, day: u32, cause: usize, disease: Option<usize>) -> Self {
        Self {
            town,
            day,
            hits: true,
            started: false,
            quarantine: false,
            warning: Some(cause),
            first: None,
            cases: BTreeMap::new(),
            dead: 0,
            disease,
            spared: BTreeSet::new(),
        }
    }

    /// A named disease due in a town this year.
    pub(super) fn named(town: usize, day: u32, hits: bool, disease: usize) -> Self {
        Self {
            town,
            day,
            hits,
            started: false,
            quarantine: false,
            warning: None,
            first: None,
            cases: BTreeMap::new(),
            dead: 0,
            disease: Some(disease),
            spared: BTreeSet::new(),
        }
    }

    pub(super) fn disease(&self) -> Option<usize> {
        self.disease
    }

    pub(super) fn sick_count(&self) -> u32 {
        self.cases.len() as u32
    }

    pub(super) fn strikes(&self, town: usize) -> bool {
        self.town == town && self.started
    }

    pub(super) fn is_quarantined(&self) -> bool {
        self.quarantine
    }
}

impl Campaign {
    /// Cases are spreading in the town right now.
    pub(super) fn outbreak_raging(&self, town: usize) -> bool {
        self.outbreaks.iter().any(|o| o.strikes(town))
    }

    /// An outbreak is already due to begin in the town.
    pub(super) fn outbreak_pending(&self, town: usize) -> bool {
        self.outbreaks.iter().any(|o| o.town == town && !o.started)
    }

    pub(super) fn quarantined(&self, town: usize) -> bool {
        self.outbreaks
            .iter()
            .any(|o| o.strikes(town) && o.is_quarantined())
    }

    pub fn epidemics_enabled(&self) -> bool {
        self.epidemics_on
    }

    pub fn epidemic_totals(&self) -> EpidemicTotals {
        self.epidemic_totals
    }

    /// People who have recovered and cannot catch the disease again.
    pub fn immune_count(&self) -> usize {
        self.immune.len()
    }

    /// Who is ill in the outbreak of a town, by id (read-only: the view shows them in bed).
    pub fn epidemic_cases(&self, town: usize) -> Vec<usize> {
        let outbreak = self.outbreaks.iter().find(|o| o.town == town);
        outbreak.map_or_else(Vec::new, |o| o.cases.keys().copied().collect())
    }

    /// The outbreak a person is down with today, if any. An illness of their own is `Resident::condition`.
    pub fn outbreak_case(&self, person: usize) -> Option<OutbreakCase> {
        let mut outbreaks = self.outbreaks.iter();
        let outbreak = outbreaks.find(|o| o.cases.contains_key(&person))?;
        Some(OutbreakCase {
            town: outbreak.town,
            disease: self.outbreak_disease(outbreak.town),
        })
    }

    /// The named disease of the outbreak a town has or is warned of: its id and its name. None
    /// too in games whose outbreaks have no name.
    pub fn outbreak_disease(&self, town: usize) -> Option<(&'static str, &'static str)> {
        let outbreak = self.outbreaks.iter().find(|o| o.town == town)?;
        let disease = outbreak.disease?;
        Some((super::disease_ids()[disease], Self::disease_name(disease)))
    }

    pub fn epidemic_watch(&self, town: usize) -> Option<EpidemicWatch> {
        let rule = rules();
        self.outbreaks
            .iter()
            .find(|o| o.town == town && self.day + rule.warning_days >= o.day)
            .map(|o| EpidemicWatch {
                town,
                day: o.day,
                started: o.started,
                sick: o.cases.len() as u32,
                quarantine: o.quarantine,
            })
    }

    pub(super) fn daily_epidemics(&mut self, world: &mut World) {
        if !self.epidemics_on {
            return;
        }
        let rule = rules();
        if self.day.is_multiple_of(DAYS_PER_YEAR) && self.diseases_on {
            self.yearly_diseases(world);
        } else if self.day.is_multiple_of(DAYS_PER_YEAR) {
            let shares = self.hazard_shares(world);
            let rng = world
                .rng
                .stream("campaign.epidemic")
                .expect("epidemic stream");
            for town in 0..self.town_count {
                if u64::from(roll(rng, 1_000)) >= rule.chance_permille * shares[town] / 1_000 {
                    continue;
                }
                let span = rule.latest_day - rule.earliest_day;
                let day = self.day + (rule.earliest_day + u64::from(roll(rng, span))) as u32;
                let hits = u64::from(roll(rng, 1_000)) < rule.hit_permille;
                self.outbreaks.push(Outbreak {
                    town,
                    day,
                    hits,
                    started: false,
                    quarantine: false,
                    warning: None,
                    first: None,
                    cases: BTreeMap::new(),
                    dead: 0,
                    disease: None,
                    spared: BTreeSet::new(),
                });
            }
        }
        let mut index = 0;
        while index < self.outbreaks.len() {
            let mut outbreak = self.outbreaks[index].clone();
            let town = outbreak.town;
            if outbreak.warning.is_none() && self.day + rule.warning_days >= outbreak.day {
                let text = match outbreak.disease {
                    Some(disease) => Self::disease_warning(disease, town, outbreak.day),
                    None => format!(
                        "Llegan noticias de una enfermedad en un puerto lejano; {} podría sufrir un brote hacia el día {} (no es seguro).",
                        TOWN_NAMES[town],
                        outbreak.day % DAYS_PER_YEAR + 1
                    ),
                };
                outbreak.warning =
                    Some(self.event_add(EventKind::Epidemic, Some(town), &[], None, text));
                self.epidemic_totals.warnings += 1;
            }
            if !outbreak.started && self.day >= outbreak.day && !outbreak.hits {
                self.epidemic_totals.averted += 1;
                self.event_add(
                    EventKind::Epidemic,
                    Some(town),
                    &[],
                    outbreak.warning,
                    format!(
                        "La alarma pasó: la enfermedad no llegó a {}.",
                        TOWN_NAMES[town]
                    ),
                );
                self.outbreaks.remove(index);
                continue;
            }
            if !outbreak.started && self.day >= outbreak.day {
                outbreak.started = true;
                let residents: Vec<usize> = world
                    .living
                    .iter()
                    .copied()
                    .filter(|&id| world.people[id].town == town)
                    .collect();
                let rng = world
                    .rng
                    .stream("campaign.epidemic")
                    .expect("epidemic stream");
                let mut first = None;
                if residents.is_empty() {
                    self.epidemic_totals.averted += 1;
                    self.outbreaks.remove(index);
                    continue;
                }
                let strain = self.strain_of(&outbreak);
                let seeds = outbreak
                    .disease
                    .map_or(rule.seed_cases, |d| Self::disease_seeds(d, residents.len()));
                for _ in 0..seeds.min(residents.len()) {
                    let id = residents[roll(rng, residents.len() as u64) as usize];
                    let until = self.day + strain.min_days + roll(rng, strain.span_days);
                    if !self.is_immune(outbreak.disease, id)
                        && !self.is_sick(id)
                        && outbreak.cases.insert(id, until).is_none()
                    {
                        self.epidemic_totals.infected += 1;
                        first.get_or_insert(id);
                    }
                }
                let Some(patient) = first else {
                    self.epidemic_totals.averted += 1;
                    self.outbreaks.remove(index);
                    continue;
                };
                let first = self.event_add(
                    EventKind::Epidemic,
                    Some(town),
                    &[patient],
                    outbreak.warning,
                    format!(
                        "Brote{} en {}: {} es el primer enfermo.",
                        outbreak
                            .disease
                            .map_or(String::new(), |d| format!(" de {}", Self::disease_name(d))),
                        TOWN_NAMES[town],
                        world.people[patient].name(patient)
                    ),
                );
                self.psyche_tone(first, -1);
                outbreak.first = Some(first);
                self.epidemic_totals.outbreaks += 1;
                let cases = outbreak.cases.len() as u32;
                self.disease_count(outbreak.disease, |t| {
                    t.outbreaks += 1;
                    t.infected += cases;
                });
                self.outbreaks[index] = outbreak;
                index += 1;
                continue;
            }
            if !outbreak.started {
                self.outbreaks[index] = outbreak;
                index += 1;
                continue;
            }
            self.spread(world, &mut outbreak);
            if outbreak.cases.is_empty() {
                self.register_disaster(
                    town,
                    aftermath::Harm {
                        deaths: outbreak.dead,
                        ..Default::default()
                    },
                    outbreak.quarantine,
                    outbreak.first,
                );
                self.event_add(
                    EventKind::Epidemic,
                    Some(town),
                    &[],
                    outbreak.first,
                    format!(
                        "El brote de {} remite: ya no quedan enfermos.",
                        TOWN_NAMES[town]
                    ),
                );
                self.outbreaks.remove(index);
                continue;
            }
            self.outbreaks[index] = outbreak;
            index += 1;
        }
    }

    fn is_immune(&self, disease: Option<usize>, id: usize) -> bool {
        match disease {
            Some(disease) => self.disease_immune(disease, id),
            None => self.immune.contains(&id),
        }
    }

    /// How this outbreak spreads and kills: its named disease, or the single one of the data.
    fn strain_of(&self, outbreak: &Outbreak) -> diseases::Strain {
        let rule = rules();
        match outbreak.disease {
            Some(disease) => self.strain(disease, outbreak.town),
            None => diseases::Strain {
                contacts_per_day: rule.contacts_per_day,
                contact_permille: rule.contact_permille,
                min_days: rule.min_days,
                span_days: rule.span_days,
                death_base_permille: rule.death_base_permille,
                death_hunger_permille: rule.death_hunger_permille,
                child_extra_permille: rule.vulnerable_extra_permille,
                old_age: rule.vulnerable_age,
                old_extra_permille: rule.vulnerable_extra_permille,
            },
        }
    }

    /// The disease raging in a town that a ship could carry, if any.
    pub(super) fn carried_disease(&self, town: usize) -> Option<Option<usize>> {
        self.outbreaks
            .iter()
            .find(|o| o.strikes(town))
            .map(Outbreak::disease)
            .filter(|disease| disease.is_none_or(Self::disease_travels))
    }

    /// Whether a person is sick in any outbreak recorded so far (the one being processed is
    /// checked by its caller).
    fn is_sick(&self, id: usize) -> bool {
        self.outbreaks.iter().any(|o| o.cases.contains_key(&id))
    }

    /// One day of contagion and the end of the illnesses that are due.
    fn spread(&mut self, world: &mut World, outbreak: &mut Outbreak) {
        let rule = rules();
        let town = outbreak.town;
        let residents: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town)
            .collect();
        let strain = self.strain_of(outbreak);
        let chance = if outbreak.quarantine {
            strain.contact_permille * (100 - rule.quarantine_cut_percent) / 100
        } else {
            strain.contact_permille
        };
        let sick: Vec<(usize, u32)> = outbreak.cases.iter().map(|(&id, &d)| (id, d)).collect();
        let mut caught = BTreeSet::new();
        let mut finished = Vec::new();
        {
            let rng = world
                .rng
                .stream("campaign.epidemic")
                .expect("epidemic stream");
            for &(id, until) in &sick {
                if world.people[id].died.is_some() {
                    finished.push((id, true, 0));
                    continue;
                }
                if self.day >= until {
                    let person = &world.people[id];
                    let age_years = person.age(self.day / DAYS_PER_MONTH) / 12;
                    let mut risk = strain.death_base_permille
                        + strain.death_hunger_permille * u32::from(self.lives[id].hunger);
                    if age_years >= strain.old_age {
                        risk += strain.old_extra_permille;
                    } else if age_years < 5 {
                        risk += strain.child_extra_permille;
                    }
                    finished.push((id, roll(rng, 1_000) < risk.min(950), 0));
                    continue;
                }
                let home = self.lives[id].household;
                let family = self.homes[home].members.clone();
                for slot in 0..strain.contacts_per_day {
                    let target = if slot == 0 && !family.is_empty() {
                        family[roll(rng, family.len() as u64) as usize]
                    } else if !residents.is_empty() {
                        residents[roll(rng, residents.len() as u64) as usize]
                    } else {
                        // Nobody left in the town to meet (its people moved or died): this used
                        // to draw from an empty list and stop the game.
                        continue;
                    };
                    if world.people[target].died.is_some()
                        || world.people[target].town != town
                        || outbreak.cases.contains_key(&target)
                        || self.is_immune(outbreak.disease, target)
                        || outbreak.spared.contains(&target)
                        || self.is_sick(target)
                        || caught.contains(&target)
                    {
                        continue;
                    }
                    if u64::from(roll(rng, 1_000)) < chance {
                        caught.insert(target);
                    }
                }
            }
            for &id in &caught {
                let until = self.day + strain.min_days + roll(rng, strain.span_days);
                outbreak.cases.insert(id, until);
                self.epidemic_totals.infected += 1;
            }
        }
        let caught = caught.len() as u32;
        self.disease_count(outbreak.disease, |t| t.infected += caught);
        for (id, dies, _) in finished {
            outbreak.cases.remove(&id);
            if world.people[id].died.is_some() {
                continue;
            }
            if dies {
                self.epidemic_totals.dead += 1;
                outbreak.dead += 1;
                self.disease_count(outbreak.disease, |t| t.dead += 1);
                self.die(world, id, DeathCause::Illness, outbreak.first);
            } else {
                self.epidemic_totals.recovered += 1;
                let name = world.people[id].name(id);
                let text = match outbreak.disease {
                    None => {
                        self.immune.insert(id);
                        format!("{name} se recuperó del brote y ya es inmune.")
                    }
                    Some(disease) if self.disease_recovered(disease, id) => format!(
                        "{name} pasó la {} y ya no volverá a sufrirla.",
                        Self::disease_name(disease)
                    ),
                    Some(disease) => {
                        outbreak.spared.insert(id);
                        format!("{name} se recuperó de la {}.", Self::disease_name(disease))
                    }
                };
                self.event_add(EventKind::Recovery, Some(town), &[id], outbreak.first, text);
            }
        }
    }
}

impl World {
    pub fn can_quarantine(&self, town: usize) -> Result<(), &'static str> {
        let campaign = self
            .campaign()
            .ok_or("La cuarentena requiere una campaña diaria.")?;
        if !campaign.epidemics_enabled() {
            return Err("Esta partida no tiene epidemias.");
        }
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        let watch = campaign
            .epidemic_watch(town)
            .ok_or("No hay un brote anunciado.")?;
        if !watch.started {
            return Err("Aún no hay enfermos: la cuarentena espera al brote.");
        }
        if watch.quarantine {
            return Err("El pueblo ya está en cuarentena.");
        }
        if self.finished() || place.population == 0 {
            return Err("El pueblo no puede declarar cuarentena.");
        }
        if campaign.markets[town].firm < campaign.indexed(quarantine_cost(place.population)) {
            return Err("La hacienda del pueblo no alcanza para la cuarentena.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    pub fn quarantine(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_quarantine(town)?;
        let tick = self.tick();
        let cost = quarantine_cost(self.towns[town].population);
        let campaign = self.campaign.as_mut().expect("validated quarantine");
        let cost = campaign.indexed(cost);
        let outbreak = campaign
            .outbreaks
            .iter_mut()
            .find(|o| o.town == town)
            .expect("watched outbreak");
        outbreak.quarantine = true;
        let cause = outbreak.first;
        campaign.markets[town].firm -= cost;
        let homes: Vec<usize> = campaign
            .active_homes
            .iter()
            .copied()
            .filter(|&h| campaign.homes[h].town == town)
            .collect();
        let each = cost / homes.len().max(1) as u64;
        let mut paid = 0;
        for &home in &homes {
            campaign.homes[home].coins += each;
            paid += each;
        }
        campaign.markets[town].firm += cost - paid;
        campaign.epidemic_totals.quarantines += 1;
        campaign.inputs.push(Input::Quarantine { tick, town });
        let text = format!(
            "{} declara la cuarentena: {cost} monedas en jornales para quienes se quedan en casa.",
            TOWN_NAMES[town]
        );
        campaign.event_add(EventKind::Epidemic, Some(town), &[], cause, text.clone());
        self.log(text);
        Ok(())
    }
}

fn quarantine_cost(population: u32) -> u64 {
    u64::from(population) * rules().quarantine_cost_per_resident
}
