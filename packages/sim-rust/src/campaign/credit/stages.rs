//! How a town lends follows what it knows: the stages of `data/world/credit.json`.
use super::super::*;
use super::rules;
use serde::Deserialize;

/// One way of lending, from favours by word to banking.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Stage {
    pub id: String,
    /// What the chronicle says of a town that comes to lend this way.
    pub label: String,
    /// Techniques the town must hold: all of `needs` and, if any are listed, one of `needs_any`.
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub needs_any: Vec<String>,
    pub rate_permille: u64,
    pub term_months: u32,
    pub limit_wage_permille: u64,
    pub installment_permille: u64,
    /// The richest share of the town's households that may lend.
    pub top_permille: usize,
    /// Kin of the borrower are asked before anybody else.
    pub kin_first: bool,
    /// Then the households of the lending trade (`guildTrack`): the town's moneylenders.
    pub guild_first: bool,
    /// Lenders that share one loan.
    pub pool: usize,
    /// At the due date the lender takes what the debtor holds above the protected bread.
    pub seizes: bool,
    /// Months of garnished wages after a default; 0 gives the rest up at once.
    pub garnish_months: u32,
    pub barred_months: u32,
    /// The treasury lends, and the mint's vault where there is one.
    pub public: bool,
    /// The down payment of a house can be borrowed.
    pub house_loans: bool,
    /// A merchant can buy part of a cargo on credit.
    pub cargo_loans: bool,
    /// The town keeps a bank: deposits, loans out of them, and runs.
    pub bank: bool,
    pub opinion_default: i8,
    pub standing_default: i8,
}

impl Stage {
    pub fn valid(&self) -> bool {
        self.term_months > 0
            && (1..=1_000).contains(&self.top_permille)
            && self.pool > 0
            && self.opinion_default >= 0
            && self.standing_default >= 0
    }

    fn open_to(&self, held: &[&str]) -> bool {
        let has = |id: &String| held.contains(&id.as_str());
        self.needs.iter().all(has) && (self.needs_any.is_empty() || self.needs_any.iter().any(has))
    }
}

/// The stage of a town that holds `held`: the last one whose techniques it has. `None` is a game
/// without the discovery layer.
pub(super) fn stage_for(held: Option<&[&str]>) -> usize {
    let stages = &rules().stages;
    match held {
        None => stages
            .iter()
            .position(|stage| stage.id == rules().without_discoveries)
            .unwrap_or(0),
        Some(held) => stages
            .iter()
            .rposition(|stage| stage.open_to(held))
            .unwrap_or(0),
    }
}

impl Campaign {
    /// How `town` lends today.
    pub(super) fn stage(&self, town: usize) -> &'static Stage {
        &rules().stages[self.lending.stage[town]]
    }

    /// Id and description of the way a town lends today (`favor`, `tally`, `contract`, `bank`).
    pub fn credit_stage(&self, town: usize) -> (&'static str, &'static str) {
        let stage = self.stage(town);
        (stage.id.as_str(), stage.label.as_str())
    }

    /// Reads each town's stage from the techniques it holds. With `world` (the month's end) a
    /// change is told in the chronicle, with the discovery behind it as its cause.
    pub(super) fn refresh_stages(&mut self, mut world: Option<&mut World>) {
        if self.lending.pinned {
            return;
        }
        let first = !std::mem::replace(&mut self.lending.staged, true);
        for town in 0..self.town_count {
            let held = self.discoveries_enabled().then(|| self.techniques(town));
            let now = stage_for(held.as_deref());
            let before = std::mem::replace(&mut self.lending.stage[town], now);
            let Some(world) = world.as_deref_mut() else {
                continue;
            };
            if first || before == now || world.towns[town].population == 0 {
                continue;
            }
            let cause = self
                .events
                .iter()
                .rev()
                .find(|e| e.kind == EventKind::Discovery && e.town == Some(town))
                .map(|e| e.id);
            let text = format!(
                "En {} cambia la manera de fiar: {}.",
                TOWN_NAMES[town],
                rules().stages[now].label
            );
            self.event_add(EventKind::Credit, Some(town), &[], cause, text.clone());
            world.log(text);
        }
    }
}
