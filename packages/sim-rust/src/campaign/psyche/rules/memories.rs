//! What people keep of what they lived, and how it bends them (`memory`, `bends` and `marked` in
//! the data).
use super::super::reach::Role;
use super::super::{Disposition, Feeling};
use super::appraisals::{candidates, event_kind, feeling, Candidate, USED};
use super::{by_key, disposition};
use crate::campaign::EventKind;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Per 100 of weight. The limit keeps every sum far from overflowing.
const MAX_BEND: i32 = 100;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawMemory {
    keep_from: u8,
    most: usize,
    most_for_life: usize,
    fade_weeks: u32,
    formative_before: u32,
    formative_from: u8,
    again_percent: u32,
    wound_from: u8,
    wound_percent: u32,
    opinion_per: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawBends {
    proud_from: u8,
    hardened_after: u8,
    rows: Vec<RawBend>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawBend {
    #[serde(default)]
    feel: Vec<String>,
    #[serde(default)]
    blame: Vec<String>,
    kind: Option<String>,
    #[serde(default)]
    who: Vec<String>,
    before: Option<u32>,
    #[serde(default)]
    betrayed: bool,
    #[serde(default)]
    first: bool,
    from: Option<u32>,
    #[serde(default)]
    temper: BTreeMap<String, [u8; 2]>,
    leans: Option<[String; 2]>,
    alone: Option<bool>,
    #[serde(default)]
    hard: bool,
    #[serde(default)]
    again: bool,
    bend: BTreeMap<String, i32>,
    proud: Option<RawProud>,
    #[serde(default)]
    hardened: BTreeMap<String, i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawProud {
    share: u32,
    bend: BTreeMap<String, i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawMarked {
    from: u8,
    words: BTreeMap<String, RawWords>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawWords {
    more: [String; 2],
    less: [String; 2],
}

#[derive(Debug)]
pub(in super::super) struct Keeping {
    /// The least amount that is remembered, and how many memories a person has room for.
    pub(in super::super) keep_from: u8,
    pub(in super::super) most: usize,
    /// How many of them can be for life, unless childhood left more.
    pub(in super::super) most_for_life: usize,
    /// Weeks a memory takes to lose one of weight.
    pub(in super::super) fade_weeks: u32,
    /// The age under which, and the weight from which, a memory is for life.
    pub(in super::super) formative_before: u32,
    pub(in super::super) formative_from: u8,
    /// How much of a repetition the memory it renews gains, in percent.
    pub(in super::super) again_percent: u32,
    /// The weight from which a memory is a wound, and how much of it one like it brings back.
    pub(in super::super) wound_from: u8,
    pub(in super::super) wound_percent: u32,
    /// The amount that moves an opinion by one.
    pub(in super::super) opinion_per: u8,
}

/// Per 100 of weight, by disposition.
pub(in super::super) type Pull = Vec<(Disposition, i32)>;

/// What a memory does to the character of whoever forms it, when all it asks for is so.
#[derive(Debug)]
pub(in super::super) struct Bend {
    /// Any, when empty; and the same for blame.
    pub(in super::super) feel: Vec<Feeling>,
    pub(in super::super) blame: Vec<Candidate>,
    pub(in super::super) kind: Option<EventKind>,
    /// Who they were in it; anyone, when empty.
    pub(in super::super) who: Vec<Role>,
    /// Only under this age.
    pub(in super::super) before: Option<u32>,
    /// Only by somebody dear.
    pub(in super::super) betrayed: bool,
    /// Only for the first of the kind that they remember, or for their first child.
    pub(in super::super) first: bool,
    /// Only from this age.
    pub(in super::super) from: Option<u32>,
    /// Only for whoever was born with each of these between its two levels, both included. What
    /// life has made of them since does not count: two births cannot tip an island one way.
    pub(in super::super) temper: Vec<(Disposition, [u8; 2])>,
    /// Only for whoever was born with more of the first than of the second.
    pub(in super::super) leans: Option<[Disposition; 2]>,
    /// Only for whoever had nobody then, or only for whoever had.
    pub(in super::super) alone: Option<bool>,
    /// Only in a hard time (`Mark::Hard`).
    pub(in super::super) hard: bool,
    /// Also when it renews a memory they had, by what it adds to it.
    pub(in super::super) again: bool,
    pub(in super::super) bend: Pull,
    /// For the proud: this share of `bend`, in percent, and this besides.
    pub(in super::super) proud: Option<(u32, Pull)>,
    /// Instead of `bend`, for whoever has come through several of the kind. Empty for no change.
    pub(in super::super) hardened: Pull,
}

#[derive(Debug)]
pub(in super::super) struct Bends {
    pub(in super::super) proud_from: u8,
    pub(in super::super) hardened_after: u8,
    pub(in super::super) rows: Vec<Bend>,
}

/// When a change of character is told, and in what words.
#[derive(Debug)]
pub(in super::super) struct Marked {
    /// How far from birth.
    pub(in super::super) from: u8,
    /// By disposition: [grown, shrunk], each [of a man, of a woman].
    pub(in super::super) words: [[[String; 2]; 2]; 12],
}

pub(super) fn keeping(raw: &RawMemory) -> Result<Keeping, String> {
    if !(1..=255).contains(&raw.most) {
        return Err("memory.most: from 1 to 255".into());
    }
    if raw.most_for_life >= raw.most {
        return Err("memory.mostForLife: fewer than memory.most".into());
    }
    if raw.fade_weeks == 0 || raw.opinion_per == 0 {
        return Err("memory.fadeWeeks, memory.opinionPer: at least 1".into());
    }
    if raw.again_percent > 100 || raw.wound_percent > 100 {
        return Err("memory.againPercent, memory.woundPercent: percents up to 100".into());
    }
    Ok(Keeping {
        keep_from: raw.keep_from.max(1),
        most: raw.most,
        most_for_life: raw.most_for_life,
        fade_weeks: raw.fade_weeks,
        formative_before: raw.formative_before,
        formative_from: raw.formative_from,
        again_percent: raw.again_percent,
        wound_from: raw.wound_from,
        wound_percent: raw.wound_percent,
        opinion_per: raw.opinion_per,
    })
}

pub(super) fn bends(raw: RawBends) -> Result<Bends, String> {
    if raw.hardened_after > USED {
        return Err(format!("bends.hardenedAfter: {USED} at most"));
    }
    let rows = raw.rows.into_iter().enumerate();
    Ok(Bends {
        proud_from: raw.proud_from,
        hardened_after: raw.hardened_after,
        rows: rows
            .map(|(i, row)| bend(&format!("bends.rows[{i}]"), row))
            .collect::<Result<_, _>>()?,
    })
}

fn bend(field: &str, raw: RawBend) -> Result<Bend, String> {
    let kind = raw.kind.map(|name| {
        event_kind(&name).ok_or(format!("{field}.kind: no such kind of event as {name}"))
    });
    let who = raw.who.iter().map(|name| {
        let mut all = Role::ALL.into_iter();
        let role = all.find(|role| role.key() == name);
        role.ok_or(format!("{field}.who: nobody is {name}"))
    });
    let feel = raw.feel.iter().map(|name| feeling(field, name));
    if let Some((from, before)) = raw.from.zip(raw.before) {
        if from >= before {
            return Err(format!("{field}.from: under before, or it fits nobody"));
        }
    }
    let proud = raw.proud.map(|proud| {
        if proud.share > 100 {
            return Err(format!("{field}.proud.share: a percent up to 100"));
        }
        Ok((proud.share, pull(&format!("{field}.proud"), proud.bend)?))
    });
    let side =
        |name: &String| disposition(name).ok_or(format!("{field}: no disposition is {name}"));
    let temper = raw.temper.iter().map(|(name, levels)| {
        if levels[0] > levels[1] {
            return Err(format!("{field}.temper.{name}: two levels, rising"));
        }
        Ok((side(name)?, *levels))
    });
    let leans = raw.leans.as_ref().map(|[one, other]| {
        if one == other {
            return Err(format!("{field}.leans: two dispositions"));
        }
        Ok([side(one)?, side(other)?])
    });
    Ok(Bend {
        feel: feel.collect::<Result<_, _>>()?,
        blame: candidates(&format!("{field}.blame"), &raw.blame)?,
        kind: kind.transpose()?,
        who: who.collect::<Result<_, _>>()?,
        before: raw.before,
        betrayed: raw.betrayed,
        first: raw.first,
        from: raw.from,
        temper: temper.collect::<Result<_, _>>()?,
        leans: leans.transpose()?,
        alone: raw.alone,
        hard: raw.hard,
        again: raw.again,
        bend: pull(&format!("{field}.bend"), raw.bend)?,
        proud: proud.transpose()?,
        hardened: pull(&format!("{field}.hardened"), raw.hardened)?,
    })
}

pub(super) fn pull(field: &str, raw: BTreeMap<String, i32>) -> Result<Pull, String> {
    raw.into_iter()
        .map(|(name, per_100)| {
            let disposition =
                disposition(&name).ok_or(format!("{field}.{name}: no such disposition"))?;
            if per_100.abs() > MAX_BEND {
                return Err(format!("{field}.{name}: {per_100} out of range"));
            }
            Ok((disposition, per_100))
        })
        .collect()
}

pub(super) fn marked(raw: RawMarked) -> Result<Marked, String> {
    if raw.from == 0 {
        return Err("marked.from: at least 1".into());
    }
    let keys = Disposition::ALL.map(Disposition::key);
    Ok(Marked {
        from: raw.from,
        words: by_key("marked.words", &keys, raw.words)?.map(|words| [words.more, words.less]),
    })
}
