//! How people judge what happens to them (`appraisal` and `appraisals` in the data).
use super::super::reach::Role;
use super::super::Feeling;
use crate::campaign::EventKind;
use serde::{de::value::StrDeserializer, Deserialize};
use std::collections::BTreeMap;

/// How many kinds of event the data may judge: each person counts them all (`Mind::habits`).
pub(in super::super) const MOST_KINDS: usize = 24;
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
}

#[derive(Debug, Default)]
pub(in super::super) struct Effect {
    pub(in super::super) blow: Option<Blow>,
    /// Taken from a feeling, with no judgement at all.
    pub(in super::super) ease: Option<(Feeling, u8)>,
}

/// One kind of event, for one tone.
#[derive(Debug)]
pub(in super::super) struct Entry {
    pub(in super::super) kind: EventKind,
    /// 0 for the kinds that are always the same sort of news.
    pub(in super::super) tone: i8,
    pub(in super::super) subject: Subject,
    pub(in super::super) thanks: bool,
    pub(in super::super) if_cause: Vec<(EventKind, Vec<Candidate>)>,
    /// By `Role`.
    pub(in super::super) reach: [Option<Effect>; Role::ALL.len()],
    /// The place of its kind among those of the data: people get used to kinds, not to tones.
    pub(in super::super) habit: usize,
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
    })
}

pub(super) fn entries(raw: Vec<RawEntry>) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<Entry> = Vec::with_capacity(raw.len());
    let mut kinds: Vec<EventKind> = Vec::new();
    for row in raw {
        let field = format!("appraisals.{}", row.kind);
        let kind = event_kind(&row.kind).ok_or(format!("{field}: no such kind of event"))?;
        if !(-1..=1).contains(&row.tone) {
            return Err(format!("{field}.tone: 1 or -1"));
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
        let habit = kinds.iter().position(|k| *k == kind).unwrap_or_else(|| {
            kinds.push(kind);
            kinds.len() - 1
        });
        entries.push(Entry {
            kind,
            tone: row.tone,
            subject,
            thanks: row.thanks,
            if_cause,
            reach,
            habit,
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
