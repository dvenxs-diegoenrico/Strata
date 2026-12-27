//! Folds seed audits into a report and flags dead or dominant outcomes, pacing and economy
//! outliers. Thresholds are the audit's contract and are tested on synthetic batches.
use super::{SeedAudit, ENDINGS, MEDICINE_TIERS};
use crate::campaign::{Campaign, RANKS, STATUTE_COUNT};
use serde::Serialize;
use std::collections::BTreeMap;

/// Under this share an outcome is "dead".
pub const DEAD_PERMILLE: u32 = 20;
/// Over this share an outcome "dominates".
pub const DOMINANT_PERMILLE: u32 = 650;
/// Highest over lowest monthly grain price that counts as a broken price level.
pub const PRICE_SWING: u32 = 10;
/// A tier reached before this fraction (percent) of its median year is "impossibly early".
pub const EARLY_PERCENT: u32 = 33;
/// The top rank is "not scarce" when it holds more than this share of workers.
pub const APEX_PERMILLE: u32 = 50;
/// Endings the design names but the sim cannot produce yet (registry `status: designed`).
pub const DESIGNED_ENDINGS: [&str; 2] = ["line_extinct", "institution_dissolves"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Flag {
    pub code: &'static str,
    pub subject: String,
    pub message: String,
    pub seeds: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Share {
    pub name: String,
    pub count: u32,
    pub of: u32,
    pub permille: u32,
}

fn share(name: impl Into<String>, count: u32, of: u32) -> Share {
    Share {
        name: name.into(),
        count,
        of,
        permille: count * 1000 / of.max(1),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Spread {
    pub name: &'static str,
    pub median: u64,
    pub p90: u64,
    pub min: u64,
    pub max: u64,
}

fn spread(name: &'static str, mut v: Vec<u64>) -> Spread {
    v.sort_unstable();
    let at = |p: usize| {
        v.get((v.len().saturating_sub(1)) * p / 100)
            .copied()
            .unwrap_or(0)
    };
    Spread {
        name,
        median: at(50),
        p90: at(90),
        min: at(0),
        max: at(100),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Summary {
    pub seeds: u32,
    pub endings: Vec<Share>,
    /// Seeds that reached each medicine tier, and the median year they did.
    pub medicine: Vec<(Share, Option<u32>)>,
    /// Seeds where someone ever held each rank.
    pub ranks: Vec<Share>,
    /// Workers at each rank at the end, all seeds together.
    pub rank_workers: Vec<Share>,
    /// Town-seeds ending on each statute option.
    pub statutes: Vec<Share>,
    pub era_laws: Vec<Share>,
    /// Discovery layer: seeds that reached each era and each technique (anywhere), with the
    /// median first year; and seeds that ended in each era. Empty when the layer is off.
    pub eras: Vec<(Share, Option<u32>)>,
    pub techniques: Vec<(Share, Option<u32>)>,
    pub final_eras: Vec<Share>,
    pub history: Vec<Spread>,
    pub flags: Vec<Flag>,
}

pub fn summarize(audits: &[SeedAudit]) -> Summary {
    let n = audits.len() as u32;
    let count = |f: &dyn Fn(&SeedAudit) -> bool| audits.iter().filter(|a| f(a)).count() as u32;
    let endings: Vec<Share> = ENDINGS
        .iter()
        .map(|&e| share(e, count(&|a| a.ending == e), n))
        .collect();
    let medicine: Vec<(Share, Option<u32>)> = (0..MEDICINE_TIERS)
        .map(|t| {
            let mut years: Vec<u32> = audits.iter().filter_map(|a| a.medicine_year[t]).collect();
            years.sort_unstable();
            (
                share(format!("medicine.t{t}"), years.len() as u32, n),
                years.get(years.len() / 2).copied(),
            )
        })
        .collect();
    let ranks = (1..=RANKS)
        .map(|r| share(format!("rank {r}"), count(&|a| a.top_rank >= r), n))
        .collect();
    let workers: u32 = audits.iter().flat_map(|a| a.ranks.iter()).sum();
    let rank_workers = (0..RANKS)
        .map(|r| {
            share(
                format!("rank {}", r + 1),
                audits.iter().map(|a| a.ranks[r]).sum(),
                workers,
            )
        })
        .collect();
    let towns = audits.iter().map(|a| a.statutes.len() as u32).sum();
    let mut statutes = Vec::new();
    for which in 0..STATUTE_COUNT {
        for option in 0..3u8 {
            let held = audits
                .iter()
                .flat_map(|a| a.statutes.iter())
                .filter(|s| s[which] == option)
                .count() as u32;
            statutes.push(share(Campaign::statute_text(which, option), held, towns));
        }
    }
    let mut laws: BTreeMap<&str, u32> = BTreeMap::new();
    for law in audits.iter().flat_map(|a| a.era_laws.iter().flatten()) {
        *laws.entry(law).or_default() += 1;
    }
    let era_laws = laws.into_iter().map(|(k, v)| share(k, v, towns)).collect();
    let reached = |names: Vec<&str>, pick: fn(&SeedAudit) -> &Vec<Option<u32>>| {
        if audits.iter().all(|a| pick(a).is_empty()) {
            return Vec::new();
        }
        names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut years: Vec<u32> = audits
                    .iter()
                    .filter_map(|a| pick(a).get(i).copied().flatten())
                    .collect();
                years.sort_unstable();
                (
                    share(*name, years.len() as u32, n),
                    years.get(years.len() / 2).copied(),
                )
            })
            .collect::<Vec<_>>()
    };
    let eras = reached(crate::campaign::era_ids(), |a| &a.era_year);
    let techniques = reached(crate::campaign::technique_ids(), |a| &a.technique_year);
    let final_eras = if eras.is_empty() {
        Vec::new()
    } else {
        crate::campaign::era_ids()
            .into_iter()
            .map(|e| share(e, count(&|a| a.era_final == Some(e)), n))
            .collect()
    };
    let col = |f: fn(&SeedAudit) -> u64| audits.iter().map(f).collect::<Vec<_>>();
    let history = vec![
        spread("population", col(|a| u64::from(a.population))),
        spread("deaths", col(|a| u64::from(a.deaths))),
        spread(
            "hunger_deaths",
            col(|a| u64::from(a.hunger_no_grain + a.hunger_unaffordable)),
        ),
        spread("riots", col(|a| u64::from(a.riots))),
        spread("depositions", col(|a| u64::from(a.depositions))),
        spread("risings", col(|a| u64::from(a.risings))),
        spread("wars", col(|a| u64::from(a.wars))),
        spread("migrants", col(|a| u64::from(a.migrants))),
        spread("median_wealth", col(|a| a.median_wealth)),
        spread("gini_permille", col(|a| u64::from(a.gini_permille))),
        spread("top10_percent", col(|a| u64::from(a.top10_percent))),
        spread("credit_loans", col(|a| u64::from(a.credit_loans))),
        spread("credit_defaults", col(|a| u64::from(a.credit_defaults))),
        spread("credit_debt", col(|a| a.credit_debt)),
        spread("credit_lost", col(|a| a.credit_lost)),
        spread("price_max", col(|a| u64::from(a.price_max))),
        spread("medicine_tier", col(|a| a.medicine_tier as u64)),
        spread(
            "discoveries_gained",
            col(|a| u64::from(a.discoveries_gained)),
        ),
        spread("discoveries_lost", col(|a| u64::from(a.discoveries_lost))),
        spread("literacy_permille", col(|a| u64::from(a.literacy_permille))),
        spread(
            "distinct_town_sets",
            col(|a| {
                let mut sets = a.town_techniques.clone();
                sets.sort();
                sets.dedup();
                sets.len() as u64
            }),
        ),
    ];
    let mut summary = Summary {
        seeds: n,
        endings,
        medicine,
        ranks,
        rank_workers,
        statutes,
        era_laws,
        eras,
        techniques,
        final_eras,
        history,
        flags: Vec::new(),
    };
    summary.flags = flags(audits, &summary);
    summary
}

fn dead_or_dominant(out: &mut Vec<Flag>, kind: &str, shares: &[Share], dominant: bool) {
    for s in shares {
        if s.permille < DEAD_PERMILLE {
            out.push(Flag {
                code: "DEAD",
                subject: format!("{kind} {}", s.name),
                message: format!("{}/{} ({}‰)", s.count, s.of, s.permille),
                seeds: vec![],
            });
        } else if dominant && s.permille > DOMINANT_PERMILLE {
            out.push(Flag {
                code: "DOMINANT",
                subject: format!("{kind} {}", s.name),
                message: format!("{}/{} ({}‰)", s.count, s.of, s.permille),
                seeds: vec![],
            });
        }
    }
}

pub fn flags(audits: &[SeedAudit], s: &Summary) -> Vec<Flag> {
    let mut out = Vec::new();
    dead_or_dominant(&mut out, "ending", &s.endings, true);
    for e in DESIGNED_ENDINGS {
        out.push(Flag {
            code: "NOT_BUILT",
            subject: format!("ending {e}"),
            message: "designed, no rule in the sim can produce it".into(),
            seeds: vec![],
        });
    }
    let tiers: Vec<Share> = s.medicine.iter().map(|(sh, _)| sh.clone()).collect();
    dead_or_dominant(&mut out, "discovery", &tiers, false);
    let techniques: Vec<Share> = s.techniques.iter().map(|(sh, _)| sh.clone()).collect();
    dead_or_dominant(&mut out, "technique", &techniques, false);
    // Eras past the reachable tree are expected dead; only flag the ones the data can reach.
    let eras: Vec<Share> = s
        .eras
        .iter()
        .map(|(sh, _)| sh.clone())
        .filter(|sh| crate::campaign::era_reachable(&sh.name))
        .collect();
    dead_or_dominant(&mut out, "era", &eras, false);
    // A rank nobody reaches is dead; the apex should stay scarce among workers.
    dead_or_dominant(&mut out, "career", &s.ranks, false);
    if let Some(apex) = s.rank_workers.last().filter(|a| a.permille > APEX_PERMILLE) {
        out.push(Flag {
            code: "NOT_SCARCE",
            subject: format!("career {}", apex.name),
            message: format!("{}‰ of workers (max {APEX_PERMILLE}‰)", apex.permille),
            seeds: vec![],
        });
    }
    dead_or_dominant(&mut out, "statute", &s.statutes, true);
    dead_or_dominant(&mut out, "era law", &s.era_laws, true);
    for (t, (_, median)) in s.medicine.iter().enumerate().skip(1) {
        let Some(median) = median else { continue };
        let early: Vec<u32> = audits
            .iter()
            .filter(|a| a.medicine_year[t].is_some_and(|y| y * 100 < median * EARLY_PERCENT))
            .map(|a| a.seed)
            .collect();
        if !early.is_empty() {
            out.push(Flag {
                code: "EARLY",
                subject: format!("discovery medicine.t{t}"),
                message: format!("reached before {EARLY_PERCENT}% of the median year {median}"),
                seeds: early,
            });
        }
    }
    let swings: Vec<u32> = audits
        .iter()
        .filter(|a| a.price_min > 0 && a.price_max > a.price_min * PRICE_SWING)
        .map(|a| a.seed)
        .collect();
    if !swings.is_empty() {
        out.push(Flag {
            code: "PRICE_SWING",
            subject: "economy grain price".into(),
            message: format!("highest month over {PRICE_SWING}× the lowest"),
            seeds: swings,
        });
    }
    let extinct: Vec<u32> = audits
        .iter()
        .filter(|a| a.extinct_year.is_some())
        .map(|a| a.seed)
        .collect();
    if !extinct.is_empty() {
        out.push(Flag {
            code: "EXTINCT",
            subject: "population".into(),
            message: "every person died before the end".into(),
            seeds: extinct,
        });
    }
    out
}
