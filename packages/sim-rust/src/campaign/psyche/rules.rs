//! The layer's data (`data/people/psyche.json`), checked when it is first read. A bad file is our
//! mistake, not the player's, so it stops the program and names the field.
use super::{Disposition, Feeling};
use crate::campaign::rules::{TRAITS, VALUES};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

mod about;
mod appraisals;
mod crises;
mod memories;
mod mourning;
mod sight;
mod strain;
mod weights;
mod worst;
pub(super) use about::About;
pub(super) use appraisals::{Blow, Candidate, Entry, Subject, Tuning, Wears, MOST_KINDS, USED};
pub(super) use crises::Breaking;
pub(super) use memories::Bend;
pub(super) use sight::{Lines, Sight};
pub(super) use strain::{Level, Tilts};
pub(super) use weights::{Mark, Weighing};

const GENES: usize = 7;
/// Weights are percents. The limit keeps every sum far from overflowing.
const MAX_WEIGHT: i32 = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    note: String,
    names: RawNames,
    own_home: String,
    character: RawCharacter,
    appraisal: appraisals::RawTuning,
    appraisals: Vec<appraisals::RawEntry>,
    memory: memories::RawMemory,
    bends: memories::RawBends,
    marked: memories::RawMarked,
    stress: strain::RawStress,
    crises: crises::RawCrises,
    mourning: mourning::RawMourning,
    view: sight::RawSight,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawNames {
    dispositions: BTreeMap<String, String>,
    feelings: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCharacter {
    birth: BTreeMap<String, BTreeMap<String, i32>>,
    plasticity: Vec<[u32; 2]>,
}

/// What a disposition is born from, by its place in `Life`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Source {
    Trait(usize),
    Value(usize),
    Gene(usize),
}

#[derive(Debug)]
pub(super) struct Rules {
    pub(super) disposition_names: [String; 12],
    pub(super) feeling_names: [String; 10],
    /// How the chronicle tells that a family begins a house of its own.
    pub(super) own_home: String,
    /// By disposition: its sources and their weights in percent.
    pub(super) birth: [Vec<(Source, i32)>; 12],
    /// (age in years, percent), ascending from age 0.
    pub(super) plasticity: Vec<[u32; 2]>,
    pub(super) appraisal: appraisals::Tuning,
    pub(super) appraisals: Vec<Entry>,
    pub(super) memory: memories::Keeping,
    pub(super) bends: memories::Bends,
    pub(super) marked: memories::Marked,
    pub(super) stress: strain::Strain,
    pub(super) crises: crises::Crises,
    pub(super) mourning: mourning::Mourning,
    pub(super) view: sight::Sight,
}

pub(super) fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        parse(include_str!("../../../../../data/people/psyche.json"))
            .unwrap_or_else(|error| panic!("Strata psyche data: {error}"))
    })
}

fn parse(text: &str) -> Result<Rules, String> {
    let raw: Raw = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &raw.note;
    let dispositions = Disposition::ALL.map(Disposition::key);
    let birth = by_key("character.birth", &dispositions, raw.character.birth)?;
    let mut sources = [const { Vec::new() }; 12];
    for ((list, row), key) in sources.iter_mut().zip(birth).zip(dispositions) {
        for (name, weight) in row {
            let field = format!("character.birth.{key}.{name}");
            let source = source(&name).ok_or(format!("{field}: no such source"))?;
            if weight.abs() > MAX_WEIGHT {
                return Err(format!("{field}: weight {weight} out of range"));
            }
            list.push((source, weight));
        }
    }
    let plasticity = raw.character.plasticity;
    if plasticity.first().is_none_or(|point| point[0] != 0)
        || plasticity.windows(2).any(|pair| pair[0][0] >= pair[1][0])
        || plasticity.iter().any(|point| point[1] > 1_000)
    {
        return Err("character.plasticity: ages must rise from 0, percents stay under 1000".into());
    }
    let appraisals = appraisals::entries(raw.appraisals)?;
    if !raw.own_home.contains("{nombre}") || !raw.own_home.contains("{pueblo}") {
        return Err("ownHome: {nombre} and {pueblo} are missing".into());
    }
    Ok(Rules {
        disposition_names: by_key("names.dispositions", &dispositions, raw.names.dispositions)?,
        feeling_names: by_key(
            "names.feelings",
            &Feeling::ALL.map(Feeling::key),
            raw.names.feelings,
        )?,
        own_home: raw.own_home,
        birth: sources,
        plasticity,
        appraisal: appraisals::tuning(&raw.appraisal)?,
        view: sight::sight(raw.view, &appraisals)?,
        appraisals,
        memory: memories::keeping(&raw.memory)?,
        bends: memories::bends(raw.bends)?,
        marked: memories::marked(raw.marked)?,
        stress: strain::strain(raw.stress)?,
        crises: crises::crises(raw.crises)?,
        mourning: mourning::mourning(raw.mourning)?,
    })
}

/// The entries of `map` in the order of `keys`: every key once, and nothing else.
fn by_key<T: Default, const N: usize>(
    field: &str,
    keys: &[&str; N],
    mut map: BTreeMap<String, T>,
) -> Result<[T; N], String> {
    if let Some(key) = keys.iter().find(|key| !map.contains_key(**key)) {
        return Err(format!("{field}.{key}: missing"));
    }
    let entries = keys.map(|key| map.remove(key).unwrap_or_default());
    match map.keys().next() {
        Some(key) => Err(format!("{field}.{key}: unknown")),
        None => Ok(entries),
    }
}

/// A `Disposition` by its id in the data.
fn disposition(name: &str) -> Option<Disposition> {
    Disposition::ALL.into_iter().find(|side| side.key() == name)
}

/// `trait:<name>`, `value:<name>` or `gene:<index>`.
fn source(name: &str) -> Option<Source> {
    let place = |names: &[&str], id: &str| names.iter().position(|name| *name == id);
    match name.split_once(':')? {
        ("trait", id) => place(&TRAITS, id).map(Source::Trait),
        ("value", id) => place(&VALUES, id).map(Source::Value),
        ("gene", index) => {
            let index = index.parse().ok()?;
            (index < GENES).then_some(Source::Gene(index))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
