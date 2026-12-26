//! Deterministic audit of a world (DESIGN §13 and §17): drives one seed day by day and returns
//! structured metrics about pacing, laws and politics, career mobility across generations,
//! hazards and their repair, and how deep the chronicle's causal links go.
//!
//! Read-only: it builds worlds through the public constructor, advances them with
//! `advance_day`, and only reads them back. It takes no wall-clock time; the `strata-audit`
//! binary measures that around it. Integer arithmetic only, so results match on every platform.
use crate::campaign::{CampaignOptions, Difficulty, RANKS};
use crate::chains::{self, DepthStats};
use crate::demo_world::World;
use crate::hash::Hasher;
use crate::lab::{self, Metrics, DAYS_PER_YEAR};

/// Ranks seen per person while the world runs (index = person id).
#[derive(Debug, Default, Clone)]
struct Tracker {
    peak: Vec<u8>,
    last: Vec<u8>,
    promotions: u64,
    demotions: u64,
    population: Vec<u64>,
}

impl Tracker {
    fn sample(&mut self, world: &World) {
        self.population.push(world.population() as u64);
        let Some(c) = world.campaign() else { return };
        let people = world.people().len();
        self.peak.resize(people, 0);
        self.last.resize(people, 0);
        for (id, person) in world.people() {
            if person.died.is_some() {
                continue;
            }
            let rank = c.job(id).map_or(0, |job| job.rank);
            let last = self.last[id];
            if last > 0 && rank > last {
                self.promotions += u64::from(rank - last);
            } else if rank > 0 && rank < last {
                self.demotions += u64::from(last - rank);
            }
            self.last[id] = rank;
            self.peak[id] = self.peak[id].max(rank);
        }
    }
}

/// Career mobility, within a life and between generations.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Mobility {
    /// People who held a rank at some yearly sample, by their highest rank (1-based).
    pub peak_ranks: [u64; RANKS],
    pub promotions: u64,
    pub demotions: u64,
    /// Ranked children of a ranked parent: higher, equal or lower peak than that parent's best.
    pub above_parent: u64,
    pub same_as_parent: u64,
    pub below_parent: u64,
}

/// Laws and who governs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Politics {
    pub decrees: u64,
    pub votes_passed: u64,
    pub votes_failed: u64,
    pub referendums: u64,
    /// Levy changes made by the ruler's own polity rule (council laws are the votes above).
    pub law_changes: u64,
    pub depositions: u64,
    pub successions: u64,
    /// Different final law sets across the towns (1 = every town converged on the same laws).
    pub distinct_law_sets: u64,
    /// Mean final legitimacy of the seated rulers.
    pub mean_legitimacy: u64,
}

/// Disasters, the harm they did and the repair that followed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hazards {
    pub disasters: u64,
    pub disaster_dead: u64,
    pub homes_destroyed: u64,
    pub homes_rebuilt: u64,
    pub rebuild_coins: u64,
    pub harvest_lost: u64,
    pub grain_lost: u64,
    pub grain_saved: u64,
    /// Containment orders actually given: dikes, firebreaks, quarantines, evacuations.
    pub containment: u64,
    pub relief_grain: u64,
    pub fled: u64,
    /// Homes rebuilt per hundred destroyed.
    pub repair_percent: u64,
}

/// Everything audited for one seed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Audit {
    pub seed: u32,
    pub years: u32,
    pub metrics: Metrics,
    pub mobility: Mobility,
    pub politics: Politics,
    pub hazards: Hazards,
    pub depth: DepthStats,
    /// Population at the end of each simulated year.
    pub population: Vec<u64>,
    /// Hash of the audited numbers and every event text, to check determinism across runs.
    pub digest: String,
}

/// Run one seed for `years` and audit it. `on_year` is told each finished year (progress).
pub fn run(
    seed: u32,
    years: u32,
    difficulty: Difficulty,
    options: CampaignOptions,
    mut on_year: impl FnMut(u32),
) -> Audit {
    let mut world = lab::build(seed, difficulty, options);
    world.last_at_least(years).expect("a campaign at day 0");
    let mut tracker = Tracker::default();
    for year in 1..=years {
        for _ in 0..DAYS_PER_YEAR {
            world.advance_day();
        }
        tracker.sample(&world);
        on_year(year);
    }
    audit(&world, seed, years, &tracker)
}

fn audit(world: &World, seed: u32, years: u32, tracker: &Tracker) -> Audit {
    let metrics = Metrics::of(world);
    let mobility = mobility(world, tracker);
    let politics = politics(world);
    let hazards = hazards(world);
    let depth = chains::depth_stats(world);
    let mut audit = Audit {
        seed,
        years,
        metrics,
        mobility,
        politics,
        hazards,
        depth,
        population: tracker.population.clone(),
        digest: String::new(),
    };
    let mut hasher = Hasher::default();
    for (_, value) in audit.fields() {
        hasher.u32(value as u32).u32((value >> 32) as u32);
    }
    if let Some(c) = world.campaign() {
        for event in c.events() {
            hasher.u32(event.day).str(&event.text);
        }
    }
    audit.digest = hasher.digest();
    audit
}

fn mobility(world: &World, tracker: &Tracker) -> Mobility {
    let mut m = Mobility {
        promotions: tracker.promotions,
        demotions: tracker.demotions,
        ..Mobility::default()
    };
    for (id, person) in world.people() {
        let peak = tracker.peak.get(id).copied().unwrap_or(0);
        if peak == 0 {
            continue;
        }
        m.peak_ranks[usize::from(peak) - 1] += 1;
        let parent_peak = person
            .parents
            .map(|ps| {
                ps.iter()
                    .map(|&p| tracker.peak.get(p).copied().unwrap_or(0))
                    .max()
                    .unwrap_or(0)
            })
            .unwrap_or(0);
        if parent_peak == 0 {
            continue;
        }
        match peak.cmp(&parent_peak) {
            std::cmp::Ordering::Greater => m.above_parent += 1,
            std::cmp::Ordering::Equal => m.same_as_parent += 1,
            std::cmp::Ordering::Less => m.below_parent += 1,
        }
    }
    m
}

fn politics(world: &World) -> Politics {
    let Some(c) = world.campaign() else {
        return Politics::default();
    };
    let council = c.council_totals();
    let polity = c.polity_totals();
    let mut sets = Vec::new();
    let (mut legitimacy, mut seated) = (0u64, 0u64);
    for town in 0..world.town_count() {
        if let Some(seat) = c.seat(town) {
            sets.push(seat.laws);
            legitimacy += u64::from(seat.legitimacy);
            seated += 1;
        }
    }
    sets.sort_unstable();
    sets.dedup();
    Politics {
        decrees: u64::from(council.decrees),
        votes_passed: u64::from(council.votes_passed),
        votes_failed: u64::from(council.votes_failed),
        referendums: u64::from(council.referendums + council.referendums_failed),
        law_changes: u64::from(polity.law_changes),
        depositions: u64::from(polity.depositions),
        successions: u64::from(polity.heirs + polity.appointed),
        distinct_law_sets: sets.len() as u64,
        mean_legitimacy: legitimacy / seated.max(1),
    }
}

fn hazards(world: &World) -> Hazards {
    let Some(c) = world.campaign() else {
        return Hazards::default();
    };
    let (flood, fire, volcano, epidemic) = (
        c.flood_totals(),
        c.fire_totals(),
        c.volcano_totals(),
        c.epidemic_totals(),
    );
    let damage = c.damage_totals();
    let after = c.aftermath_totals();
    let mut h = Hazards {
        disasters: u64::from(flood.floods + fire.fires + volcano.eruptions + epidemic.outbreaks),
        disaster_dead: u64::from(fire.dead + volcano.dead + epidemic.dead),
        homes_destroyed: u64::from(damage.homes_destroyed),
        homes_rebuilt: u64::from(damage.homes_rebuilt),
        rebuild_coins: damage.rebuild_coins,
        harvest_lost: damage.harvest_lost,
        grain_lost: flood.grain_lost + fire.grain_lost + volcano.grain_buried,
        grain_saved: flood.grain_saved + fire.grain_saved,
        containment: u64::from(
            flood.dikes_built + fire.firebreaks + epidemic.quarantines + volcano.evacuations,
        ),
        relief_grain: after.relief_grain,
        fled: u64::from(after.fled),
        repair_percent: 0,
    };
    h.repair_percent = h.homes_rebuilt * 100 / h.homes_destroyed.max(1);
    h
}

impl Audit {
    /// Named values in a fixed order, for tables, JSON and batch statistics.
    pub fn fields(&self) -> Vec<(&'static str, u64)> {
        let m = &self.mobility;
        let p = &self.politics;
        let h = &self.hazards;
        let d = &self.depth;
        let mut fields = self.metrics.fields();
        fields.extend([
            ("ascensos", m.promotions),
            ("descensos", m.demotions),
            ("con rango", m.peak_ranks.iter().sum()),
            ("rango 5-6 alcanzado", m.peak_ranks[4] + m.peak_ranks[5]),
            ("superan al padre", m.above_parent),
            ("igualan al padre", m.same_as_parent),
            ("quedan bajo el padre", m.below_parent),
            ("decretos", p.decrees),
            ("votos aprobados", p.votes_passed),
            ("votos rechazados", p.votes_failed),
            ("referendos", p.referendums),
            ("cambios de gravamen del gobernante", p.law_changes),
            ("destituciones", p.depositions),
            ("sucesiones", p.successions),
            ("conjuntos de leyes distintos", p.distinct_law_sets),
            ("legitimidad media", p.mean_legitimacy),
            ("desastres", h.disasters),
            ("muertos por desastre", h.disaster_dead),
            ("casas reconstruidas", h.homes_rebuilt),
            ("reparación (%)", h.repair_percent),
            ("monedas de reconstrucción", h.rebuild_coins),
            ("grano perdido en desastres", h.grain_lost),
            ("grano salvado", h.grain_saved),
            ("órdenes de contención", h.containment),
            ("huidos", h.fled),
            ("eventos con causa", d.caused),
            ("profundidad máxima", u64::from(d.max_depth)),
            ("profundidad media (x100)", d.mean_depth_x100),
            ("cadenas largas", d.long_chains),
        ]);
        fields
    }

    /// One JSON object (a line of JSON Lines), keys as in `fields` plus seed, years and digest.
    pub fn json(&self) -> String {
        let mut out = format!(
            "{{\"seed\":{},\"years\":{},\"digest\":\"{}\"",
            self.seed, self.years, self.digest
        );
        for (name, value) in self.fields() {
            out.push_str(&format!(",\"{}\":{value}", name.replace('"', "'")));
        }
        out.push_str(",\"poblacion_por_año\":[");
        let years: Vec<String> = self.population.iter().map(u64::to_string).collect();
        out.push_str(&years.join(","));
        out.push_str("]}");
        out
    }
}

/// Mean, minimum and maximum of every field over a batch, in field order.
pub fn summarize(batch: &[Audit]) -> Vec<(&'static str, u64, u64, u64)> {
    let Some(first) = batch.first() else {
        return Vec::new();
    };
    let rows: Vec<Vec<(&'static str, u64)>> = batch.iter().map(Audit::fields).collect();
    (0..first.fields().len())
        .map(|i| {
            let values = rows.iter().map(|r| r[i].1);
            let sum: u64 = values.clone().sum();
            (
                rows[0][i].0,
                sum / rows.len() as u64,
                values.clone().min().unwrap_or(0),
                values.max().unwrap_or(0),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_audit_is_deterministic_and_its_counts_are_coherent() {
        let a = run(3, 12, Difficulty::Gentle, CampaignOptions::ALL, |_| {});
        let b = run(3, 12, Difficulty::Gentle, CampaignOptions::ALL, |_| {});
        assert_eq!(a, b);
        assert_eq!(a.population.len(), 12);
        assert_eq!(*a.population.last().unwrap(), a.metrics.population);
        let m = a.mobility;
        assert!(m.peak_ranks.iter().sum::<u64>() > 0, "careers are on");
        assert!(m.above_parent + m.same_as_parent + m.below_parent <= m.peak_ranks.iter().sum());
        assert!(a.hazards.homes_rebuilt <= a.hazards.homes_destroyed);
        assert!((1..=crate::demo_world::TOWN_COUNT as u64).contains(&a.politics.distinct_law_sets));
        assert!(a.json().starts_with("{\"seed\":3,"));
    }

    #[test]
    fn another_seed_gives_another_digest_and_summaries_bound_the_batch() {
        let a = run(3, 6, Difficulty::Gentle, CampaignOptions::ALL, |_| {});
        let b = run(4, 6, Difficulty::Gentle, CampaignOptions::ALL, |_| {});
        assert_ne!(a.digest, b.digest);
        for (name, mean, min, max) in summarize(&[a.clone(), b]) {
            assert!(min <= mean && mean <= max, "{name}");
        }
        assert!(summarize(&[]).is_empty());
    }
}
