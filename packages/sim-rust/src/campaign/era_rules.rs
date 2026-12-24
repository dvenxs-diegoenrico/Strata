//! Era rule bundles (laws, faction events, world modifiers) as data the sim can apply.
//! The bundle is `data/era_rules/<era_id>.json`, checked by `scripts/validate_rules.mjs`
//! against `schemas/world_rules.schema.json`; this file parses it, resolves every id to an
//! index (factions to council groups, statutes to council statutes, career tiers to tracks
//! and ranks, discoveries to medicine tiers) and rejects anything the sim cannot apply.
//! The engine that applies a bundle is `era_layer.rs`.
use super::discoveries::Need;
use super::*;
use crate::hash::Hasher;
use serde::Deserialize;
use std::sync::{Arc, OnceLock};

/// The first era's bundle, for the tests of a single bundle; the layer uses the set (`era_set.rs`).
#[cfg(test)]
const EMBEDDED: &str = super::era_set::EMBEDDED[0];
/// Bits of the save's version word that hold the bundle's fingerprint (see `replay.rs`).
/// 10 bits: version-word bits 20..=29 (17 codes, 18 this layer, 19 discoveries, 30..=31 the
/// balance revision).
pub const FINGERPRINT_BITS: u32 = 10;
pub(super) const MAX_LAWS: usize = 16;

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    #[serde(rename = "town.unrest")]
    Unrest,
    #[serde(rename = "seat.legitimacy")]
    Legitimacy,
    #[serde(rename = "town.treasury_per_person")]
    Treasury,
    #[serde(rename = "town.harvest_permille")]
    Harvest,
    #[serde(rename = "town.watch_permille")]
    Watch,
    #[serde(rename = "town.theft_permille")]
    Theft,
    #[serde(rename = "town.sanitation")]
    Sanitation,
}

#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Op {
    Lt,
    Lte,
    Eq,
    Gte,
    Gt,
}

impl Op {
    pub fn holds(self, a: i64, b: i64) -> bool {
        match self {
            Op::Lt => a < b,
            Op::Lte => a <= b,
            Op::Eq => a == b,
            Op::Gte => a >= b,
            Op::Gt => a > b,
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum RawCondition {
    Metric { metric: Metric, op: Op, value: i64 },
    Discovery { discovery: String, op: String },
    Law { law: String, op: String },
    Faction { faction: String, op: Op, value: i64 },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum RawEffect {
    Metric {
        target: Metric,
        delta: i64,
    },
    Faction {
        target: String,
        delta: i64,
    },
    CareerGate {
        target: String,
        op: String,
    },
    EndingWeight {
        #[allow(dead_code)]
        target: String,
        delta: i64,
    },
    Statute {
        target: String,
        level: String,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stance {
    owners: i64,
    people: i64,
    faithful: i64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawLaw {
    id: String,
    name: String,
    #[allow(dead_code)]
    summary: String,
    #[serde(default)]
    enact_conditions: Vec<RawCondition>,
    effects: Vec<RawEffect>,
    faction_stance: Stance,
    mutually_exclusive_with: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChoice {
    label: String,
    effects: Vec<RawEffect>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEvent {
    id: String,
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    summary: Option<String>,
    faction: String,
    trigger: Vec<RawCondition>,
    chance_permille: u64,
    cooldown_months: u32,
    choices: Vec<RawChoice>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawModifier {
    id: String,
    name: String,
    #[serde(default)]
    #[allow(dead_code)]
    summary: Option<String>,
    scope: String,
    #[serde(default)]
    faction: Option<String>,
    stacking: String,
    duration_months: u32,
    #[serde(default)]
    requires: Vec<RawCondition>,
    effects: Vec<RawEffect>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawBundle {
    #[serde(rename = "$schema", default)]
    #[allow(dead_code)]
    schema: Option<String>,
    era_id: String,
    version: u32,
    laws: Vec<RawLaw>,
    faction_events: Vec<RawEvent>,
    world_modifiers: Vec<RawModifier>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Condition {
    Metric(Metric, Op, i64),
    /// A medicine tier (island-wide) or a technique of the discovery layer (held in the town;
    /// never held while that layer is off), and whether it must be held (true) or not (false).
    Discovery(Need, bool),
    Law(usize, bool),
    /// Council group index (owners, people, faithful) and its favor, 0..1000.
    Favor(usize, Op, i64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Metric(Metric, i64),
    Favor(usize, i64),
    /// Career track index, rank (2..=RANKS), and whether the gate opens.
    Gate(usize, usize, bool),
    /// Endings are not a sim system yet: the weight is kept for reports only.
    Ending(i64),
    Statute(usize, u8),
}

#[derive(Debug)]
pub struct Law {
    pub id: String,
    pub name: String,
    pub conditions: Vec<Condition>,
    pub effects: Vec<Effect>,
    pub stance: [i64; 3],
    pub excludes: u16,
    /// Index of the era (`discoveries::era_ids`) from which the law can be proposed.
    pub era: usize,
}

#[derive(Debug)]
pub struct FactionEvent {
    pub id: String,
    pub name: String,
    pub faction: usize,
    pub trigger: Vec<Condition>,
    pub chance_permille: u64,
    pub cooldown_months: u32,
    pub choices: Vec<(String, Vec<Effect>)>,
    /// Index of the era from which the event can fire.
    pub era: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    World,
    Town,
    Faction,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stacking {
    Unique,
    Refresh,
    Additive,
    Highest,
}

#[derive(Debug)]
pub struct Modifier {
    pub id: String,
    pub name: String,
    pub scope: Scope,
    pub stacking: Stacking,
    pub duration_months: u32,
    pub requires: Vec<Condition>,
    pub effects: Vec<Effect>,
    /// Index of the era from which the modifier can start.
    pub era: usize,
}

#[derive(Debug)]
pub struct EraRules {
    pub era_id: String,
    /// Fingerprint of the bundle text, kept in saves so a changed bundle cannot replay silently.
    pub fingerprint: u32,
    pub laws: Vec<Law>,
    pub events: Vec<FactionEvent>,
    pub modifiers: Vec<Modifier>,
}

pub(super) fn embedded() -> Arc<EraRules> {
    static RULES: OnceLock<Arc<EraRules>> = OnceLock::new();
    RULES
        .get_or_init(|| {
            Arc::new(
                super::era_set::compile_set(&super::era_set::EMBEDDED)
                    .expect("Strata era rule bundles"),
            )
        })
        .clone()
}

fn faction(id: &str) -> Result<usize, String> {
    council::GROUP_KEYS
        .iter()
        .position(|k| *k == id)
        .ok_or_else(|| format!("unknown faction {id}"))
}

fn condition(raw: &RawCondition, laws: &[RawLaw]) -> Result<Condition, String> {
    Ok(match raw {
        RawCondition::Metric { metric, op, value } => Condition::Metric(*metric, *op, *value),
        RawCondition::Discovery { discovery, op } => {
            let need = match discovery.strip_prefix("medicine.t") {
                Some(tier) => tier
                    .parse::<usize>()
                    .ok()
                    .filter(|&t| t < medicine().tiers.len())
                    .map(Need::Medicine),
                None => super::discoveries::rules()
                    .techniques
                    .iter()
                    .position(|t| t.id == *discovery)
                    .map(Need::Technique),
            }
            .ok_or_else(|| format!("unknown discovery {discovery}"))?;
            match op.as_str() {
                "known" => Condition::Discovery(need, true),
                "unknown" => Condition::Discovery(need, false),
                _ => return Err(format!("bad discovery op {op}")),
            }
        }
        RawCondition::Law { law, op } => {
            let index = laws
                .iter()
                .position(|l| l.id == *law)
                .ok_or_else(|| format!("unknown law {law}"))?;
            match op.as_str() {
                "enacted" => Condition::Law(index, true),
                "repealed" => Condition::Law(index, false),
                _ => return Err(format!("bad law op {op}")),
            }
        }
        RawCondition::Faction {
            faction: f,
            op,
            value,
        } => Condition::Favor(faction(f)?, *op, *value),
    })
}

fn effect(raw: &RawEffect) -> Result<Effect, String> {
    let delta_ok = |d: i64| {
        if d != 0 && (-50..=50).contains(&d) {
            Ok(d)
        } else {
            Err(format!("delta {d} outside -50..50"))
        }
    };
    Ok(match raw {
        RawEffect::Metric { target, delta } => Effect::Metric(*target, delta_ok(*delta)?),
        RawEffect::Faction { target, delta } => Effect::Favor(faction(target)?, delta_ok(*delta)?),
        RawEffect::CareerGate { target, op } => {
            let (track, rank) = target
                .split_once(".r")
                .ok_or_else(|| format!("bad career tier {target}"))?;
            let track =
                careers::track_index(track).ok_or_else(|| format!("unknown track {track}"))?;
            let rank: usize = rank
                .parse()
                .map_err(|_| format!("bad career tier {target}"))?;
            if !(1..=10).contains(&rank) {
                return Err(format!("bad career tier {target}"));
            }
            Effect::Gate(track, rank, op == "open")
        }
        RawEffect::EndingWeight { delta, .. } => Effect::Ending(delta_ok(*delta)?),
        RawEffect::Statute { target, level } => {
            let which = Campaign::statute_index(target)
                .ok_or_else(|| format!("unknown statute {target}"))?;
            let level = ["low", "mid", "high"]
                .iter()
                .position(|l| l == level)
                .ok_or_else(|| format!("bad statute level {level}"))?;
            Effect::Statute(which, level as u8)
        }
    })
}

fn effects(raw: &[RawEffect]) -> Result<Vec<Effect>, String> {
    raw.iter().map(effect).collect()
}

/// Parses and resolves a bundle. The full rule checks live in `scripts/validate_rules.mjs`;
/// this rejects what would make the sim misbehave (unknown ids, broken exclusions, bad ranges).
pub fn compile(json: &str) -> Result<EraRules, String> {
    let raw: RawBundle = serde_json::from_str(json).map_err(|e| format!("era bundle: {e}"))?;
    if raw.version != 1 {
        return Err("era bundle: unsupported version".into());
    }
    if raw.laws.len() > MAX_LAWS {
        return Err(format!("era bundle: at most {MAX_LAWS} laws"));
    }
    let conds = |list: &[RawCondition]| -> Result<Vec<Condition>, String> {
        list.iter().map(|c| condition(c, &raw.laws)).collect()
    };
    let mut laws = Vec::new();
    for law in &raw.laws {
        let mut excludes = 0u16;
        for other in &law.mutually_exclusive_with {
            let j = raw
                .laws
                .iter()
                .position(|l| l.id == *other)
                .ok_or_else(|| format!("{}: unknown law {other}", law.id))?;
            if raw.laws[j].id == law.id || !raw.laws[j].mutually_exclusive_with.contains(&law.id) {
                return Err(format!("{}: exclusion with {other} must be mutual", law.id));
            }
            excludes |= 1 << j;
        }
        let s = &law.faction_stance;
        laws.push(Law {
            id: law.id.clone(),
            name: law.name.clone(),
            conditions: conds(&law.enact_conditions)?,
            effects: effects(&law.effects)?,
            stance: [s.owners, s.people, s.faithful],
            excludes,
            era: 0,
        });
    }
    let mut events = Vec::new();
    for ev in &raw.faction_events {
        if !(1..=1_000).contains(&ev.chance_permille)
            || ev.cooldown_months == 0
            || ev.choices.is_empty()
        {
            return Err(format!("{}: bad chance, cooldown or choices", ev.id));
        }
        events.push(FactionEvent {
            id: ev.id.clone(),
            name: ev.name.clone(),
            faction: faction(&ev.faction)?,
            trigger: conds(&ev.trigger)?,
            chance_permille: ev.chance_permille,
            cooldown_months: ev.cooldown_months,
            choices: ev
                .choices
                .iter()
                .map(|c| Ok((c.label.clone(), effects(&c.effects)?)))
                .collect::<Result<_, String>>()?,
            era: 0,
        });
    }
    let mut modifiers = Vec::new();
    for m in &raw.world_modifiers {
        let scope = match m.scope.as_str() {
            "world" => Scope::World,
            "town" => Scope::Town,
            "faction" => Scope::Faction,
            _ => return Err(format!("{}: bad scope", m.id)),
        };
        if (scope == Scope::Faction) != m.faction.is_some() {
            return Err(format!(
                "{}: faction scope needs a faction, and only it",
                m.id
            ));
        }
        if let Some(f) = &m.faction {
            faction(f)?;
        }
        let stacking = match m.stacking.as_str() {
            "unique" => Stacking::Unique,
            "refresh" => Stacking::Refresh,
            "additive" => Stacking::Additive,
            "highest" => Stacking::Highest,
            _ => return Err(format!("{}: bad stacking", m.id)),
        };
        modifiers.push(Modifier {
            id: m.id.clone(),
            name: m.name.clone(),
            scope,
            stacking,
            duration_months: m.duration_months,
            requires: conds(&m.requires)?,
            effects: effects(&m.effects)?,
            era: 0,
        });
    }
    // Line endings don't count: a Windows checkout turns the bundle into CRLF,
    // and the same rules must give the same fingerprint everywhere.
    let text: Vec<u8> = json.bytes().filter(|&b| b != b'\r').collect();
    let [h, _] = Hasher::default()
        .str("era_rules")
        .bytes(&text)
        .digest_parts();
    Ok(EraRules {
        era_id: raw.era_id,
        fingerprint: h & ((1 << FINGERPRINT_BITS) - 1),
        laws,
        events,
        modifiers,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_embedded_bundle_compiles_and_resolves_ids() {
        let rules = embedded();
        assert_eq!(rules.era_id, "origins-frontier");
        assert!(!rules.laws.is_empty());
        let granary = &rules.laws[0];
        assert_eq!(granary.excludes, 1 << 1, "granary excludes private stores");
        assert!(rules.laws[1].excludes & 1 != 0, "and the other way round");
    }

    #[test]
    fn broken_bundles_are_rejected() {
        let one_way = EMBEDDED.replacen(
            "\"mutually_exclusive_with\": [\"law_common_granary\"]",
            "\"mutually_exclusive_with\": []",
            1,
        );
        assert!(compile(&one_way).unwrap_err().contains("mutual"));
        let big = EMBEDDED.replacen("\"delta\": -20", "\"delta\": -80", 1);
        assert!(compile(&big).is_err());
        let unknown = EMBEDDED.replacen("medicine.t1", "medicine.t42", 1);
        assert!(compile(&unknown).unwrap_err().contains("discovery"));
    }

    #[test]
    fn the_fingerprint_follows_the_text() {
        let a = compile(EMBEDDED).unwrap().fingerprint;
        let b = compile(&EMBEDDED.replacen("Granero común", "Granero del común", 1))
            .unwrap()
            .fingerprint;
        assert_ne!(a, b);
        assert!(a < 1 << FINGERPRINT_BITS);
        let crlf = compile(&EMBEDDED.replace('\n', "\r\n"))
            .unwrap()
            .fingerprint;
        assert_eq!(a, crlf, "line endings must not change the fingerprint");
    }
}
