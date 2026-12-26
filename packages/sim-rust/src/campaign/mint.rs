//! Minting and inflation (`data/world/mint.json`). The island's coin never changed: the same
//! 2 530 000 coins from the first day to the last, so the price of bread had a fixed floor and a
//! ruler with an empty treasury had no way out but the levy. Rulers have always had another:
//! strike more coin. It pays for relief today and makes every coin worth less tomorrow.
//!
//! The island starts with coin not yet issued, the vault. A seated ruler whose treasury is nearly
//! empty while the town is short of bread or restless strikes coin from the vault into the town
//! treasury, where the state layer spends it on alms and works. The bread price floor follows the
//! coin in circulation (`economy.rs`), so each issue lifts prices everywhere: wages follow, since
//! town firms take in more, but savings do not. Minting costs the ruler legitimacy, and the vault
//! runs out.
//!
//! No coin is made from nothing: `total_coins` counts the vault, and an issue moves coin from the
//! vault to a treasury. No dice are rolled.
//!
//! Switched on per game (`CampaignOptions::mint`, layout-2 extra flag 21, needs the state and the
//! economy layer), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    vault_per_founder: u64,
    treasury_below_per_person: u64,
    unrest_at: u32,
    shortage_percent: u32,
    issue_per_person: u64,
    cooldown_months: u32,
    legitimacy_cost: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/mint.json"))
            .expect("Strata mint data");
        assert!(
            rules.issue_per_person > 0 && rules.cooldown_months > 0,
            "mint data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MintTotals {
    pub issues: u32,
    pub coins: u64,
    /// Months a ruler wanted to strike coin and the vault was empty.
    pub vault_empty: u32,
}

impl Campaign {
    pub fn mint_enabled(&self) -> bool {
        self.mint_on
    }

    pub fn mint_totals(&self) -> MintTotals {
        self.mint_totals
    }

    /// Coin not yet issued.
    pub fn mint_vault(&self) -> u64 {
        self.mint_vault
    }

    /// Coin in households, town firms and treasuries: everything but the vault.
    pub fn circulating_coins(&self) -> u64 {
        self.total_coins() - self.mint_vault
    }

    /// Coin in circulation today for every 1 000 the game started with (1 000 without minting).
    pub fn money_index(&self) -> u64 {
        self.circulating_coins() * 1_000 / self.mint_start.max(1)
    }

    /// Coin a town has struck so far.
    pub fn minted(&self, town: usize) -> u64 {
        self.minted[town]
    }

    /// Fills the vault of a new game.
    pub(super) fn mint_found(&mut self, founders: u32) {
        self.mint_start = self.total_coins();
        if self.mint_on {
            self.mint_vault = u64::from(founders) * rules().vault_per_founder;
        }
    }

    pub(super) fn monthly_mint(&mut self, world: &mut World) {
        if !self.mint_on {
            return;
        }
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        for town in 0..self.town_count {
            let people = world.towns[town].population;
            let Some(seat) = self.seat(town) else {
                continue;
            };
            let broke = self.treasury[town] < u64::from(people) * rule.treasury_below_per_person;
            let troubled = self.unrest[town] >= rule.unrest_at
                || world.towns[town].shortage >= rule.shortage_percent;
            let rested =
                self.mint_last[town].is_none_or(|last| month >= last + rule.cooldown_months);
            if people == 0 || !broke || !troubled || !rested {
                continue;
            }
            let issue = (u64::from(people) * rule.issue_per_person).min(self.mint_vault);
            if issue == 0 {
                self.mint_totals.vault_empty += 1;
                continue;
            }
            self.mint_vault -= issue;
            self.treasury[town] += issue;
            self.minted[town] += issue;
            self.mint_last[town] = Some(month);
            self.mint_totals.issues += 1;
            self.mint_totals.coins += issue;
            if let Some(seat) = self.seats[town].as_mut() {
                seat.legitimacy = seat.legitimacy.saturating_sub(rule.legitimacy_cost);
            }
            let text = format!(
                "{} acuñó {issue} monedas en {} para socorrer al pueblo: hay más moneda y valdrá menos.",
                world.people[seat.ruler].name(seat.ruler),
                TOWN_NAMES[town]
            );
            let cause = self.last_unrest[town].or(self.shortage_causes[town]);
            self.event_add(
                EventKind::Mint,
                Some(town),
                &[seat.ruler],
                cause,
                text.clone(),
            );
            world.log(text);
        }
    }
}
