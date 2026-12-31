//! How people judge what happens to them (`appraisal` and `appraisals` in the data).
use super::super::reach::Role;
use super::super::Feeling;
use super::weights::{marks, percent, weighing, whole, Mark, RawWeighing, Weighing};
use crate::campaign::EventKind;
use serde::{de::value::StrDeserializer, Deserialize};
use std::collections::BTreeMap;

/// How often an event of a kind can come before it no longer matters how many more it does
/// (`appraise::Habits`).
pub(in super::super) const USED: u8 = 15;
/// How many kinds of event the data may judge, with the tones that are counted apart: each person
/// counts them all (`Mind::habits`).
pub(in super::super) const MOST_KINDS: usize = 44;
/// Feelings and what moves them stop here, so an amount above it is a mistake.
const MAX_AMOUNT: u32 = 255;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawTuning {
    step: u32,
    floor: u32,
    friend: i8,
    rival: i8,
    cause_steps: usize,
    god_accepted: u8,
    god_doubted: u8,
    betrayal: RawWeighing,
    hard_grief: u8,
    hard_hunger: u8,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawEntry {
    kind: String,
    #[serde(default)]
    tone: i8,
    subject: Option<String>,
    #[serde(default)]
    thanks: bool,
    #[serde(default)]
    last_answers: bool,
    /// Whoever it names and did not befall is only that, even at home with whom it befell.
    #[serde(default)]
    spares_named: bool,
    /// Nobody gets used to it with other news of the kind, but only with more of the same.
    #[serde(default)]
    counted_apart: bool,
    /// What it wears off with, when it is not with how often somebody has lived the kind.
    wears: Option<String>,
    #[serde(default)]
    if_cause: BTreeMap<String, Vec<String>>,
    reach: BTreeMap<String, RawEffect>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawEffect {
    feel: Option<String>,
    #[serde(default)]
    amount: u32,
    #[serde(default)]
    blame: Vec<String>,
    ease: Option<RawEase>,
    #[serde(default = "whole")]
    weigh: u32,
    #[serde(default)]
    apart: bool,
    for_life: Option<u8>,
    #[serde(default)]
    betrays: bool,
    #[serde(default)]
    marks: BTreeMap<String, RawWeighing>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawEase {
    feel: String,
    amount: u32,
}

#[derive(Clone, Debug)]
pub(in super::super) struct Tuning {
    /// What each repetition takes from a blow, and what it can never go under, in percent.
    pub(in super::super) step: u32,
    pub(in super::super) floor: u32,
    /// Opinions of the subject that make someone their friend or their rival.
    pub(in super::super) friend: i8,
    pub(in super::super) rival: i8,
    /// How many causes back a person looks for whom to blame.
    pub(in super::super) cause_steps: usize,
    /// What devotion gains when God's will is accepted, and doubt when it is not.
    pub(in super::super) god_accepted: u8,
    pub(in super::super) god_doubted: u8,
    /// What a blow is worth from somebody dear.
    pub(in super::super) betrayal: Weighing,
    /// The grief and the hunger that make a time hard.
    pub(in super::super) hard_grief: u8,
    pub(in super::super) hard_hunger: u8,
}

/// Which of an event's actors it happened to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Subject {
    First,
    Last,
    Each,
}

/// Who may be answerable, before anyone in particular is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Candidate {
    Myself,
    Person,
    Group,
    Ruler,
    God,
    Nobody,
}

/// What an event stirs in someone it reaches.
#[derive(Debug)]
pub(in super::super) struct Blow {
    pub(in super::super) feel: Feeling,
    pub(in super::super) amount: u8,
    /// Empty when the person looks for nobody: the feeling is the one listed.
    pub(in super::super) blame: Vec<Candidate>,
    /// What the memory weighs, in percent of the feeling: at 0 it is felt and never remembered.
    pub(in super::super) weigh: u32,
    /// A memory of its own among those of its kind.
    pub(in super::super) apart: bool,
    /// The weight from which it is remembered for life, at any age.
    pub(in super::super) for_life: Option<u8>,
    /// Whether it is a betrayal when whoever is blamed was dear.
    pub(in super::super) betrays: bool,
    pub(in super::super) marks: Vec<(Mark, Weighing)>,
}

#[derive(Debug, Default)]
pub(in super::super) struct Effect {
    pub(in super::super) blow: Option<Blow>,
    /// Taken from a feeling, with no judgement at all.
    pub(in super::super) ease: Option<(Feeling, u8)>,
}

/// What takes from a blow that comes again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Wears {
    /// How often they have lived its kind, by its place among those of the data: people get used to
    /// kinds, not to tones.
    Kind(usize),
    /// Nothing, and it can be remembered: it is always felt whole, and what it leaves in them is
    /// counted by its kind.
    Whole(usize),
    /// How many times the town had kept that very day (`anniversary.rs`), or laid that very table
    /// (`table.rs`).
    Day,
    /// Nothing: it is always whole.
    Never,
}

/// One kind of event, for one tone.
#[derive(Debug)]
pub(in super::super) struct Entry {
    pub(in super::super) kind: EventKind,
    /// 0 for the kinds that are always the same sort of news; 2 and -2 are a second sort of good
    /// and of bad news of the same kind, 3 and -3 a third, and -4 a fourth of bad.
    pub(in super::super) tone: i8,
    pub(in super::super) subject: Subject,
    pub(in super::super) thanks: bool,
    /// Whoever is answerable is the last of the event's people, and not the first.
    pub(in super::super) last_answers: bool,
    /// Whoever is named and is not the subject is never judged as their family or their friend.
    pub(in super::super) spares_named: bool,
    pub(in super::super) if_cause: Vec<(EventKind, Vec<Candidate>)>,
    /// By `Role`.
    pub(in super::super) reach: [Option<Effect>; Role::ALL.len()],
    pub(in super::super) wears: Wears,
}

impl Entry {
    pub(in super::super) fn reaches(&self, role: Role) -> bool {
        self.reach[role as usize].is_some()
    }

    /// Whether it befell this person, their town with them, or someone they know. What reaches
    /// people through whom it happened to is, for the rest of the town, a stranger's: only heard of.
    pub(in super::super) fn is_own_news(&self, role: Role) -> bool {
        role != Role::Town
            || !Role::ALL
                .into_iter()
                .any(|role| role != Role::Town && self.reaches(role))
    }
}

pub(super) fn tuning(raw: &RawTuning) -> Result<Tuning, String> {
    if raw.floor > 100 || raw.step > 100 {
        return Err("appraisal.step, appraisal.floor: percents up to 100".into());
    }
    if raw.step > 0 && raw.step * u32::from(USED) < 100 - raw.floor {
        return Err("appraisal.step: the floor takes more times than are counted".into());
    }
    if raw.rival >= 0 || raw.friend <= 0 {
        return Err("appraisal.friend, appraisal.rival: a friend is above 0, a rival under".into());
    }
    Ok(Tuning {
        step: raw.step,
        floor: raw.floor,
        friend: raw.friend,
        rival: raw.rival,
        cause_steps: raw.cause_steps,
        god_accepted: raw.god_accepted,
        god_doubted: raw.god_doubted,
        betrayal: weighing("appraisal.betrayal", &raw.betrayal)?,
        hard_grief: raw.hard_grief,
        hard_hunger: raw.hard_hunger,
    })
}

pub(super) fn entries(raw: Vec<RawEntry>) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<Entry> = Vec::with_capacity(raw.len());
    let mut kinds: Vec<(EventKind, Option<i8>)> = Vec::new();
    for row in raw {
        let field = format!("appraisals.{}", row.kind);
        let kind = event_kind(&row.kind).ok_or(format!("{field}: no such kind of event"))?;
        if !(-5..=7).contains(&row.tone) {
            return Err(format!("{field}.tone: from -5 to 7"));
        }
        if entries.iter().any(|e| e.kind == kind && e.tone == row.tone) {
            return Err(format!("{field}: listed twice"));
        }
        let subject = match row.subject.as_deref() {
            None | Some("first") => Subject::First,
            Some("last") => Subject::Last,
            Some("each") => Subject::Each,
            Some(_) => return Err(format!("{field}.subject: first, last or each")),
        };
        let mut if_cause = Vec::new();
        for (cause, blame) in row.if_cause {
            let field = format!("{field}.ifCause.{cause}");
            let cause = event_kind(&cause).ok_or(format!("{field}: no such kind of event"))?;
            if blame.is_empty() {
                return Err(format!("{field}: nobody to blame"));
            }
            if_cause.push((cause, candidates(&field, &blame)?));
        }
        let mut reach: [Option<Effect>; Role::ALL.len()] = Default::default();
        for (name, raw) in row.reach {
            let field = format!("{field}.reach.{name}");
            let role = Role::ALL
                .into_iter()
                .find(|role| role.key() == name)
                .ok_or(format!("{field}: no such role"))?;
            reach[role as usize] = Some(effect(&field, raw)?);
        }
        if row.spares_named && reach[Role::Town as usize].is_some() {
            return Err(format!("{field}.sparesNamed: a town is reached whole"));
        }
        let mut place = || {
            let counted = (kind, row.counted_apart.then_some(row.tone));
            let place = kinds.iter().position(|k| *k == counted);
            place.unwrap_or_else(|| {
                kinds.push(counted);
                kinds.len() - 1
            })
        };
        let wears = match row.wears.as_deref() {
            None => Wears::Kind(place()),
            Some("whole") => Wears::Whole(place()),
            // Only what a town keeps every year has a count of its own.
            Some("day") if matches!(kind, EventKind::Remembrance | EventKind::Custom) => Wears::Day,
            Some("never") => Wears::Never,
            Some(_) => {
                return Err(format!(
                    "{field}.wears: whole, never, or day for what is kept every year"
                ))
            }
        };
        let blows = || reach.iter().flatten().filter_map(|to| to.blow.as_ref());
        let uncounted = matches!(wears, Wears::Day | Wears::Never);
        if uncounted && (row.counted_apart || blows().any(|blow| blow.weigh > 0)) {
            return Err(format!(
                "{field}.wears: what is remembered is counted by its kind"
            ));
        }
        entries.push(Entry {
            kind,
            tone: row.tone,
            subject,
            thanks: row.thanks,
            last_answers: row.last_answers,
            spares_named: row.spares_named,
            if_cause,
            reach,
            wears,
        });
    }
    if kinds.len() > MOST_KINDS {
        return Err(format!("appraisals: more than {MOST_KINDS} kinds"));
    }
    Ok(entries)
}

fn effect(field: &str, raw: RawEffect) -> Result<Effect, String> {
    let blow = match raw.feel {
        Some(feel) => Some(Blow {
            feel: feeling(field, &feel)?,
            amount: amount(field, raw.amount)?,
            blame: candidates(&format!("{field}.blame"), &raw.blame)?,
            weigh: match raw.weigh {
                0 => 0,
                weigh => percent(&format!("{field}.weigh"), weigh)?,
            },
            apart: raw.apart,
            for_life: raw.for_life,
            betrays: raw.betrays,
            marks: marks(field, &raw.marks)?,
        }),
        None if raw.amount > 0 || !raw.blame.is_empty() => {
            return Err(format!("{field}.feel: missing"));
        }
        None => None,
    };
    let ease = match raw.ease {
        Some(ease) => {
            let field = format!("{field}.ease");
            Some((feeling(&field, &ease.feel)?, amount(&field, ease.amount)?))
        }
        None => None,
    };
    if blow.is_none() && ease.is_none() {
        return Err(format!("{field}: does nothing"));
    }
    Ok(Effect { blow, ease })
}

pub(super) fn feeling(field: &str, name: &str) -> Result<Feeling, String> {
    Feeling::ALL
        .into_iter()
        .find(|feeling| feeling.key() == name)
        .ok_or(format!("{field}.feel: no such feeling as {name}"))
}

fn amount(field: &str, amount: u32) -> Result<u8, String> {
    if !(1..=MAX_AMOUNT).contains(&amount) {
        return Err(format!("{field}.amount: {amount} out of range"));
    }
    Ok(amount as u8)
}

pub(super) fn candidates(field: &str, names: &[String]) -> Result<Vec<Candidate>, String> {
    names
        .iter()
        .map(|name| {
            Ok(match name.as_str() {
                "myself" => Candidate::Myself,
                "person" => Candidate::Person,
                "group" => Candidate::Group,
                "ruler" => Candidate::Ruler,
                "god" => Candidate::God,
                "nobody" => Candidate::Nobody,
                _ => return Err(format!("{field}: nobody is called {name}")),
            })
        })
        .collect()
}

/// An `EventKind` by the name of its variant.
pub(super) fn event_kind(name: &str) -> Option<EventKind> {
    EventKind::deserialize(StrDeserializer::<serde::de::value::Error>::new(name)).ok()
}
