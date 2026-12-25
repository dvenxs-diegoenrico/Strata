//! Politics of the statutes (DESIGN §8.1-8.2, `data/world/politics.json`). Without it councils
//! drift to one set of laws: every town starts from the same statutes and only its problems move
//! them, so they all end at the same ceiling. Here who governs shapes a town's laws:
//!
//! - **Agenda**: with no problem to answer, the ruler moves a statute (of `agendaStatutes`, today
//!   the tariff) a step towards what their own group wants most, if it would pass by the path
//!   their legitimacy allows and no majority of clout opposes it. Laws swing when the seat
//!   changes hands.
//! - **Tariff**: merchants count a port's tariff before they sail, so a high one brings fewer
//!   cargoes when grain is short, and a low one draws them.
//!
//! The levy and works answer each town's problems and the watch costs every household, so
//! agendas leave them alone (moving them doubled the riots in the audits; see the data note).
//!
//! Switched on per game and recorded in the save (layout-2 extra flag 8), so earlier saves replay
//! as they did. No dice: every choice is a pure function of the state.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Raw {
    #[serde(default)]
    note: String,
    agenda_statutes: Vec<String>,
}

struct Rules {
    /// Statutes a ruler's agenda may move, by index.
    agenda_statutes: Vec<usize>,
}

fn statutes() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let raw: Raw = serde_json::from_str(include_str!("../../../../data/world/politics.json"))
            .expect("Strata politics data");
        let _ = raw.note;
        Rules {
            agenda_statutes: raw
                .agenda_statutes
                .iter()
                .map(|id| Campaign::statute_index(id).expect("a known statute"))
                .collect(),
        }
    })
}

impl Campaign {
    pub fn politics_enabled(&self) -> bool {
        self.politics
    }

    /// Whether the treasury rules are on in this game (`CampaignOptions::treasury`).
    pub fn treasury_enabled(&self) -> bool {
        self.treasury_rules
    }

    /// Whether reading helps health in this game (`CampaignOptions::learned_health`).
    pub fn learned_health_enabled(&self) -> bool {
        self.learned_health
    }

    /// Coins per person above which the council calls its treasury overflowing. Works spend most
    /// of what sits above their reserve every month, so the old line (well above it) was never
    /// reached and the levy could only rise; with the politics rules the line is the reserve.
    pub(super) fn overflow_per_person(&self, original: u64) -> u64 {
        if self.politics {
            Self::works_reserve_per_person()
        } else {
            original
        }
    }

    /// The tariff a merchant expects to pay selling `revenue` worth of grain in `to`.
    pub(super) fn expected_tariff(&self, from: usize, to: usize, revenue: u64) -> u64 {
        if !self.politics || self.diplomacy_on && self.has_pact(from, to) {
            return 0;
        }
        revenue * self.statute(to, council::TARIFF).unwrap_or(0) / 1_000
    }

    /// The ruler's agenda: with no problem to answer, the ruler moves one statute a step towards
    /// what their own group wants most, but only a change that would pass by the path their
    /// legitimacy allows and that no majority of clout opposes. Towns ruled by owners, the people
    /// or the devout drift apart, and laws swing when the seat changes hands.
    pub(super) fn agenda(
        &self,
        world: &World,
        town: usize,
        laws: [u8; council::STATUTE_COUNT],
    ) -> Option<(usize, u8, &'static str)> {
        if !self.politics {
            return None;
        }
        let rule = statutes();
        let seat = self.seat(town)?;
        let groups = self.grouping(world, town);
        let group = (0..3).find(|&g| groups[g].binary_search(&seat.ruler).is_ok())?;
        let clout = self.clout(town);
        let mut best: Option<(i32, std::cmp::Reverse<u32>, usize, u8)> = None;
        for which in 0..council::STATUTE_COUNT {
            // The levy is the treasury's: an agenda moves it only while the treasury is settled.
            if !rule.agenda_statutes.contains(&which)
                || which == council::LEVY && !self.treasury_settled(world, town)
            {
                continue;
            }
            let from = laws[which];
            let cap = if which == council::LEVY {
                self.trait_max_levy(town)
            } else {
                2
            };
            for to in [from.checked_sub(1), (from < cap).then_some(from + 1)]
                .into_iter()
                .flatten()
            {
                let gain = Self::backs(which, group, from, to);
                if gain <= 0 {
                    continue;
                }
                let (mut yes, mut no, mut adults_yes) = (0, 0, 0);
                for g in 0..3 {
                    match Self::backs(which, g, from, to).signum() {
                        1 => {
                            yes += clout.clout[g];
                            adults_yes += clout.adults[g];
                        }
                        -1 => no += clout.clout[g],
                        _ => {}
                    }
                }
                let (_, passes, _) = council::ballot(seat.legitimacy, yes, no, adults_yes);
                if !passes || no > 500 {
                    continue;
                }
                let option = (gain, std::cmp::Reverse(no), which, to);
                if best.is_none_or(|b| (option.0, option.1) > (b.0, b.1)) {
                    best = Some(option);
                }
            }
        }
        let (_, _, which, to) = best?;
        let why = [
            "quien gobierna mira por los propietarios",
            "quien gobierna mira por el pueblo",
            "quien gobierna mira por los devotos",
        ][group];
        Some((which, to, why))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::CampaignOptions;

    #[test]
    fn merchants_count_the_tariff_only_with_the_politics_rules() {
        let mut on =
            World::new_campaign_with_options(5, 1_100, Difficulty::Gentle, CampaignOptions::ALL);
        while on.campaign().unwrap().seat(1).is_none() {
            on.advance_day();
        }
        let c = on.campaign().unwrap();
        let rate = c.statute(1, council::TARIFF).unwrap();
        let expected = if c.has_pact(0, 1) {
            0
        } else {
            1_000 * rate / 1_000
        };
        assert_eq!(c.expected_tariff(0, 1, 1_000), expected);
        let off = CampaignOptions {
            politics: false,
            learned_health: false,
            treasury: false,
            posito: false,
            hamlets: false,
            building: false,
            husbandry: false,
            wounds: false,
            price_signal: false,
            arable: false,
            ..CampaignOptions::ALL
        };
        let world = World::new_campaign_with_options(5, 1_100, Difficulty::Gentle, off);
        assert_eq!(world.campaign().unwrap().expected_tariff(0, 1, 1_000), 0);
    }
}
