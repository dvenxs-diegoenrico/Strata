//! Interest groups and the catalogue of statutes (DESIGN §8.1 and §8.2), first slice. Every
//! adult belongs to one group: the faithful (a strong faith value), the owners (a home among the
//! richest fifth of the town) or the people. A group's clout is half its share of the town's
//! adults and half its share of their coins.
//!
//! Four statutes can each be set low, medium or high: the wealth levy, the merchant tariff, the
//! share of the treasury spent on works and the watch's budget. Once a year a ruler proposes the
//! change a problem points to (unrest calls for works, an empty treasury for a higher levy, a
//! full one for a lower levy). The path depends on the ruler's legitimacy: a **decree** needs
//! nobody (but opposing a majority of clout costs legitimacy), a **council vote** needs clout
//! support above half, and a **referendum** is decided by a majority of adults. Those who lose
//! remember: legitimacy falls with the clout of the opposed. Nothing is random; changing a
//! statute only changes rates the earlier systems already use, so money stays conserved.
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const STATUTE_COUNT: usize = 4;
pub const LEVY: usize = 0;
pub const TARIFF: usize = 1;
pub const WORKS: usize = 2;
pub const WATCH: usize = 3;
pub const GROUPS: [&str; 3] = ["propietarios", "pueblo", "devotos"];
pub(super) const GROUP_KEYS: [&str; 3] = ["owners", "people", "faithful"];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    devout_faith: u8,
    top_homes_percent: usize,
    poor_below_coins: u64,
    decree_above: u32,
    vote_above: u32,
    opposed_cost: i64,
    failed_cost: i64,
    grievance_divisor: i64,
    unrest_to_act: u32,
    treasury_low_per_person: u64,
    treasury_high_per_person: u64,
    statutes: Vec<Statute>,
}

#[derive(Deserialize)]
struct Statute {
    id: String,
    name: String,
    unit: String,
    options: [u64; 3],
    prefs: BTreeMap<String, [i32; 3]>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/statutes.json"))
                .expect("Strata statute data");
        let ids: Vec<&str> = rules.statutes.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["levy", "tariff", "works", "watch"]);
        assert!(rules
            .statutes
            .iter()
            .all(|s| GROUP_KEYS.iter().all(|k| s.prefs.contains_key(*k))));
        assert!(rules.vote_above < rules.decree_above);
        rules
    })
}

/// The option each statute starts at (the middle one, which equals the earlier fixed rules).
pub const DEFAULT_LAWS: [u8; STATUTE_COUNT] = [1; STATUTE_COUNT];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CouncilTotals {
    pub decrees: u32,
    pub votes_passed: u32,
    pub votes_failed: u32,
    pub referendums: u32,
    pub referendums_failed: u32,
}

/// Group shares in permille, each of clout and of adults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Clout {
    pub clout: [u32; 3],
    pub adults: [u32; 3],
}

impl Campaign {
    pub fn council_enabled(&self) -> bool {
        self.council
    }

    pub fn council_totals(&self) -> CouncilTotals {
        self.council_totals
    }

    pub fn clout(&self, town: usize) -> Clout {
        self.clouts.get(town).copied().unwrap_or_default()
    }

    /// Index of a statute by its data id (`levy`, `tariff`, `works`, `watch`).
    pub(super) fn statute_index(id: &str) -> Option<usize> {
        rules().statutes.iter().position(|s| s.id == id)
    }

    /// Set a statute in a town by an era law, keeping the seat's levy rate in step.
    pub(super) fn set_statute(&mut self, town: usize, which: usize, level: u8) {
        if let Some(seat) = self.seats[town].as_mut() {
            seat.laws[which] = level;
            seat.levy_permille = rules().statutes[LEVY].options[usize::from(seat.laws[LEVY])];
        }
    }

    /// The value of a statute in a town, None when there is no council.
    pub(super) fn statute(&self, town: usize, which: usize) -> Option<u64> {
        if !self.council {
            return None;
        }
        let seat = self.seat(town)?;
        Some(rules().statutes[which].options[usize::from(seat.laws[which])])
    }

    pub fn statute_text(which: usize, option: u8) -> String {
        let s = &rules().statutes[which];
        format!("{} a {} {}", s.name, s.options[usize::from(option)], s.unit)
    }

    /// The adults of a town by interest group, each list in ascending id.
    pub(super) fn grouping(&self, world: &World, town: usize) -> [Vec<usize>; 3] {
        let rule = rules();
        let mut coins: Vec<u64> = self
            .active_homes
            .iter()
            .filter(|&&id| self.homes[id].town == town)
            .map(|&id| self.homes[id].coins)
            .collect();
        coins.sort_unstable();
        let cut = coins
            .len()
            .saturating_sub(coins.len() * self.trait_top_homes(town, rule.top_homes_percent) / 100)
            .min(coins.len().saturating_sub(1));
        let rich_line = coins
            .get(cut)
            .copied()
            .unwrap_or(0)
            .max(rule.poor_below_coins);
        let month = self.day / DAYS_PER_MONTH;
        let mut groups: [Vec<usize>; 3] = Default::default();
        for &id in &world.living {
            if world.people[id].town != town || world.people[id].age(month) < 16 {
                continue;
            }
            let home = &self.homes[self.lives[id].household];
            let group = if self.lives[id].values[3] >= self.trait_devout(town, rule.devout_faith) {
                2
            } else if home.coins >= rich_line {
                0
            } else {
                1
            };
            groups[group].push(id);
        }
        groups
    }

    pub(super) fn measure(&self, world: &World, town: usize) -> Clout {
        let groups = self.grouping(world, town);
        let (mut people, mut heads, mut money) = ([0u64; 3], [0u64; 3], [0u64; 3]);
        for (group, members) in groups.iter().enumerate() {
            for &id in members {
                let home = &self.homes[self.lives[id].household];
                // A reader speaks twice in the council's head count (letters ladder: the
                // lettered write the petitions); referendums still count one adult, one vote.
                people[group] += 1 + u64::from(self.reads(id));
                heads[group] += 1;
                money[group] += home.coins / home.members.len().max(1) as u64;
            }
        }
        let share = |part: [u64; 3]| -> [u32; 3] {
            let all: u64 = part.iter().sum::<u64>().max(1);
            part.map(|p| (p * 1_000 / all) as u32)
        };
        let (n, c) = (share(people), share(money));
        Clout {
            clout: [0, 1, 2].map(|g| (n[g] + c[g]) / 2),
            adults: share(heads),
        }
    }

    /// The option each statute takes when the people write the laws.
    pub(super) fn people_laws() -> [u8; STATUTE_COUNT] {
        std::array::from_fn(|which| {
            let prefs = &rules().statutes[which].prefs["people"];
            (0..3u8)
                .max_by_key(|&o| (prefs[usize::from(o)], std::cmp::Reverse(o)))
                .unwrap_or(1)
        })
    }

    pub(super) fn levy_option(laws: [u8; STATUTE_COUNT]) -> u64 {
        rules().statutes[LEVY].options[usize::from(laws[LEVY])]
    }

    /// A concession after a stalemate: spend more on works.
    pub(super) fn concede_works(&mut self, town: usize) {
        if let Some(seat) = self.seats[town].as_mut() {
            seat.laws[WORKS] = (seat.laws[WORKS] + 1).min(2);
        }
    }

    /// Whether a town's treasury per person sits between "empty" and "overflowing": the band
    /// where no treasury rule asks for the levy to move.
    pub(super) fn treasury_settled(&self, world: &World, town: usize) -> bool {
        let rule = rules();
        let people = u64::from(world.towns[town].population).max(1);
        let per_person = self.treasury[town] / people;
        (self.indexed(rule.treasury_low_per_person)..=self.indexed(rule.treasury_high_per_person))
            .contains(&per_person)
    }

    /// Whether a group would back moving a statute from one option to another.
    pub(super) fn backs(which: usize, group: usize, from: u8, to: u8) -> i32 {
        let prefs = &rules().statutes[which].prefs[GROUP_KEYS[group]];
        prefs[usize::from(to)] - prefs[usize::from(from)]
    }

    /// Month's end: refresh clout; in a town's proposal month the ruler brings a change.
    pub(super) fn monthly_council(&mut self, world: &World) {
        if !self.council {
            return;
        }
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        for town in 0..self.town_count {
            self.clouts[town] = self.measure(world, town);
            let Some(seat) = self.seat(town) else {
                continue;
            };
            if month % 12 != (town as u32 * 2) % 12 {
                continue;
            }
            let people = u64::from(world.towns[town].population).max(1);
            let per_person = self.treasury[town] / people;
            let current = seat.laws;
            let proposal = if self.unrest[town] >= rule.unrest_to_act && current[WORKS] < 2 {
                Some((WORKS, current[WORKS] + 1, "el descontento exige obras"))
            } else if per_person < self.indexed(rule.treasury_low_per_person)
                && current[LEVY] < self.trait_max_levy(town)
            {
                Some((LEVY, current[LEVY] + 1, "la tesorería está vacía"))
            } else if per_person
                > self.indexed(self.overflow_per_person(rule.treasury_high_per_person))
                && current[LEVY] > 0
            {
                Some((LEVY, current[LEVY] - 1, "la tesorería rebosa"))
            } else {
                None
            };
            let proposal = proposal
                .or_else(|| {
                    self.lesson_ready(town, current)
                        .map(|(which, why)| (which, current[which] + 1, why))
                })
                .or_else(|| self.agenda(world, town, current));
            if let Some((which, to, why)) = proposal {
                self.lessons[town][which] = 0;
                self.propose(world, town, which, to, why);
            }
        }
    }

    fn propose(&mut self, world: &World, town: usize, which: usize, to: u8, why: &str) {
        let rule = rules();
        let seat = self.seat(town).expect("a seat");
        let from = seat.laws[which];
        let clout = self.clouts[town];
        let (mut yes, mut no, mut adults_yes) = (0u32, 0u32, 0u32);
        for group in 0..3 {
            let back = Self::backs(which, group, from, to);
            if back > 0 {
                yes += clout.clout[group];
                adults_yes += clout.adults[group];
            } else if back < 0 {
                no += clout.clout[group];
            }
        }
        let name = world.people[seat.ruler].name(seat.ruler);
        let what = Self::statute_text(which, to);
        let (path, passed, opposed) = if seat.legitimacy > rule.decree_above {
            (0, true, no)
        } else if seat.legitimacy > rule.vote_above {
            (1, yes > 500, no)
        } else {
            (2, adults_yes > 500, no)
        };
        let path_name = ["decreto", "votación del consejo", "referéndum"][path];
        let proposal = self.event_add(
            EventKind::Law,
            Some(town),
            &[seat.ruler],
            self.last_unrest[town],
            format!(
                "{name} propone en {} ({why}): {what}, por {path_name}.",
                TOWN_NAMES[town]
            ),
        );
        let (verdict, change): (&str, i64) = if passed {
            (
                "aprobada",
                if path == 0 && opposed > 500 {
                    -rule.opposed_cost
                } else {
                    -i64::from(opposed) / rule.grievance_divisor
                },
            )
        } else {
            ("rechazada", -rule.failed_cost)
        };
        match (path, passed) {
            (0, _) => self.council_totals.decrees += 1,
            (1, true) => self.council_totals.votes_passed += 1,
            (1, false) => self.council_totals.votes_failed += 1,
            (_, true) => self.council_totals.referendums += 1,
            (_, false) => self.council_totals.referendums_failed += 1,
        }
        if let Some(seat) = self.seats[town].as_mut() {
            if passed {
                seat.laws[which] = to;
                seat.levy_permille = rules().statutes[LEVY].options[usize::from(seat.laws[LEVY])];
            }
            seat.legitimacy = (i64::from(seat.legitimacy) + change).clamp(0, 1_000) as u32;
        }
        self.event_add(
            EventKind::Law,
            Some(town),
            &[seat.ruler],
            Some(proposal),
            format!("La propuesta queda {verdict}: {opposed} ‰ de peso en contra."),
        );
    }
}

/// How a proposal is decided and what it costs the ruler, as for statutes: decree above
/// `decreeAbove` legitimacy, council vote (clout) above `voteAbove`, referendum (adults) below.
/// Returns (path, passed, legitimacy change).
pub(super) fn ballot(legitimacy: u32, yes: u32, no: u32, adults_yes: u32) -> (usize, bool, i64) {
    let rule = rules();
    let (path, passed) = if legitimacy > rule.decree_above {
        (0, true)
    } else if legitimacy > rule.vote_above {
        (1, yes > 500)
    } else {
        (2, adults_yes > 500)
    };
    let change = if !passed {
        -rule.failed_cost
    } else if path == 0 && no > 500 {
        -rule.opposed_cost
    } else {
        -i64::from(no) / rule.grievance_divisor
    };
    (path, passed, change)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counselled() -> (World, Campaign) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: true,
            rumors: false,
            unrest: true,
            polity: true,
            council: true,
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
        let mut campaign = world.campaign.take().unwrap();
        for town in 0..TOWN_COUNT {
            campaign.clouts[town] = campaign.measure(&world, town);
        }
        campaign.council_totals = CouncilTotals::default(); // count only what a test does
        (world, campaign)
    }

    #[test]
    fn groups_partition_the_adults_and_clout_is_a_share() {
        let (_, campaign) = counselled();
        for town in 0..TOWN_COUNT {
            let c = campaign.clout(town);
            let (clout, adults): (u32, u32) = (c.clout.iter().sum(), c.adults.iter().sum());
            assert!((995..=1_000).contains(&adults), "{adults}");
            assert!((990..=1_000).contains(&clout), "{clout}");
        }
    }

    #[test]
    fn owners_back_a_lower_levy_and_the_people_a_higher_one() {
        assert!(Campaign::backs(LEVY, 0, 1, 0) > 0 && Campaign::backs(LEVY, 1, 1, 0) < 0);
        assert!(Campaign::backs(LEVY, 0, 1, 2) < 0 && Campaign::backs(LEVY, 1, 1, 2) > 0);
    }

    fn propose_at(legitimacy: u32, clout: [u32; 3], adults: [u32; 3]) -> (Campaign, u8) {
        let (world, mut campaign) = counselled();
        let seat = campaign.seats[0].as_mut().unwrap();
        (seat.legitimacy, seat.laws[LEVY]) = (legitimacy, 1);
        campaign.clouts[0] = Clout { clout, adults };
        campaign.propose(&world, 0, LEVY, 2, "prueba");
        let law = campaign.seat(0).unwrap().laws[LEVY];
        (campaign, law)
    }

    #[test]
    fn a_strong_ruler_decrees_against_the_owners_and_pays_for_it_when_they_hold_the_clout() {
        let (campaign, law) = propose_at(900, [600, 300, 100], [300, 600, 100]);
        assert_eq!(law, 2);
        assert_eq!(campaign.council_totals().decrees, 1);
        assert_eq!(campaign.seat(0).unwrap().legitimacy, 900 - 30);
    }

    #[test]
    fn a_middling_ruler_needs_the_council_and_loses_without_it() {
        let (campaign, law) = propose_at(600, [300, 600, 100], [300, 600, 100]);
        assert_eq!(law, 2);
        assert_eq!(campaign.council_totals().votes_passed, 1);
        let (campaign, law) = propose_at(600, [600, 300, 100], [300, 600, 100]);
        assert_eq!(law, 1);
        assert_eq!(campaign.council_totals().votes_failed, 1);
        assert_eq!(campaign.seat(0).unwrap().legitimacy, 600 - 20);
    }

    #[test]
    fn a_weak_ruler_goes_to_the_people_whose_numbers_decide_not_their_wealth() {
        // Owners hold the clout but the people are most of the adults.
        let (campaign, law) = propose_at(350, [700, 250, 50], [200, 700, 100]);
        assert_eq!(law, 2);
        assert_eq!(campaign.council_totals().referendums, 1);
        let (campaign, law) = propose_at(350, [200, 700, 100], [700, 200, 100]);
        assert_eq!(law, 1);
        assert_eq!(campaign.council_totals().referendums_failed, 1);
    }

    #[test]
    fn a_passed_law_changes_the_rate_the_state_uses() {
        let (campaign, _) = propose_at(900, [300, 600, 100], [300, 600, 100]);
        assert_eq!(campaign.statute(0, LEVY), Some(1_500));
        assert_eq!(campaign.levy_law(0), 1_500);
        assert_eq!(campaign.statute(0, TARIFF), Some(50));
    }
}
