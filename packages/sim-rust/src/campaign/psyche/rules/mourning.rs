//! How people mourn (`mourning.rs`, `extremes.rs`, `worst.rs`), as the data says it.
use super::super::extremes::Extreme;
use super::super::mourning::Course;
use super::super::reach::Role;
use super::super::ties::Tie;
use super::super::{Disposition, Feeling};
use super::appraisals::{event_kind, feeling};
use super::strain::{tilts, Tilts};
use super::{by_key, disposition};
use crate::calendar::DAYS_PER_WEEK;
use crate::campaign::{DeathCause, EventKind};
use serde::Deserialize;
use std::collections::BTreeMap;

const MAX_PART: i32 = 200;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawMourning {
    from_age: u32,
    friend_from: i8,
    sum: RawSum,
    recovers_from: i32,
    long_from: i32,
    losses_days: u32,
    fade: BTreeMap<String, u32>,
    settles_at: u8,
    long_weeks: u32,
    faded_under: u8,
    years: u32,
    faded_years: u32,
    lift_after_days: u32,
    lifts: Vec<RawLift>,
    extremes: RawExtremes,
    worst: RawWorst,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawSum {
    resilience: i32,
    belonging: i32,
    opinion: i32,
    unknown: i32,
    alone: i32,
    sudden: i32,
    sudden_causes: Vec<String>,
    loss: i32,
    ties: BTreeMap<String, i32>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawLift {
    kind: String,
    feel: String,
    who: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawExtremes {
    from_age: u32,
    after_days: u32,
    culprits: Vec<String>,
    anger: u8,
    faith_from: u8,
    cools: i8,
    drains: u32,
    vow: String,
    kinds: BTreeMap<String, RawExtreme>,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawExtreme {
    #[serde(default)]
    from: BTreeMap<String, u8>,
    #[serde(default)]
    up_to: BTreeMap<String, u8>,
    #[serde(default)]
    tilt: BTreeMap<String, i32>,
    text: String,
    end: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawWorst {
    from_age: u32,
    after_days: u32,
    collapses: u8,
    warn_days: u32,
    stays_from: u32,
    good_from: i8,
    load: u32,
    company: RawCompany,
    stayed: String,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawCompany {
    visits: u32,
    within_days: u32,
}

#[derive(Debug)]
pub(in super::super) struct Mourning {
    /// The age from which a loss takes a course.
    pub(in super::super) from_age: u32,
    /// The opinion from which a friend is close enough to be mourned.
    pub(in super::super) friend_from: i8,
    pub(in super::super) sum: Sum,
    pub(in super::super) recovers_from: i32,
    pub(in super::super) long_from: i32,
    /// How long a loss counts as one of the last ones.
    pub(in super::super) losses_days: u32,
    /// The percent of the usual a loss fades in a week, for those who hold up and who recover.
    pub(in super::super) fade: [u32; 2],
    /// What the first blow of a long mourning eases to, at the ordinary pace.
    pub(in super::super) settles_at: u8,
    /// From there it loses one point every so many weeks.
    pub(in super::super) long_weeks: u32,
    /// A long mourning is over after so many years, or from `faded_years` on when so little is left
    /// of it.
    pub(in super::super) faded_under: u8,
    pub(in super::super) faded_years: u32,
    pub(in super::super) years: u32,
    /// Nothing consoles before so many days.
    pub(in super::super) lift_after: u32,
    pub(in super::super) lifts: Vec<Lift>,
    pub(in super::super) extreme_age: u32,
    pub(in super::super) extreme_after: u32,
    /// The kinds of event whose people are behind the deaths that come of it.
    pub(in super::super) culprits: Vec<EventKind>,
    /// The least anger of whoever lives for their blame.
    pub(in super::super) anger: u8,
    /// The devotion that can still be lost.
    pub(in super::super) faith_from: u8,
    /// How much colder whoever shuts themselves away grows, and whoever blames their ruler.
    pub(in super::super) cools: i8,
    /// The percent of the usual that eases in whoever cannot stop.
    pub(in super::super) drains: i32,
    /// How a vow over a death is told.
    pub(in super::super) vow: String,
    /// By `Extreme`.
    pub(in super::super) extremes: [Way; Extreme::ALL.len()],
    pub(in super::super) worst: Worst,
}

/// What the course of a loss is added up from.
#[derive(Debug)]
pub(in super::super) struct Sum {
    /// Percents of how far from the ordinary they were born.
    pub(in super::super) resilience: i32,
    pub(in super::super) belonging: i32,
    /// A percent of what they thought of the dead, or of `unknown` when they thought nothing.
    pub(in super::super) opinion: i32,
    pub(in super::super) unknown: i32,
    pub(in super::super) alone: i32,
    pub(in super::super) sudden: i32,
    pub(in super::super) sudden_causes: Vec<DeathCause>,
    /// For each other loss of the last years, up to three.
    pub(in super::super) loss: i32,
    /// By `Tie`.
    pub(in super::super) ties: [i32; Tie::ALL.len()],
}

/// News that begins to lift a mourning.
#[derive(Debug)]
pub(in super::super) struct Lift {
    pub(in super::super) kind: EventKind,
    pub(in super::super) feel: Feeling,
    pub(in super::super) who: Vec<Role>,
}

/// An extreme: whom it is for, what it does to their weeks, and how it and its end are told.
#[derive(Debug)]
pub(in super::super) struct Way {
    from: Vec<(Disposition, u8)>,
    up_to: Vec<(Disposition, u8)>,
    pub(in super::super) tilt: Tilts,
    pub(in super::super) text: String,
    pub(in super::super) end: String,
}

impl Way {
    pub(in super::super) fn suits(&self, character: &[u8; 12]) -> bool {
        self.from
            .iter()
            .all(|&(side, by)| character[side as usize] >= by)
            && self
                .up_to
                .iter()
                .all(|&(side, by)| character[side as usize] <= by)
    }
}

/// What it takes to reach the rarest end, and what keeps almost everyone from it.
#[derive(Debug)]
pub(in super::super) struct Worst {
    pub(in super::super) from_age: u32,
    pub(in super::super) after: u32,
    pub(in super::super) collapses: u8,
    /// How long their page says it beforehand.
    pub(in super::super) warn_days: u32,
    /// The age from which somebody can stay with them.
    pub(in super::super) stays_from: u32,
    /// Whoever thinks less of them than this does not stay, whatever they are to them.
    pub(in super::super) good_from: i8,
    /// In how many weeks somebody has to have been with them to be enough, and the most days there
    /// can be from one time to the next.
    pub(in super::super) visits: u32,
    pub(in super::super) visits_within: u32,
    /// The percent left of what they carried when somebody stays.
    pub(in super::super) load: u32,
    pub(in super::super) stayed: String,
    pub(in super::super) text: String,
}

pub(super) fn mourning(raw: RawMourning) -> Result<Mourning, String> {
    let ties = Tie::ALL.map(Tie::key);
    let sum = Sum {
        resilience: raw.sum.resilience,
        belonging: raw.sum.belonging,
        opinion: raw.sum.opinion,
        unknown: raw.sum.unknown,
        alone: raw.sum.alone,
        sudden: raw.sum.sudden,
        sudden_causes: causes(&raw.sum.sudden_causes)?,
        loss: raw.sum.loss,
        ties: by_key("mourning.sum.ties", &ties, raw.sum.ties)?,
    };
    let parts = [
        sum.resilience,
        sum.belonging,
        sum.opinion,
        sum.unknown,
        sum.alone,
        sum.sudden,
        sum.loss,
    ];
    if parts
        .iter()
        .chain(&sum.ties)
        .any(|part| part.abs() > MAX_PART)
    {
        return Err(format!("mourning.sum: from -{MAX_PART} to {MAX_PART}"));
    }
    if raw.recovers_from >= raw.long_from {
        return Err("mourning.recoversFrom: under longFrom".into());
    }
    if raw.settles_at <= raw.faded_under {
        return Err("mourning.settlesAt: over fadedUnder, or none lasts".into());
    }
    if raw.long_weeks == 0 {
        return Err("mourning.longWeeks: at least 1".into());
    }
    if raw.faded_years < 3 || raw.years < raw.faded_years {
        return Err("mourning.fadedYears: at least 3, and no more than years".into());
    }
    if raw.extremes.cools < 1 {
        return Err("mourning.extremes.cools: at least 1".into());
    }
    let drains = i32::try_from(raw.extremes.drains).ok();
    let drains = drains.filter(|by| (0..100).contains(by));
    let drains = drains.ok_or("mourning.extremes.drains: under 100, or they do not wear out")?;
    let mut lifts = Vec::new();
    for lift in raw.lifts {
        let field = format!("mourning.lifts.{}", lift.kind);
        let who = lift.who.iter().map(|name| {
            let role = Role::ALL.into_iter().find(|role| role.key() == name);
            role.ok_or(format!("{field}.who: no such role as {name}"))
        });
        lifts.push(Lift {
            kind: event_kind(&lift.kind).ok_or(format!("{field}: no such kind of event"))?,
            feel: feeling(&field, &lift.feel)?,
            who: who.collect::<Result<_, _>>()?,
        });
    }
    if lifts.len() != 3 {
        return Err("mourning.lifts: three, as they are counted".into());
    }
    let culprits = raw.extremes.culprits.iter().map(|name| {
        event_kind(name).ok_or(format!(
            "mourning.extremes.culprits: no such kind as {name}"
        ))
    });
    let keys = Extreme::ALL.map(Extreme::key);
    let rows = by_key("mourning.extremes.kinds", &keys, raw.extremes.kinds)?;
    let mut extremes = Vec::with_capacity(keys.len());
    for (key, row) in keys.iter().zip(rows) {
        let field = format!("mourning.extremes.kinds.{key}");
        for text in [&row.text, &row.end] {
            both_named(&field, text)?;
        }
        extremes.push(Way {
            from: levels(&field, row.from)?,
            up_to: levels(&field, row.up_to)?,
            tilt: tilts(&field, row.tilt)?,
            text: row.text,
            end: row.end,
        });
    }
    let blame = &extremes[Extreme::Blame as usize].text;
    for (field, text) in [("vow", &raw.extremes.vow), ("kinds.blame.text", blame)] {
        both_named(field, text)?;
        if !text.contains("{culpable}") {
            return Err(format!("mourning.extremes.{field}: names nobody to blame"));
        }
    }
    let worst = raw.worst;
    both_named("mourning.worst.stayed", &worst.stayed)?;
    if !worst.text.contains("{nombre}") {
        return Err("mourning.worst.text: says nobody's name".into());
    }
    if worst.from_age < 18 || worst.warn_days < 84 || worst.load > 100 {
        return Err(
            "mourning.worst: only adults, twelve weeks beforehand, and a load up to 100".into(),
        );
    }
    let company = &worst.company;
    if company.visits < 2 || company.visits * DAYS_PER_WEEK > worst.warn_days / 2 {
        return Err("mourning.worst.company: more than once, and in half of those weeks".into());
    }
    if company.within_days < DAYS_PER_WEEK {
        return Err("mourning.worst.company: a week at least from one time to the next".into());
    }
    let courses = [(Course::HoldsUp, "holdsUp"), (Course::Recovers, "recovers")];
    Ok(Mourning {
        from_age: raw.from_age,
        friend_from: raw.friend_from,
        sum,
        recovers_from: raw.recovers_from,
        long_from: raw.long_from,
        losses_days: raw.losses_days,
        fade: by_key("mourning.fade", &courses.map(|(_, key)| key), raw.fade)?,
        settles_at: raw.settles_at,
        long_weeks: raw.long_weeks,
        faded_under: raw.faded_under,
        faded_years: raw.faded_years,
        years: raw.years,
        lift_after: raw.lift_after_days,
        lifts,
        extreme_age: raw.extremes.from_age,
        extreme_after: raw.extremes.after_days,
        culprits: culprits.collect::<Result<_, String>>()?,
        anger: raw.extremes.anger,
        faith_from: raw.extremes.faith_from,
        cools: raw.extremes.cools,
        drains,
        vow: raw.extremes.vow,
        extremes: extremes.try_into().expect("one for each"),
        worst: Worst {
            from_age: worst.from_age,
            after: worst.after_days,
            collapses: worst.collapses,
            warn_days: worst.warn_days,
            visits: worst.company.visits,
            visits_within: worst.company.within_days,
            stays_from: worst.stays_from,
            good_from: worst.good_from,
            load: worst.load,
            stayed: worst.stayed,
            text: worst.text,
        },
    })
}

fn both_named(field: &str, text: &str) -> Result<(), String> {
    if text.contains("{nombre}") && text.contains("{otro}") {
        return Ok(());
    }
    Err(format!("{field}: names only one of the two"))
}

fn levels(field: &str, raw: BTreeMap<String, u8>) -> Result<Vec<(Disposition, u8)>, String> {
    let level = |(name, by): (String, u8)| {
        let side = disposition(&name).ok_or(format!("{field}.{name}: no such disposition"))?;
        Ok((side, by))
    };
    raw.into_iter().map(level).collect()
}

fn causes(names: &[String]) -> Result<Vec<DeathCause>, String> {
    let cause = |name: &String| {
        Ok(match name.as_str() {
            "accident" => DeathCause::Accident,
            "childbirth" => DeathCause::Childbirth,
            "war" => DeathCause::War,
            _ => {
                return Err(format!(
                    "mourning.sum.suddenCauses: no such cause as {name}"
                ))
            }
        })
    };
    names.iter().map(cause).collect()
}
