//! Law, crime and justice (DESIGN §6.4), first slice. Two crimes exist: theft, a poor or
//! hungry adult takes coins from a better-off household of their town, and tax evasion, a
//! household hides its wealth from the monthly levy. Honest people (conscientious, agreeable,
//! who value order and fairness) rarely try; the desperate try more. A crime is noticed with the
//! chance the town's watch currently has, and the watch is paid for monthly from the treasury, so
//! a town that taxes more can police more.
//!
//! A caught thief returns the coins and pays a fine; a caught evader pays the levy and a fine.
//! Fines go to the treasury. Every coin moves between accounts, so `total_coins` never changes.
//! Randomness comes from its own stream (`campaign.crime`), used only when the rule set is on,
//! so games created before it replay exactly as they did.
use super::*;
use crate::rng::Rng;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    adult_age: u32,
    theft: Theft,
    evasion: Evasion,
    watch: Watch,
    penalty: Penalty,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Theft {
    base_permille: u64,
    desperate_permille: u64,
    poor_below_coins: u64,
    take_permille: u64,
    take_cap: u64,
    victim_min_coins: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Evasion {
    attempt_permille: u64,
    penalty_multiple: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Watch {
    cost_per_person_monthly: u64,
    base_permille: u64,
    max_permille: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Penalty {
    fine_multiple: u64,
    family_standing: i8,
    town_standing: i8,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/laws.json"))
            .expect("Strata law data");
        assert!(rules.watch.base_permille <= rules.watch.max_permille);
        assert!(rules.watch.max_permille <= 1_000);
        assert!(rules.theft.take_permille <= 1_000 && rules.evasion.attempt_permille <= 1_000);
        rules
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JusticeTotals {
    pub thefts: u32,
    pub stolen: u64,
    pub thieves_caught: u32,
    pub evasions: u32,
    pub evaded: u64,
    pub evaders_caught: u32,
    pub fines: u64,
    pub watch_paid: u64,
}

/// What happened to one household's levy this month.
pub(super) enum Filing {
    Honest,
    Hidden,
    Caught { fine: u64 },
}

/// 0 (no scruples) to 255, from the traits and values that make people law-abiding.
fn morals(life: &Life) -> u64 {
    [
        life.traits[1],
        life.traits[3],
        life.values[5],
        life.values[6],
    ]
    .iter()
    .map(|&value| u64::from(value))
    .sum::<u64>()
        / 4
}

/// The base monthly theft urge (per mille) of someone who is not desperate.
pub(super) fn base_theft() -> u64 {
    rules().theft.base_permille
}

impl Campaign {
    pub fn justice_enabled(&self) -> bool {
        self.justice
    }

    pub fn justice_totals(&self) -> JusticeTotals {
        self.justice_totals
    }

    /// Chance, in permille, that a town's watch notices a crime this month.
    pub fn watch_level(&self, town: usize) -> u64 {
        self.watch.get(town).copied().unwrap_or(0)
    }

    pub(super) fn base_watch() -> [u64; TOWN_COUNT] {
        [rules().watch.base_permille; TOWN_COUNT]
    }

    /// Decide whether a taxed household pays honestly, hides its wealth, or is caught at it.
    pub(super) fn file_levy(&mut self, rng: &mut Rng, home: usize, due: u64) -> Filing {
        let (rule, town) = (&rules().evasion, self.homes[home].town);
        let Some(&head) = self.homes[home].members.first() else {
            return Filing::Honest;
        };
        let scruples = morals(&self.lives[head]);
        let attempt = rule.attempt_permille * (255 - scruples) / 255;
        if due == 0 || u64::from(roll(rng, 1_000)) >= attempt {
            return Filing::Honest;
        }
        self.justice_totals.evasions += 1;
        if u64::from(roll(rng, 1_000)) >= self.office_catch(town, self.watch[town]) {
            self.justice_totals.evaded += due;
            return Filing::Hidden;
        }
        self.justice_totals.evaders_caught += 1;
        let spare = self.homes[home].coins.saturating_sub(due);
        let fine = (due * rule.penalty_multiple).min(spare);
        self.justice_totals.fines += fine;
        Filing::Caught { fine }
    }

    /// Month's end: pay a town's watch from its treasury; what it gets sets how much it notices.
    pub(super) fn monthly_watch_town(&mut self, world: &World, town: usize) {
        let rule = &rules().watch;
        let per_person = self
            .statute(town, council::WATCH)
            .unwrap_or(rule.cost_per_person_monthly);
        let cost = u64::from(world.towns[town].population) * per_person;
        let paid = self.treasury[town].min(cost);
        self.treasury[town] -= paid;
        self.markets[town].firm += paid;
        self.justice_totals.watch_paid += paid;
        let extra = (rule.max_permille - rule.base_permille) * paid / cost.max(1);
        self.watch[town] =
            self.office_watch(town, self.era_watch(town, rule.base_permille + extra));
    }

    /// Each adult acts on their weekly day: the poor and unscrupulous may steal.
    pub(super) fn weekly_crime(&mut self, world: &mut World) -> Vec<rumors::Offence> {
        let mut offences = Vec::new();
        if !self.justice {
            return offences;
        }
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        let thieves: Vec<(usize, usize)> = world
            .living
            .iter()
            .filter(|&&id| {
                self.lives[id].offset == self.day % DAYS_PER_WEEK
                    && world.people[id].age(month) >= rule.adult_age
            })
            .map(|&id| (id, world.people[id].town))
            .collect();
        let mut by_town: [Vec<usize>; TOWN_COUNT] = Default::default();
        for &id in &self.active_homes {
            by_town[self.homes[id].town].push(id);
        }
        let rng = world.rng.stream("campaign.crime").expect("crime stream");
        for (id, town) in thieves {
            let home = self.lives[id].household;
            let life = &self.lives[id];
            let desperate = self.homes[home].coins < rule.theft.poor_below_coins || life.hunger > 0;
            let urge = rule.theft.base_permille
                + if desperate {
                    rule.theft.desperate_permille
                } else {
                    0
                };
            let urge = self.era_theft(town, urge + self.crime_bonus(town));
            let chance = urge * (255 - morals(life)) / 255;
            if u64::from(roll(rng, 1_000)) >= chance {
                continue;
            }
            let pool = &by_town[town];
            if pool.is_empty() {
                continue;
            }
            let start = roll(rng, pool.len() as u64) as usize;
            let victim = pool
                .iter()
                .cycle()
                .skip(start)
                .take(pool.len().min(6))
                .copied()
                .find(|&other| {
                    other != home
                        && self.homes[other].coins >= rule.theft.victim_min_coins
                        && !self.homes[other].members.is_empty()
                });
            let Some(victim) = victim else { continue };
            let take = (self.homes[victim].coins * rule.theft.take_permille / 1_000)
                .min(rule.theft.take_cap);
            if take == 0 {
                continue;
            }
            let noticed = u64::from(roll(rng, 1_000)) < self.watch[town];
            let owner = self.homes[victim].members[0];
            self.justice_totals.thefts += 1;
            let name = world.people[id].name(id);
            if noticed {
                self.justice_totals.thieves_caught += 1;
                let fine = (take * rule.penalty.fine_multiple).min(self.homes[home].coins);
                transfer_to_treasury(&mut self.homes, &mut self.treasury, home, town, fine);
                self.justice_totals.fines += fine;
                self.shift_standing(
                    id,
                    [rule.penalty.family_standing, rule.penalty.town_standing],
                );
                let crime = self.event_add(
                    EventKind::Crime,
                    Some(town),
                    &[id, owner],
                    None,
                    format!("{name} intentó llevarse {take} monedas de un hogar vecino."),
                );
                offences.push(rumors::Offence {
                    thief: id,
                    victim: owner,
                    crime,
                    town,
                    noticed: true,
                });
                self.event_add(
                    EventKind::Justice,
                    Some(town),
                    &[id, owner],
                    Some(crime),
                    format!(
                        "La guardia de {} sorprendió a {name} y le impuso {fine} monedas de multa; no se llevó nada.",
                        TOWN_NAMES[town]
                    ),
                );
                continue;
            }
            let theft = take;
            transfer(&mut self.homes, victim, home, theft);
            self.justice_totals.stolen += theft;
            let crime = self.event_add(
                EventKind::Crime,
                Some(town),
                &[id, owner],
                None,
                format!("{name} se llevó {theft} monedas de un hogar vecino y nadie lo vio."),
            );
            offences.push(rumors::Offence {
                thief: id,
                victim: owner,
                crime,
                town,
                noticed: false,
            });
        }
        offences
    }
}

fn transfer_to_treasury(
    homes: &mut [Household],
    treasury: &mut [u64; TOWN_COUNT],
    home: usize,
    town: usize,
    amount: u64,
) {
    homes[home].coins -= amount;
    treasury[town] += amount;
}

impl World {
    /// A campaign with every rule set on, including law and justice. Justice needs the state:
    /// the watch is paid from the treasury.
    pub fn new_campaign_with_law(seed: u32, founders: u32, difficulty: Difficulty) -> Self {
        Self::new_campaign_with_options(
            seed,
            founders,
            difficulty,
            CampaignOptions {
                careers: true,
                trade: true,
                state: true,
                justice: true,
                rumors: false,
                unrest: false,
                polity: false,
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
                codes: false,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game where half the homes are rich and half poor, so theft has victims and thieves.
    fn unequal() -> (World, Campaign) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: true,
            rumors: false,
            unrest: false,
            polity: false,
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
            codes: false,
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        let mut campaign = world.campaign.take().unwrap();
        let active = campaign.active_homes.clone();
        for (i, &id) in active.iter().enumerate() {
            campaign.homes[id].coins = if i % 2 == 0 { 50_000 } else { 100 };
        }
        (world, campaign)
    }

    fn weeks(world: &mut World, campaign: &mut Campaign, weeks: u32) {
        for _ in 0..weeks * DAYS_PER_WEEK {
            campaign.day += 1;
            campaign.weekly_crime(world);
        }
    }

    #[test]
    fn a_town_that_sees_everything_stops_every_theft() {
        let (mut world, mut campaign) = unequal();
        campaign.watch = [1_000; TOWN_COUNT];
        let coins = campaign.total_coins();
        weeks(&mut world, &mut campaign, 8);
        let totals = campaign.justice_totals();
        assert!(totals.thefts > 20, "{totals:?}");
        assert_eq!(totals.thieves_caught, totals.thefts);
        assert_eq!(totals.stolen, 0);
        assert!(totals.fines > 0);
        assert_eq!(campaign.total_coins(), coins);
    }

    #[test]
    fn a_town_that_sees_nothing_loses_coins_to_thieves_but_not_money() {
        let (mut world, mut campaign) = unequal();
        campaign.watch = [0; TOWN_COUNT];
        let coins = campaign.total_coins();
        weeks(&mut world, &mut campaign, 8);
        let totals = campaign.justice_totals();
        assert!(totals.thefts > 20, "{totals:?}");
        assert_eq!(totals.thieves_caught, 0);
        assert!(totals.stolen > 0 && totals.fines == 0);
        assert_eq!(campaign.total_coins(), coins);
    }

    fn thefts_with(morals: u8) -> u32 {
        let (mut world, mut campaign) = unequal();
        for life in &mut campaign.lives {
            life.traits[1] = morals;
            life.traits[3] = morals;
            life.values[5] = morals;
            life.values[6] = morals;
        }
        weeks(&mut world, &mut campaign, 8);
        campaign.justice_totals().thefts
    }

    #[test]
    fn honest_people_steal_less_than_the_unscrupulous() {
        assert_eq!(thefts_with(255), 0);
        assert!(thefts_with(0) > 20);
    }

    #[test]
    fn the_watch_is_only_as_good_as_the_treasury_that_pays_it() {
        let (world, mut campaign) = unequal();
        let rule = &rules().watch;
        let cost = u64::from(world.towns[0].population) * rule.cost_per_person_monthly;
        campaign.treasury[0] = 0;
        campaign.monthly_watch_town(&world, 0);
        assert_eq!(campaign.watch_level(0), rule.base_permille);
        campaign.treasury[0] = cost * 2;
        let firm = campaign.markets[0].firm;
        campaign.monthly_watch_town(&world, 0);
        assert_eq!(campaign.watch_level(0), rule.max_permille);
        assert_eq!(campaign.treasury[0], cost);
        assert_eq!(campaign.markets[0].firm, firm + cost);
    }
}
