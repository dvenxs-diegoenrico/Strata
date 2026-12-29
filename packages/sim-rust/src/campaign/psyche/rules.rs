//! The layer's data (`data/people/psyche.json`), checked when it is first read. A bad file is our
//! mistake, not the player's, so it stops the program and names the field.
use super::{Disposition, Feeling};
use crate::campaign::rules::{TRAITS, VALUES};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

mod appraisals;
mod memories;
mod sight;
mod strain;
mod weights;
pub(super) use appraisals::{Blow, Candidate, Entry, Subject, Tuning, MOST_KINDS, USED};
pub(super) use memories::Bend;
pub(super) use sight::{About, Lines, Sight};
pub(super) use strain::{Breaking, Level, Tilts};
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
    character: RawCharacter,
    appraisal: appraisals::RawTuning,
    appraisals: Vec<appraisals::RawEntry>,
    memory: memories::RawMemory,
    bends: memories::RawBends,
    marked: memories::RawMarked,
    stress: strain::RawStress,
    crises: strain::RawCrises,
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
    pub(super) crises: strain::Crises,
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
    Ok(Rules {
        disposition_names: by_key("names.dispositions", &dispositions, raw.names.dispositions)?,
        feeling_names: by_key(
            "names.feelings",
            &Feeling::ALL.map(Feeling::key),
            raw.names.feelings,
        )?,
        birth: sources,
        plasticity,
        appraisal: appraisals::tuning(&raw.appraisal)?,
        view: sight::sight(raw.view, &appraisals)?,
        appraisals,
        memory: memories::keeping(&raw.memory)?,
        bends: memories::bends(raw.bends)?,
        marked: memories::marked(raw.marked)?,
        stress: strain::strain(raw.stress)?,
        crises: strain::crises(raw.crises)?,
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
mod tests {
    use super::*;

    const TEXT: &str = include_str!("../../../../../data/people/psyche.json");

    #[test]
    fn a_source_is_a_place_in_a_life() {
        assert_eq!(source("trait:riskAppetite"), Some(Source::Trait(5)));
        assert_eq!(source("value:faith"), Some(Source::Value(3)));
        assert_eq!(source("gene:2"), Some(Source::Gene(2)));
        for wrong in ["faith", "trait:faith", "value:", "gene:7", "gene:x"] {
            assert_eq!(source(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_bad_file_is_refused_by_the_name_of_its_field() {
        assert!(parse(TEXT).is_ok());
        for (from, to, field) in [
            ("value:faith\": 180", "value:fe\": 180", "devotion.value:fe"),
            (
                "\"value:faith\": 180",
                "\"value:faith\": 1800",
                "devotion.value:faith",
            ),
            (
                "\"devotion\": {",
                "\"piety\": {",
                "character.birth.devotion",
            ),
            ("\"envy\": ", "\"spite\": ", "names.feelings.envy"),
            ("[0, 200]", "[1, 200]", "character.plasticity"),
            ("[12, 130]", "[6, 130]", "character.plasticity"),
            ("\"plasticity\"", "\"plastic\"", "plastic"),
            ("\"floor\": 40", "\"floor\": 140", "appraisal.floor"),
            ("\"rival\": -50", "\"rival\": 50", "appraisal.rival"),
            (
                "\"kind\": \"Birth\"",
                "\"kind\": \"Born\"",
                "appraisals.Born",
            ),
            (
                "\"kind\": \"Fire\"",
                "\"kind\": \"Flood\"",
                "Flood: listed twice",
            ),
            (
                "\"kind\": \"Rumor\", \"subject\": \"last\"",
                "\"kind\": \"Rumor\", \"subject\": \"second\"",
                "appraisals.Rumor.subject",
            ),
            ("\"War\": [", "\"Wars\": [", "appraisals.Death.ifCause.Wars"),
            ("\"group\"]", "\"rich\"]", "appraisals.Death.ifCause.War"),
            (
                "\"rival\": { \"feel\": \"envy\", \"amount\": 20",
                "\"foe\": { \"feel\": \"envy\", \"amount\": 20",
                "appraisals.Marriage.reach.foe",
            ),
            (
                "\"feel\": \"envy\", \"amount\": 20",
                "\"feel\": \"spite\", \"amount\": 20",
                "appraisals.Marriage.reach.rival",
            ),
            (
                "\"amount\": 160",
                "\"amount\": 260",
                "appraisals.Death.reach.household.amount",
            ),
            (
                "\"ease\": { \"feel\": \"grief\"",
                "\"ease\": { \"feel\": \"sorrow\"",
                "appraisals.Funeral.reach.subject.ease",
            ),
            (
                "\"rank6\": {",
                "\"rank7\": {",
                "appraisals.Career.reach.subject.marks.rank7: no such mark",
            ),
            (
                "\"betrayal\": { \"feel\": 175",
                "\"betrayal\": { \"feel\": 1750",
                "appraisal.betrayal.feel",
            ),
            (
                "; {nombre} era {lazo}",
                "; {nombre}",
                "view.lines.betrayed: {lazo} missing",
            ),
            ("\"sibling\": [", "\"cousin\": [", "view.ties.sibling"),
            ("\"most\": 12", "\"most\": 0", "memory.most"),
            ("\"step\": 20", "\"step\": 2", "appraisal.step"),
            (
                "\"hardenedAfter\": 3",
                "\"hardenedAfter\": 16",
                "bends.hardenedAfter",
            ),
            (
                "\"woundPercent\": 50",
                "\"woundPercent\": 150",
                "memory.woundPercent",
            ),
            (
                "\"feel\": [\"guilt\"]",
                "\"feel\": [\"regret\"]",
                "bends.rows[",
            ),
            (
                "\"kind\": \"Hunger\", \"before\"",
                "\"kind\": \"Thirst\", \"before\"",
                "no such kind of event as Thirst",
            ),
            ("\"share\": 50", "\"share\": 150", "proud.share"),
            (
                "\"more\": [\"más ambicioso\"",
                "\"most\": [\"más ambicioso\"",
                "most",
            ),
            (
                "\"ambition\": { \"more\"",
                "\"drive\": { \"more\"",
                "marked.words.ambition",
            ),
            ("\"grief\": 3,", "\"grief\": 0,", "stress.fadePerWeek.grief"),
            ("\"tiltPer\": 64", "\"tiltPer\": 0", "stress.tiltPer"),
            ("\"copeFrom\": 300", "\"copeFrom\": 3000", "stress.copeFrom"),
            ("\"fromAge\": 13, ", "", "missing field `fromAge`"),
            ("\"base\": 500", "\"base\": 5000", "crises.base"),
            (
                "\"envy\": { \"work\": 3",
                "\"envy\": { \"toil\": 3",
                "stress.tilts.envy.toil",
            ),
            (
                "\"pull\": { \"devotion\": 100 }",
                "\"pull\": { \"piety\": 100 }",
                "stress.coping.pray.pull.piety",
            ),
            ("\"withdraw\": {", "\"hide\": {", "stress.coping.withdraw"),
            (
                "{nombre} juró no perdonar a {otro}.",
                "{nombre} juró no perdonar.",
                "crises.kinds.vow.text",
            ),
            (
                "{nombre} se vino abajo.",
                "Alguien se vino abajo.",
                "crises.kinds.collapse.text",
            ),
            (
                "\"secondWind\": {",
                "\"newLife\": {",
                "crises.kinds.secondWind",
            ),
            (
                "{nombre} hizo las paces con {otro}.",
                "{nombre} hizo las paces.",
                "crises.kinds.reconciliation.text",
            ),
            (
                "\"secondWind\", \"collapse\"]",
                "\"collapse\", \"secondWind\"]",
                "crises.order: must end in collapse",
            ),
            (
                "\"order\": [\"lossOfFaith\", ",
                "\"order\": [",
                "crises: lossOfFaith must be listed once",
            ),
            (
                "[\"hardening\", \"acceptance\"]",
                "[\"forgetting\", \"acceptance\"]",
                "crises.endings",
            ),
            ("\"pride\": [0, 100]", "\"pride\": [100, 0]", "any.pride"),
            ("\"peace\": 20", "\"peace\": 0", "crises.peace"),
            ("\"grief\": \"el duelo\", ", "", "view.weighs.grief"),
            ("\"load\": [300, 500]", "\"load\": [500, 300]", "view.load"),
            ("[0, \"leve\"]", "[1, \"leve\"]", "view.strengths"),
            (
                "[\"hope\", \"grief\"]",
                "[\"hope\", \"sorrow\"]",
                "view.pulls",
            ),
            ("\"lean\": \"apoy", "\"trust\": \"apoy", "view.coping.lean"),
            (
                "\"pride\": { \"high\"",
                "\"ego\": { \"high\"",
                "view.traits.pride",
            ),
            (
                "\"fear\": { \"god\"",
                "\"fear\": { \"gods\"",
                "view.blamed.fear",
            ),
            (
                "\"Levy\": { \"own\"",
                "\"War\": { \"own\"",
                "view.about.Levy",
            ),
            (
                "\"Levy\": { \"own\"",
                "\"Tax\": { \"own\"",
                "view.about.Tax",
            ),
            (
                "\"now\": \"Ahora: {texto}.\"",
                "\"now\": \"Ahora.\"",
                "view.lines.now: {texto} missing",
            ),
            (
                "; puede más: {gana}\"",
                "\"",
                "view.lines.sides: {gana} missing",
            ),
            (
                "desde {texto}",
                "desde",
                "view.lines.since: {texto} missing",
            ),
            ("año {año}", "año", "view.lines.when: {año} missing"),
            (
                "por la boda de {nombre} y {otro}",
                "por la boda de {nombre}",
                "view.about.Marriage.other: {otro} missing",
            ),
            (
                "por haber robado a {nombre}",
                "por haber robado",
                "view.about.Crime.fault: {nombre} missing",
            ),
            (
                "por el hambre de {nombre}",
                "por el hambre de otro",
                "view.about.Hunger.other: {nombre} missing",
            ),
            (
                "\"from\": 16, \"before\": 45, \"temper\": { \"belonging\": [128",
                "\"from\": 45, \"before\": 45, \"temper\": { \"belonging\": [128",
                "from: under before",
            ),
            (
                "\"-2\": { \"own\": \"por el puesto",
                "\"-3\": { \"own\": \"por el puesto",
                "view.about.Career.tones.-3: nothing is told in that tone",
            ),
            (
                "contra {nombre}",
                "contra {nombre} {motivo}",
                "view.blamed.anger.person: {motivo}",
            ),
            (
                "\"built\": \"que se ha ido acumulando con el tiempo\"",
                "\"built\": \" \"",
                "view.lines.built: empty",
            ),
            (
                "\"built\": \"que se fue acumulando con el tiempo\"",
                "\"built\": \"\"",
                "view.gone.built: empty",
            ),
            (
                "\"wronged\": \"por el robo\"",
                "\"wronged\": \"\"",
                "view.about.Justice.wronged: empty",
            ),
            (
                "contra {nombre}",
                "contra alguien",
                "view.blamed.anger.person: {nombre} missing",
            ),
        ] {
            assert!(TEXT.contains(from), "{from}");
            let error = parse(&TEXT.replace(from, to)).unwrap_err();
            assert!(error.contains(field), "{field}: {error}");
        }
    }
}
