//! Government (DESIGN §8.1 and §8.2), first slice. Each town has one ruler and a legitimacy
//! score from 0 to 1000. Legitimacy recovers a little each month and falls with the town's
//! unrest and with riots. When the ruler dies the eldest adult child takes over (heredity);
//! with no heir the richest household head does, and the town trusts them less. A ruler whose
//! legitimacy drops under the floor is deposed and the richest head takes the seat.
//!
//! The ruler sets the wealth-levy law from their values: a ruler who prizes fairness over
//! wealth taxes high, the reverse taxes low. So hunger and riots lead to new rulers, and new
//! rulers change what the state collects. Nothing here is random and no money moves except
//! through the levy that already exists.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    adult_age: u32,
    start_legitimacy: i64,
    recover: i64,
    unrest_divisor: i64,
    riot_penalty: i64,
    deposition_below: i64,
    after_deposition: i64,
    stranger_penalty: i64,
    value_gap: i32,
    laws: Laws,
}

#[derive(Deserialize)]
struct Laws {
    low: u64,
    mid: u64,
    high: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/polity.json"))
            .expect("Strata polity data");
        assert!(rules.deposition_below < rules.after_deposition);
        assert!(rules.start_legitimacy <= 1_000 && rules.laws.low <= rules.laws.high);
        rules
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PolityTotals {
    pub heirs: u32,
    pub appointed: u32,
    pub depositions: u32,
    pub law_changes: u32,
}

/// A town's seat of government.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub ruler: usize,
    pub since_day: u32,
    pub legitimacy: u32,
    /// The wealth-levy law, in permille of the base rate.
    pub levy_permille: u64,
    /// The option chosen for each statute (see `council`).
    pub laws: [u8; council::STATUTE_COUNT],
}

impl Campaign {
    pub fn polity_enabled(&self) -> bool {
        self.polity
    }

    pub fn seat(&self, town: usize) -> Option<Seat> {
        self.seats.get(town).copied().flatten()
    }

    pub fn polity_totals(&self) -> PolityTotals {
        self.polity_totals
    }

    /// The levy multiplier in force in a town, 1000 when there is no government.
    pub(super) fn levy_law(&self, town: usize) -> u64 {
        self.seat(town).map_or(1_000, |seat| seat.levy_permille)
    }

    fn adult_living(&self, world: &World, id: usize) -> bool {
        let month = self.day / DAYS_PER_MONTH;
        world.people[id].died.is_none() && world.people[id].age(month) >= rules().adult_age
    }

    /// The richest living adult head of household in a town, other than `not`.
    fn richest_head(&self, world: &World, town: usize, not: Option<usize>) -> Option<usize> {
        self.active_homes
            .iter()
            .filter(|&&id| self.homes[id].town == town)
            .filter_map(|&id| {
                let head = *self.homes[id]
                    .members
                    .iter()
                    .find(|&&m| self.adult_living(world, m) && Some(m) != not)?;
                Some((self.homes[id].coins, std::cmp::Reverse(head), head))
            })
            .max()
            .map(|(_, _, head)| head)
    }

    fn heir(&self, world: &World, ruler: usize) -> Option<usize> {
        self.lives[ruler]
            .children
            .iter()
            .copied()
            .filter(|&child| self.adult_living(world, child))
            .min_by_key(|&child| (self.lives[child].born_day, child))
    }

    fn law_of(&self, ruler: usize) -> u64 {
        let rule = rules();
        let values = &self.lives[ruler].values;
        let lean = i32::from(values[6]) - i32::from(values[0]);
        if lean > rule.value_gap {
            rule.laws.high
        } else if lean < -rule.value_gap {
            rule.laws.low
        } else {
            rule.laws.mid
        }
    }

    pub(super) fn install(
        &mut self,
        world: &World,
        town: usize,
        ruler: usize,
        legitimacy: i64,
        how: &str,
        cause: Option<usize>,
    ) {
        let (rule, old) = (rules(), self.seat(town));
        // A chartered town's first ruler keeps the mother town's laws (`districts.rs`).
        let start_laws = self
            .inherited_laws(town)
            .unwrap_or_else(|| self.trait_start_laws(town));
        let law = match old {
            Some(seat) if self.council => seat.levy_permille,
            _ if self.council => Self::levy_option(start_laws),
            _ => self.law_of(ruler),
        };
        let name = world.people[ruler].name(ruler);
        let event = self.event_add(
            EventKind::Politics,
            Some(town),
            &[ruler],
            cause,
            format!("{name} gobierna {} {how}.", TOWN_NAMES[town]),
        );
        if old.is_some_and(|seat| seat.levy_permille != law) {
            self.polity_totals.law_changes += 1;
            self.event_add(
                EventKind::Politics,
                Some(town),
                &[ruler],
                Some(event),
                format!(
                    "{name} fija el gravamen de {} en {} ‰ del tipo base.",
                    TOWN_NAMES[town], law
                ),
            );
        }
        self.seats[town] = Some(Seat {
            ruler,
            since_day: self.day,
            legitimacy: legitimacy.clamp(0, rule.start_legitimacy.max(1_000)) as u32,
            levy_permille: law,
            laws: old.map_or(start_laws, |seat| seat.laws),
        });
    }

    /// Month's end: update legitimacy, then handle death and deposition.
    pub(super) fn monthly_polity(&mut self, world: &World) {
        if !self.polity {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            let Some(seat) = self.seat(town) else {
                if let Some(ruler) = self.richest_head(world, town, None) {
                    self.install(
                        world,
                        town,
                        ruler,
                        rule.start_legitimacy,
                        "al constituirse el gobierno",
                        None,
                    );
                    self.polity_totals.appointed += 1;
                    // A chartered town's first ruler buys goodwill like any new ruler; the
                    // founding towns' first seats, at the start of every game, stay as they were.
                    if town >= TOWN_COUNT {
                        self.accession_largesse(world, town);
                    }
                }
                continue;
            };
            let riots = std::mem::take(&mut self.riots_month[town]);
            let traits_delta = self.traits_legitimacy(town);
            let delta = rule.recover + traits_delta
                - i64::from(self.unrest[town]) / rule.unrest_divisor
                - i64::from(riots) * rule.riot_penalty
                + self.aftermath_legitimacy(town);
            let legitimacy = (i64::from(seat.legitimacy) + delta).clamp(0, 1_000);
            if let Some(seat) = self.seats[town].as_mut() {
                seat.legitimacy = legitimacy as u32;
            }
            if world.people[seat.ruler].died.is_some() {
                if let Some(heir) = self.heir(world, seat.ruler) {
                    self.install(world, town, heir, legitimacy, "por herencia", None);
                    self.polity_totals.heirs += 1;
                    self.accession_largesse(world, town);
                } else if let Some(next) = self.richest_head(world, town, Some(seat.ruler)) {
                    self.install(
                        world,
                        town,
                        next,
                        legitimacy - rule.stranger_penalty,
                        "por designación, sin heredero",
                        None,
                    );
                    self.polity_totals.appointed += 1;
                    self.accession_largesse(world, town);
                }
            } else if legitimacy < rule.deposition_below {
                if let Some(next) = self.richest_head(world, town, Some(seat.ruler)) {
                    self.install(
                        world,
                        town,
                        next,
                        rule.after_deposition,
                        "tras el gobernante depuesto",
                        self.last_unrest[town],
                    );
                    self.polity_totals.depositions += 1;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn governed() -> (World, Campaign) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: false,
            rumors: false,
            unrest: true,
            polity: true,
            council: false,
            rebellion: false,
            diplomacy: false,
            migration: false,
            funerals: false,
            floods: false,
            spoilage: false,
            epidemics: false,
            volcano: false,
            fire: false,
            damage: false,
            aftermath: false,
            economy: false,
            traits: false,
            era_rules: false,
            discoveries: false,
            land: false,
            offices: false,
            later_eras: false,
            letters: false,
            politics: false,
            learned_health: false,
            treasury: false,
            posito: false,
            hamlets: false,
            building: false,
            husbandry: false,
            wounds: false,
            largesse: false,
            charters: false,
            districts: false,
            empty_hamlets: false,
            indexation: false,
            ecology: false,
            mint: false,
            price_signal: false,
            diseases: false,
            climate: false,
            diet: false,
            credit: false,
            choices: false,
            necessity: false,
            psyche: false,
            codes: false,
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        for _ in 0..DAYS_PER_MONTH * 2 {
            world.advance_day();
        }
        let campaign = world.campaign.take().unwrap();
        (world, campaign)
    }

    #[test]
    fn every_town_gets_a_living_adult_ruler() {
        let (world, campaign) = governed();
        for town in 0..TOWN_COUNT {
            let seat = campaign.seat(town).expect("a seat");
            assert!(campaign.adult_living(&world, seat.ruler));
            assert_eq!(world.people[seat.ruler].town, town);
        }
    }

    #[test]
    fn a_ruler_who_values_fairness_taxes_high_and_one_who_values_wealth_taxes_low() {
        let (_, mut campaign) = governed();
        let ruler = campaign.seat(0).unwrap().ruler;
        campaign.lives[ruler].values[6] = 255;
        campaign.lives[ruler].values[0] = 0;
        assert_eq!(campaign.law_of(ruler), rules().laws.high);
        campaign.lives[ruler].values[6] = 0;
        campaign.lives[ruler].values[0] = 255;
        assert_eq!(campaign.law_of(ruler), rules().laws.low);
        campaign.lives[ruler].values[6] = 100;
        campaign.lives[ruler].values[0] = 100;
        assert_eq!(campaign.law_of(ruler), rules().laws.mid);
    }

    #[test]
    fn the_law_changes_what_the_levy_collects() {
        let (mut world, mut campaign) = governed();
        let town = 0;
        let homes: Vec<usize> = campaign
            .active_homes
            .iter()
            .copied()
            .filter(|&id| campaign.homes[id].town == town)
            .collect();
        for &id in &homes {
            campaign.homes[id].coins = 60_000;
        }
        let treasury = campaign.treasury[town];
        let mut collected = Vec::new();
        for law in [rules().laws.low, rules().laws.high] {
            campaign.seats[town].as_mut().unwrap().levy_permille = law;
            for &id in &homes {
                campaign.homes[id].coins = 60_000;
            }
            let before = campaign.state_totals.wealth_levy;
            campaign.treasury[town] = treasury;
            campaign.monthly_state(&mut world);
            collected.push(campaign.state_totals.wealth_levy - before);
        }
        assert!(collected[1] > collected[0] * 2, "{collected:?}");
    }

    #[test]
    fn a_ruler_without_legitimacy_is_deposed_and_the_riot_is_the_cause() {
        let (world, mut campaign) = governed();
        let town = 0;
        let before = campaign.seat(town).unwrap();
        campaign.seats[town].as_mut().unwrap().legitimacy = 0;
        let cause = campaign.event_add(EventKind::Unrest, Some(town), &[], None, "motín".into());
        campaign.last_unrest[town] = Some(cause);
        campaign.monthly_polity(&world);
        let after = campaign.seat(town).unwrap();
        assert_ne!(after.ruler, before.ruler);
        assert_eq!(after.legitimacy, rules().after_deposition as u32);
        assert_eq!(campaign.polity_totals().depositions, 1);
        let event = campaign
            .events()
            .rfind(|e| e.kind == EventKind::Politics)
            .unwrap();
        assert!(
            event.cause == Some(cause)
                || campaign
                    .events()
                    .any(|e| e.cause == Some(cause) && e.kind == EventKind::Politics)
        );
    }

    #[test]
    fn the_eldest_adult_child_inherits() {
        let (mut world, mut campaign) = governed();
        let town = 0;
        let ruler = campaign.seat(town).unwrap().ruler;
        let month = campaign.day / DAYS_PER_MONTH;
        // Make two adult children out of two other townspeople.
        let kids: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| {
                id != ruler && world.people[id].town == town && world.people[id].age(month) >= 16
            })
            .take(2)
            .collect();
        campaign.lives[ruler].children = kids.clone();
        campaign.lives[kids[0]].born_day = 100;
        campaign.lives[kids[1]].born_day = -100;
        world.people[ruler].died = Some(month);
        campaign.monthly_polity(&world);
        assert_eq!(campaign.seat(town).unwrap().ruler, kids[1]);
        assert_eq!(campaign.polity_totals().heirs, 1);
    }
}
