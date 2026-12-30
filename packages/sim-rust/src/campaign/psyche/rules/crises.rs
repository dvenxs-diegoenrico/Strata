//! What breaks people and the mark it leaves (`crises` in the data).
use super::super::crises::Crisis;
use super::super::stress::MOST;
use super::super::Disposition;
use super::memories::{pull, Pull};
use super::{by_key, disposition};
use serde::Deserialize;
use std::collections::BTreeMap;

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
