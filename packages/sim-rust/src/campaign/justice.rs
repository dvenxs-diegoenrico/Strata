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
use super::moments::Levy;
use super::*;
use crate::rng::Rng;
use serde::Deserialize;
use std::sync::OnceLock;

mod evasion;
pub(super) use evasion::Filing;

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

/// From this age on people steal by the rules of this file.
pub(super) fn adult_age() -> u32 {
    rules().adult_age
}

/// A theft about to be committed, and how it is told.
pub(super) struct Attempt {
    pub thief: usize,
    /// The home it is from.
    pub victim: usize,
    /// The guards see it: it is foiled.
    pub noticed: bool,
    /// The event that led to it.
    pub cause: Option<usize>,
    /// The most coins the thief carries off, besides what limits any theft.
    pub cap: u64,
    /// The thief as the event names them, and what it says of why.
    pub who: String,
    pub why: String,
}

/// 0 (no scruples) to 255, from the traits and values that make people law-abiding.
pub(super) fn morals(life: &Life) -> u64 {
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

    pub(super) fn base_watch() -> [u64; MAX_TOWNS] {
        [rules().watch.base_permille; MAX_TOWNS]
    }

    /// Decide whether a taxed household pays honestly, hides its wealth, or is caught at it.
    pub(super) fn file_levy(&mut self, world: &mut World, mut levy: Levy) -> Filing {
        let rule = &rules().evasion;
        let head = self.homes[levy.home].members.first();
        let Some(&head) = head.filter(|_| levy.due > 0) else {
            return Filing::Honest;
        };
        let scruples = morals(&self.lives[head]);
        let rng = world.rng.stream("campaign.crime").expect("crime stream");
        let dice = u64::from(roll(rng, 1_000));
        let hides = dice < rule.attempt_permille * (255 - scruples) / 255;
        if hides {
            levy.noticed = u64::from(roll(rng, 1_000)) < self.evader_catch(levy.town);
        }
        if dice < rule.attempt_permille {
            if let Some(filing) = self.levy_chance(world, &mut levy, hides) {
                return filing;
            }
        }
        if hides {
            self.hide_levy(&levy)
        } else {
            Filing::Honest
        }
    }

    /// Month's end: pay a town's watch from its treasury; what it gets sets how much it notices.
    pub(super) fn monthly_watch_town(&mut self, world: &World, town: usize) {
        let rule = &rules().watch;
        let per_person = self
            .statute(town, council::WATCH)
            .unwrap_or(rule.cost_per_person_monthly);
        let cost = self.indexed(u64::from(world.towns[town].population) * per_person);
        let paid = self.treasury[town].min(cost);
        self.treasury[town] -= paid;
        self.markets[town].firm += paid;
        self.justice_totals.watch_paid += paid;
        let extra = (rule.max_permille - rule.base_permille) * paid / cost.max(1);
        let extra = self
            .worked(town, Area::Watch, extra)
            .min(1_000 - rule.base_permille);
        self.watch[town] =
            self.office_watch(town, self.era_watch(town, rule.base_permille + extra));
    }

    /// Poor or hungry enough to look at what others have.
    pub(super) fn desperate(&self, id: usize) -> bool {
        let life = &self.lives[id];
        self.homes[life.household].coins < rules().theft.poor_below_coins || life.hunger > 0
    }

    /// What a thief would carry off from a home, and the fine if the watch sees.
    pub(super) fn theft_terms(&self, victim: usize) -> (u64, u64) {
        let rule = rules();
        let take =
            (self.homes[victim].coins * rule.theft.take_permille / 1_000).min(rule.theft.take_cap);
        (take, take * rule.penalty.fine_multiple)
    }

    /// A better-off home of the town a thief from `home` comes upon.
    pub(super) fn easy_home(&self, pool: &[usize], home: usize, rng: &mut Rng) -> Option<usize> {
        if pool.is_empty() {
            return None;
        }
        let start = roll(rng, pool.len() as u64) as usize;
        pool.iter()
            .cycle()
            .skip(start)
            .take(pool.len().min(6))
            .copied()
            .find(|&other| {
                other != home
                    && self.homes[other].coins >= rules().theft.victim_min_coins
                    && !self.homes[other].members.is_empty()
            })
            .filter(|&other| self.theft_terms(other).0 > 0)
    }

    /// A theft by an adult, a resident or by an answer (`cause`).
    pub(super) fn steal(
        &mut self,
        world: &World,
        thief: usize,
        victim: usize,
        noticed: bool,
        cause: Option<usize>,
    ) -> Option<rumors::Offence> {
        let theft = Attempt {
            thief,
            victim,
            noticed,
            cause,
            cap: rules().theft.take_cap,
            who: world.people[thief].name(thief),
            why: String::new(),
        };
        self.commit(world, theft)
    }

    /// The theft itself: seen, it is fined and nothing is taken; unseen, the coin changes homes.
    /// `None` when there is nothing left to take.
    pub(super) fn commit(&mut self, world: &World, theft: Attempt) -> Option<rumors::Offence> {
        let Attempt {
            thief,
            victim,
            noticed,
            cause,
            cap,
            who,
            why,
        } = theft;
        let rule = rules();
        let town = world.people[thief].town;
        let home = self.lives[thief].household;
        let owner = *self.homes[victim].members.first()?;
        let take = self.theft_terms(victim).0.min(cap);
        let fine = take * rule.penalty.fine_multiple;
        if take == 0 {
            return None;
        }
        self.justice_totals.thefts += 1;
        let name = world.people[thief].name(thief);
        let text = if noticed {
            format!("{who} intentó llevarse {take} monedas de un hogar vecino{why}.")
        } else {
            format!("{who} se llevó {take} monedas de un hogar vecino{why} y nadie lo vio.")
        };
        let fine = fine.min(self.homes[home].coins);
        if noticed {
            self.justice_totals.thieves_caught += 1;
            transfer_to_treasury(&mut self.homes, &mut self.treasury, home, town, fine);
            self.justice_totals.fines += fine;
            self.shift_standing(
                thief,
                [rule.penalty.family_standing, rule.penalty.town_standing],
            );
        } else {
            transfer(&mut self.homes, victim, home, take);
            self.justice_totals.stolen += take;
            self.unseen_thefts[town] += 1;
        }
        let crime = self.event_add(EventKind::Crime, Some(town), &[thief, owner], cause, text);
        if noticed {
            // Nothing was taken: a scare for that home, and not a robbery.
            self.psyche_tone(crime, -1);
            let sentence = self.event_add(
                EventKind::Justice,
                Some(town),
                &[thief, owner],
                Some(crime),
                format!(
                    "La guardia de {} sorprendió a {name} y le impuso {fine} monedas de multa; no se llevó nada.",
                    TOWN_NAMES[town]
                ),
            );
            self.psyche_tone(sentence, -1);
        }
        Some(rumors::Offence {
            thief,
            victim: owner,
            crime,
            town,
            noticed,
            taken: if noticed { 0 } else { take },
        })
    }

    /// Whether the guards saw this theft: then it took nothing, and their own event, right after it,
    /// names the thief to everyone. Nobody knows whose the others were.
    pub(super) fn was_foiled(&self, crime: &Event) -> bool {
        let after = self.events.get(crime.id + 1);
        crime.kind == EventKind::Crime
            && after
                .is_some_and(|next| next.kind == EventKind::Justice && next.cause == Some(crime.id))
    }

    /// Each adult acts on their weekly day: the poor and unscrupulous may steal.
    pub(super) fn weekly_crime(&mut self, world: &mut World) -> Vec<rumors::Offence> {
        // What an answered moment took between days is talked about with today's, unless whoever
        // would complain has died since.
        let mut offences = std::mem::take(&mut self.moments.offences);
        offences.retain(|offence| world.people[offence.victim].died.is_none());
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
        let mut by_town: [Vec<usize>; MAX_TOWNS] = Default::default();
        for &id in &self.active_homes {
            by_town[self.homes[id].town].push(id);
        }
        for (id, town) in thieves {
            let home = self.lives[id].household;
            let urge = rule.theft.base_permille
                + if self.desperate(id) {
                    rule.theft.desperate_permille
                } else {
                    0
                };
            let urge = self.era_theft(town, urge + self.crime_bonus(town));
            let chance = urge * (255 - morals(&self.lives[id])) / 255;
            let rng = world.rng.stream("campaign.crime").expect("crime stream");
            let r = u64::from(roll(rng, 1_000));
            if r >= chance {
                if r < urge && self.choices_on {
                    self.resist(world, id, &by_town[town]);
                }
                continue;
            }
            let Some(victim) = self.easy_home(&by_town[town], home, rng) else {
                continue;
            };
            let noticed = u64::from(roll(rng, 1_000)) < self.watch[town];
            if self.tempted(id, victim, noticed, moments::STEAL) {
                continue;
            }
            offences.extend(self.steal(world, id, victim, noticed, None));
        }
        offences
    }
}

fn transfer_to_treasury(
    homes: &mut [Household],
    treasury: &mut [u64; MAX_TOWNS],
    home: usize,
    town: usize,
    amount: u64,
) {
    homes[home].coins -= amount;
    treasury[town] += amount;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game where half the homes are rich and half poor, so theft has victims and thieves.
    fn unequal() -> (World, Campaign) {
        let options = CampaignOptions {
            state: true,
            justice: true,
            ..CampaignOptions::NONE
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
        campaign.watch = [1_000; MAX_TOWNS];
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
        campaign.watch = [0; MAX_TOWNS];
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
