//! What feelings do to the week, how people cope and what breaks them (`stress` and `crises` in
//! the data).
use super::super::crises::Crisis;
use super::super::stress::{Coping, MOST};
use super::super::{Disposition, Feeling};
use super::appraisals::feeling;
use super::memories::{pull, Pull};
use super::{by_key, disposition};
use crate::campaign::Activity;
use serde::Deserialize;
use std::collections::BTreeMap;

/// The limits keep every sum far from overflowing.
const MAX_TILT: i32 = 100;
const MAX_PERCENT: i32 = 1_000;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawStress {
    fade_per_week: BTreeMap<String, u8>,
    comfort: RawComfort,
    lonely: RawLonely,
    burdens: RawBurdens,
    reliefs: RawReliefs,
    rest: RawRest,
    cope_from: u16,
    tilt_per: i32,
    tilts: BTreeMap<String, BTreeMap<String, i32>>,
    coping: BTreeMap<String, RawWay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawComfort {
    devotion: u8,
    fade: BTreeMap<String, u8>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawLonely {
    from_age: u32,
    friend: i8,
    per_week: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawBurdens {
    feel: Vec<String>,
    per: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawReliefs {
    feel: Vec<String>,
    per: i32,
    always: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawRest {
    activities: Vec<String>,
    pray_from: u8,
    amount: u8,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawWay {
    #[serde(default)]
    base: i32,
    pull: BTreeMap<String, i32>,
    tilt: BTreeMap<String, i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawCrises {
    from_age: u32,
    base: u16,
    per_resilience: u16,
    quiet_days: u32,
    collapse_weeks: u8,
    felt_from: u8,
    devout_from: u8,
    heavy_from: u8,
    peace: i8,
    mark: RawMark,
    order: Vec<String>,
    endings: Vec<String>,
    kinds: BTreeMap<String, RawCrisis>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawMark {
    collapse: u16,
    most: u16,
    blow_percent: u16,
    heavier: u16,
    calm_weeks: u32,
    calm: u16,
    dear: u16,
    hardened: u16,
}

/// What each collapse leaves in whoever goes through it.
#[derive(Debug)]
pub(in super::super) struct Scar {
    /// How much lower they break after each, and at most.
    pub(in super::super) collapse: u16,
    pub(in super::super) most: u16,
    /// The percent of it that the heaviness of a new blow goes down.
    pub(in super::super) blow_percent: u16,
    /// The percent more that all they feel weighs for each hundred worn away beyond one collapse.
    pub(in super::super) heavier: u16,
    /// What so many weeks without breaking give back, and with somebody dear at home.
    pub(in super::super) calm_weeks: u32,
    pub(in super::super) calm: u16,
    pub(in super::super) dear: u16,
    /// The percent of that for whoever hardened.
    pub(in super::super) hardened: u16,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCrisis {
    #[serde(default)]
    from: BTreeMap<String, u8>,
    #[serde(default)]
    any: BTreeMap<String, [u8; 2]>,
    #[serde(default)]
    from_age: u32,
    #[serde(default)]
    bend: BTreeMap<String, i32>,
    load: u32,
    text: String,
}

/// What a level is read from.
#[derive(Clone, Copy, Debug)]
pub(in super::super) enum Level {
    Of(Disposition),
    Felt(Feeling),
}

/// Added to the score of activities, by their place in `Activity::ALL`.
pub(in super::super) type Tilts = Vec<(usize, i32)>;

/// One way of coping: how strongly it draws someone (`base` and percents of levels), and to what.
#[derive(Debug)]
pub(in super::super) struct Way {
    pub(in super::super) base: i32,
    pub(in super::super) pull: Vec<(Level, i32)>,
    pub(in super::super) tilt: Tilts,
}

#[derive(Debug)]
pub(in super::super) struct Strain {
    /// By feeling: what it loses a week, and what more for those of a devotion of `comfort_from`.
    pub(in super::super) fade: [u8; 10],
    pub(in super::super) comfort_from: u8,
    pub(in super::super) comfort: [u8; 10],
    /// The age from which people can be lonely, the opinion that keeps them from it, and what
    /// each week adds.
    pub(in super::super) lonely_age: u32,
    pub(in super::super) friend: i8,
    pub(in super::super) lonely: u8,
    /// What adds to stress and what takes from it, each over its divisor, and what goes anyway.
    pub(in super::super) burdens: Vec<Feeling>,
    pub(in super::super) burden_per: i32,
    pub(in super::super) reliefs: Vec<Feeling>,
    pub(in super::super) relief_per: i32,
    pub(in super::super) always: i32,
    /// The activities that rest, praying for those of a devotion of `pray_from`, and by how much.
    pub(in super::super) restful: Vec<Activity>,
    pub(in super::super) pray_from: u8,
    pub(in super::super) rest: i32,
    pub(in super::super) cope_from: u16,
    pub(in super::super) tilt_per: i32,
    /// By feeling.
    pub(in super::super) tilts: [Tilts; 10],
    /// By `Coping`.
    pub(in super::super) coping: [Way; Coping::ALL.len()],
}

/// A kind of crisis: whom it is for, what it changes, and how it is told.
#[derive(Debug)]
pub(in super::super) struct Breaking {
    /// The least character it asks for, all of it; and at least one of these levels, if there are any.
    pub(in super::super) from: Vec<(Disposition, u8)>,
    pub(in super::super) any: Vec<(Disposition, [u8; 2])>,
    pub(in super::super) from_age: u32,
    /// The percent left of what they carried.
    pub(in super::super) load: u32,
    pub(in super::super) bend: Pull,
    pub(in super::super) text: String,
}

#[derive(Debug)]
pub(in super::super) struct Crises {
    /// The age from which people break.
    pub(in super::super) from_age: u32,
    pub(in super::super) base: u16,
    pub(in super::super) per_resilience: u16,
    pub(in super::super) quiet_days: u32,
    pub(in super::super) collapse_weeks: u8,
    /// The anger that is still resentment.
    pub(in super::super) felt_from: u8,
    /// The devotion from which they turn to God however they cope.
    pub(in super::super) devout_from: u8,
    /// How much a blow must stir that can break someone anew.
    pub(in super::super) heavy_from: u8,
    /// What they think of whoever they make their peace with.
    pub(in super::super) peace: i8,
    pub(in super::super) mark: Scar,
    /// The first that fits is what happens: anyone can go through the last. `endings` is what comes
    /// in place of one collapse too many.
    pub(in super::super) order: Vec<Crisis>,
    pub(in super::super) endings: Vec<Crisis>,
    /// By `Crisis`.
    pub(in super::super) kinds: [Breaking; Crisis::ALL.len()],
}

pub(super) fn strain(raw: RawStress) -> Result<Strain, String> {
    let feelings = Feeling::ALL.map(Feeling::key);
    let fade = by_key("stress.fadePerWeek", &feelings, raw.fade_per_week)?;
    if let Some(still) = fade.iter().position(|&by| by == 0) {
        return Err(format!(
            "stress.fadePerWeek.{}: at least 1",
            feelings[still]
        ));
    }
    let mut comfort = [0; 10];
    for (name, by) in raw.comfort.fade {
        comfort[feeling("stress.comfort.fade", &name)? as usize] = by;
    }
    if raw.tilt_per <= 0 || raw.burdens.per <= 0 || raw.reliefs.per <= 0 {
        return Err("stress.tiltPer, stress.burdens.per, stress.reliefs.per: at least 1".into());
    }
    if raw.cope_from > MOST {
        return Err("stress.copeFrom: more than anyone can carry".into());
    }
    let felt = |field: &str, names: &[String]| -> Result<Vec<Feeling>, String> {
        names.iter().map(|name| feeling(field, name)).collect()
    };
    let restful = raw.rest.activities.iter().map(|name| {
        activity(name).ok_or(format!(
            "stress.rest.activities: no such activity as {name}"
        ))
    });
    let mut feeling_tilts = [const { Vec::new() }; 10];
    let rows = by_key("stress.tilts", &feelings, raw.tilts)?;
    for ((tilt, row), key) in feeling_tilts.iter_mut().zip(rows).zip(feelings) {
        *tilt = tilts(&format!("stress.tilts.{key}"), row)?;
    }
    let ways = Coping::ALL.map(Coping::key);
    let mut coping = Vec::with_capacity(ways.len());
    for (key, way) in ways.iter().zip(by_key("stress.coping", &ways, raw.coping)?) {
        coping.push(draw(&format!("stress.coping.{key}"), way)?);
    }
    Ok(Strain {
        fade,
        comfort_from: raw.comfort.devotion,
        comfort,
        lonely_age: raw.lonely.from_age,
        friend: raw.lonely.friend,
        lonely: raw.lonely.per_week,
        burdens: felt("stress.burdens", &raw.burdens.feel)?,
        burden_per: raw.burdens.per,
        reliefs: felt("stress.reliefs", &raw.reliefs.feel)?,
        relief_per: raw.reliefs.per,
        always: raw.reliefs.always.into(),
        restful: restful.collect::<Result<_, _>>()?,
        pray_from: raw.rest.pray_from,
        rest: raw.rest.amount.into(),
        cope_from: raw.cope_from,
        tilt_per: raw.tilt_per,
        tilts: feeling_tilts,
        coping: coping.try_into().expect("one for each way"),
    })
}

fn draw(field: &str, raw: RawWay) -> Result<Way, String> {
    let pull = raw.pull.into_iter().map(|(name, percent)| {
        let field = format!("{field}.pull.{name}");
        let level = level(&name).ok_or(format!("{field}: neither a disposition nor a feeling"))?;
        if percent.abs() > MAX_PERCENT {
            return Err(format!("{field}: {percent} out of range"));
        }
        Ok((level, percent))
    });
    if raw.base.abs() > MAX_PERCENT {
        return Err(format!("{field}.base: {} out of range", raw.base));
    }
    Ok(Way {
        base: raw.base,
        pull: pull.collect::<Result<_, _>>()?,
        tilt: tilts(&format!("{field}.tilt"), raw.tilt)?,
    })
}

/// A `Level` by the id of its disposition or its feeling.
pub(super) fn level(name: &str) -> Option<Level> {
    let feeling = || Feeling::ALL.into_iter().find(|felt| felt.key() == name);
    disposition(name)
        .map(Level::Of)
        .or_else(|| feeling().map(Level::Felt))
}

pub(super) fn tilts(field: &str, raw: BTreeMap<String, i32>) -> Result<Tilts, String> {
    raw.into_iter()
        .map(|(name, weight)| {
            let activity = activity(&name).ok_or(format!("{field}.{name}: no such activity"))?;
            if weight.abs() > MAX_TILT {
                return Err(format!("{field}.{name}: {weight} out of range"));
            }
            Ok((activity as usize, weight))
        })
        .collect()
}

fn activity(name: &str) -> Option<Activity> {
    Activity::ALL
        .into_iter()
        .find(|activity| activity.key() == name)
}

pub(super) fn crises(raw: RawCrises) -> Result<Crises, String> {
    if raw.base > MOST || raw.per_resilience > 100 {
        return Err("crises.base, crises.perResilience: more than anyone can carry".into());
    }
    if raw.peace < 1 {
        return Err("crises.peace: at least 1".into());
    }
    let mark = raw.mark;
    if mark.most > raw.base
        || mark.collapse > mark.most
        || mark.blow_percent > 100
        || mark.heavier > 200
        || mark.hardened >= 100
    {
        return Err("crises.mark: no more than there is to lose".into());
    }
    if mark.calm_weeks == 0 || mark.calm == 0 || mark.dear < mark.calm {
        return Err("crises.mark: calm gives it back, and somebody dear sooner".into());
    }
    let keys = Crisis::ALL.map(Crisis::key);
    let mut kinds = Vec::with_capacity(keys.len());
    for (crisis, row) in Crisis::ALL
        .into_iter()
        .zip(by_key("crises.kinds", &keys, raw.kinds)?)
    {
        let field = format!("crises.kinds.{}", crisis.key());
        let named = !crisis.names_another() || row.text.contains("{otro}");
        if !row.text.contains("{nombre}") || !named {
            return Err(format!("{field}.text: says nobody's name"));
        }
        if row.load > 100 {
            return Err(format!("{field}.load: at most 100"));
        }
        let any = row.any.into_iter().map(|(name, [from, to])| {
            let side = disposition(&name).filter(|_| from <= to);
            let side = side.ok_or(format!("{field}.any.{name}: no such levels"))?;
            Ok((side, [from, to]))
        });
        let from = row.from.into_iter().map(|(name, level)| {
            let side =
                disposition(&name).ok_or(format!("{field}.from.{name}: no such disposition"))?;
            Ok((side, level))
        });
        kinds.push(Breaking {
            from: from.collect::<Result<_, String>>()?,
            any: any.collect::<Result<_, String>>()?,
            from_age: row.from_age,
            load: row.load,
            bend: pull(&format!("{field}.bend"), row.bend)?,
            text: row.text,
        });
    }
    let kinds: [Breaking; Crisis::ALL.len()] = kinds.try_into().expect("one for each kind");
    let list = |field: &str, names: &[String], last: Crisis| -> Result<Vec<Crisis>, String> {
        let crisis = |name: &String| Crisis::ALL.into_iter().find(|kind| kind.key() == name);
        let all: Option<Vec<Crisis>> = names.iter().map(crisis).collect();
        let all = all.ok_or(format!("crises.{field}: no such crisis"))?;
        let open = &kinds[last as usize];
        let anyone = open.from.is_empty() && open.any.is_empty() && open.from_age == 0;
        if all.last() != Some(&last) || !anyone {
            return Err(format!(
                "crises.{field}: must end in {}, open to anyone",
                last.key()
            ));
        }
        Ok(all)
    };
    let order = list("order", &raw.order, Crisis::Collapse)?;
    let endings = list("endings", &raw.endings, Crisis::Acceptance)?;
    let named = |crisis: &Crisis| {
        order
            .iter()
            .chain(&endings)
            .filter(|&of| of == crisis)
            .count()
    };
    if let Some(crisis) = Crisis::ALL.iter().find(|crisis| named(crisis) != 1) {
        return Err(format!("crises: {} must be listed once", crisis.key()));
    }
    Ok(Crises {
        from_age: raw.from_age,
        base: raw.base,
        per_resilience: raw.per_resilience,
        quiet_days: raw.quiet_days,
        collapse_weeks: raw.collapse_weeks,
        felt_from: raw.felt_from,
        devout_from: raw.devout_from,
        heavy_from: raw.heavy_from,
        peace: raw.peace,
        mark: Scar {
            collapse: mark.collapse,
            most: mark.most,
            blow_percent: mark.blow_percent,
            heavier: mark.heavier,
            hardened: mark.hardened,
            calm_weeks: mark.calm_weeks,
            calm: mark.calm,
            dear: mark.dear,
        },
        order,
        endings,
        kinds,
    })
}
