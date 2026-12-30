//! What makes an event weigh more than another of its kind (`marks`, `weigh`, `apart`, `forLife` and
//! `betrays` in the rows of `appraisals`, and `appraisal.betrayal`).
use serde::Deserialize;
use std::collections::BTreeMap;

/// Percents over this are a mistake: an amount and a memory stop at 255 anyway.
const MAX_PERCENT: u32 = 400;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawWeighing {
    #[serde(default = "whole")]
    feel: u32,
    #[serde(default = "whole")]
    weigh: u32,
    #[serde(default)]
    apart: bool,
}

pub(super) fn whole() -> u32 {
    100
}

/// How much more is felt, and how much more of that is remembered, in percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Weighing {
    pub(in super::super) feel: u32,
    pub(in super::super) weigh: u32,
    /// A memory of its own, that does not renew the one there is of the kind.
    pub(in super::super) apart: bool,
}

impl Weighing {
    pub(in super::super) const PLAIN: Self = Self {
        feel: 100,
        weigh: 100,
        apart: false,
    };

    pub(in super::super) fn and(self, other: Self) -> Self {
        Self {
            feel: self.feel * other.feel / 100,
            weigh: self.weigh * other.weigh / 100,
            apart: self.apart || other.apart,
        }
    }
}

/// What an event can be to the one it befalls, besides what it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Mark {
    /// The birth of their first child.
    First,
    /// They were hungry, ill or in mourning.
    Hard,
    /// They were taken over somebody else, which the event has for its cause.
    Chosen,
    /// The rank of their trade they hold since.
    Rank(u8),
}

fn mark(name: &str) -> Option<Mark> {
    match name {
        "first" => Some(Mark::First),
        "hard" => Some(Mark::Hard),
        "chosen" => Some(Mark::Chosen),
        _ => {
            let rank = name.strip_prefix("rank")?.parse().ok()?;
            (2..=crate::campaign::RANKS as u8)
                .contains(&rank)
                .then_some(Mark::Rank(rank))
        }
    }
}

pub(super) fn percent(field: &str, percent: u32) -> Result<u32, String> {
    if !(1..=MAX_PERCENT).contains(&percent) {
        return Err(format!("{field}: a percent up to {MAX_PERCENT}"));
    }
    Ok(percent)
}

pub(super) fn weighing(field: &str, raw: &RawWeighing) -> Result<Weighing, String> {
    Ok(Weighing {
        feel: percent(&format!("{field}.feel"), raw.feel)?,
        weigh: percent(&format!("{field}.weigh"), raw.weigh)?,
        apart: raw.apart,
    })
}

pub(super) fn marks(
    field: &str,
    raw: &BTreeMap<String, RawWeighing>,
) -> Result<Vec<(Mark, Weighing)>, String> {
    raw.iter()
        .map(|(name, raw)| {
            let field = format!("{field}.marks.{name}");
            let mark = mark(name).ok_or(format!("{field}: no such mark"))?;
            Ok((mark, weighing(&field, raw)?))
        })
        .collect()
}
