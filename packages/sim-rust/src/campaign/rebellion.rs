//! Rebellion and civil war (DESIGN §8.3), first slice. A town that stays on the boil (unrest
//! at the seething level for several months) under a ruler with little legitimacy gets an
//! **organizer**: a real adult of the people who most values freedom and fairness and is most
//! outgoing. The rebellion then runs in monthly rounds. Each side's power is its clout (the
//! people plus the town's unrest against the owners and the faithful plus the ruler's
//! legitimacy); the gap moves a momentum counter, and every round some adults from both sides
//! die in the fighting. The war ends when momentum passes the winning mark either way, when the
//! organizer dies, or in a stalemate that ends in a concession.
//!
//! A rebel victory seats the organizer as ruler with the people's preferred statutes; a
//! government victory restores order. Nothing is random: victims are picked by day and index.
//! No coins move, so `total_coins` is unaffected (a death inherits as any other).
//!
//! Switched on per game and recorded in the save header, so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    seething_at: u32,
    seething_months: u32,
    legitimacy_below: u32,
    momentum_to_win: i64,
    momentum_divisor: i64,
    max_rounds: u32,
    unrest_share: u32,
    deficit_share: u32,
    residents_per_casualty: u32,
    after_rebel_win: AfterWin,
    after_government_win: AfterLoss,
    stalemate_unrest: u32,
}

#[derive(Deserialize)]
struct AfterWin {
    legitimacy: i64,
    unrest: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AfterLoss {
    legitimacy_gain: i64,
    unrest: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/rebellion.json"))
                .expect("Strata rebellion data");
        assert!(rules.momentum_divisor > 0 && rules.max_rounds > 0);
        rules
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rebellion {
    pub organizer: usize,
    pub since_day: u32,
    pub rounds: u32,
    pub momentum: i64,
    event: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RebellionTotals {
    pub risings: u32,
    pub rebel_wins: u32,
    pub government_wins: u32,
    pub stalemates: u32,
    pub dead: u32,
}

impl Campaign {
    pub fn rebellion_enabled(&self) -> bool {
        self.rebellion_on
    }

    pub fn rebellion(&self, town: usize) -> Option<Rebellion> {
        self.rebellions.get(town).copied().flatten()
    }

    pub fn rebellion_totals(&self) -> RebellionTotals {
        self.rebellion_totals
    }

    fn pick_organizer(&self, people: &[usize]) -> Option<usize> {
        people.iter().copied().max_by_key(|&id| {
            let life = &self.lives[id];
            (
                u32::from(life.values[4]) + u32::from(life.values[6]) + u32::from(life.traits[2]),
                std::cmp::Reverse(id),
            )
        })
    }

    /// Kill `count` living adults of a side, picked by day and index.
    pub(super) fn fall(
        &mut self,
        world: &mut World,
        side: &[usize],
        spare: usize,
        count: usize,
        event: usize,
    ) -> u32 {
        let mut killed = 0;
        if side.is_empty() {
            return 0;
        }
        for i in 0..count {
            let start = (self.day as usize * 31 + i * 97) % side.len();
            let victim = (0..side.len())
                .map(|k| side[(start + k) % side.len()])
                .find(|&id| id != spare && world.people[id].died.is_none());
            if let Some(id) = victim {
                self.die(world, id, DeathCause::War, Some(event));
                killed += 1;
            }
        }
        killed
    }

    /// Month's end: watch the boil, start rebellions, run the rounds of those under way.
    pub(super) fn monthly_rebellion(&mut self, world: &mut World) {
        if !self.rebellion_on {
            return;
        }
        let rule = rules();
        for town in 0..self.town_count {
            self.seething[town] = if self.unrest[town] >= rule.seething_at {
                self.seething[town] + 1
            } else {
                0
            };
            let Some(seat) = self.seat(town) else {
                continue;
            };
            let groups = self.grouping(world, town);
            let clout = self.clouts[town].clout;
            let name = TOWN_NAMES[town];
            let Some(mut war) = self.rebellion(town) else {
                if self.seething[town] >= rule.seething_months
                    && seat.legitimacy < rule.legitimacy_below
                {
                    if let Some(organizer) = self.pick_organizer(&groups[1]) {
                        let who = world.people[organizer].name(organizer);
                        let event = self.event_add(
                            EventKind::War,
                            Some(town),
                            &[organizer, seat.ruler],
                            self.last_unrest[town],
                            format!("{who} levanta a {name} contra el gobierno."),
                        );
                        self.rebellions[town] = Some(Rebellion {
                            organizer,
                            since_day: self.day,
                            rounds: 0,
                            momentum: 0,
                            event,
                        });
                        self.rebellion_totals.risings += 1;
                    }
                }
                continue;
            };
            // One round of fighting.
            war.rounds += 1;
            let rebels = i64::from(
                clout[1]
                    + self.unrest[town] / rule.unrest_share
                    + (1_000 - seat.legitimacy) / rule.deficit_share,
            );
            let government = i64::from(clout[0] + clout[2] + seat.legitimacy / 2);
            war.momentum += (rebels - government) / rule.momentum_divisor;
            let count = 1 + (world.towns[town].population / rule.residents_per_casualty) as usize;
            let loyal: Vec<usize> = groups[0].iter().chain(&groups[2]).copied().collect();
            let lost = self.fall(world, &groups[1], war.organizer, count, war.event)
                + self.fall(world, &loyal, war.organizer, count, war.event);
            self.rebellion_totals.dead += lost;
            self.event_add(
                EventKind::War,
                Some(town),
                &[],
                Some(war.event),
                format!(
                    "Combates en {name}, ronda {}: {lost} muertos; la ventaja es de {}.",
                    war.rounds,
                    if war.momentum >= 0 {
                        "los rebeldes"
                    } else {
                        "el gobierno"
                    }
                ),
            );
            let organizer_alive = world.people[war.organizer].died.is_none();
            self.rebellions[town] = Some(war);
            if organizer_alive && war.momentum >= rule.momentum_to_win {
                self.rebels_win(world, town, war);
            } else if !organizer_alive || war.momentum <= -rule.momentum_to_win {
                self.government_wins(world, town, war);
            } else if war.rounds >= rule.max_rounds {
                self.stalemate(world, town, war);
            }
        }
    }

    fn rebels_win(&mut self, world: &World, town: usize, war: Rebellion) {
        let rule = &rules().after_rebel_win;
        self.rebellion_totals.rebel_wins += 1;
        self.rebellions[town] = None;
        self.install(
            world,
            town,
            war.organizer,
            rule.legitimacy,
            "tras la victoria de la rebelión",
            Some(war.event),
        );
        let laws = Self::people_laws();
        if let Some(seat) = self.seats[town].as_mut() {
            seat.laws = laws;
            seat.levy_permille = Self::levy_option(laws);
        }
        self.unrest[town] = rule.unrest;
    }

    fn government_wins(&mut self, world: &mut World, town: usize, war: Rebellion) {
        let rule = &rules().after_government_win;
        self.rebellion_totals.government_wins += 1;
        self.rebellions[town] = None;
        if world.people[war.organizer].died.is_none() {
            self.die(world, war.organizer, DeathCause::War, Some(war.event));
        }
        if let Some(seat) = self.seats[town].as_mut() {
            seat.legitimacy =
                (i64::from(seat.legitimacy) + rule.legitimacy_gain).clamp(0, 1_000) as u32;
        }
        self.unrest[town] = rule.unrest;
        self.event_add(
            EventKind::War,
            Some(town),
            &[],
            Some(war.event),
            format!("El gobierno aplasta la rebelión de {}.", TOWN_NAMES[town]),
        );
    }

    fn stalemate(&mut self, world: &World, town: usize, war: Rebellion) {
        self.rebellion_totals.stalemates += 1;
        self.rebellions[town] = None;
        self.unrest[town] = rules().stalemate_unrest;
        self.concede_works(town);
        let _ = world;
        self.event_add(
            EventKind::War,
            Some(town),
            &[],
            Some(war.event),
            format!(
                "La rebelión de {} se apaga sin vencedor; el gobierno concede obras.",
                TOWN_NAMES[town]
            ),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boiling() -> (World, Campaign) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: false,
            rumors: false,
            unrest: true,
            polity: true,
            council: true,
            rebellion: true,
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
        campaign.rebellion_totals = RebellionTotals::default();
        (world, campaign)
    }

    fn lit(campaign: &mut Campaign, town: usize) {
        campaign.seething[town] = 5;
        campaign.unrest[town] = 600;
        campaign.seats[town].as_mut().unwrap().legitimacy = 100;
    }

    #[test]
    fn a_town_that_boils_under_a_weak_ruler_gets_a_real_organizer() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.monthly_rebellion(&mut world);
        let war = campaign.rebellion(0).expect("a rising");
        assert!(campaign.grouping(&world, 0)[1].contains(&war.organizer));
        assert_eq!(campaign.rebellion_totals().risings, 1);
        // A calm town or a legitimate ruler gets none.
        assert!(campaign.rebellion(1).is_none());
    }

    #[test]
    fn a_legitimate_ruler_is_not_rebelled_against() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.seats[0].as_mut().unwrap().legitimacy = 900;
        campaign.monthly_rebellion(&mut world);
        assert!(campaign.rebellion(0).is_none());
    }

    #[test]
    fn rebels_who_win_seat_their_organizer_with_the_laws_of_the_people() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.monthly_rebellion(&mut world);
        let mut war = campaign.rebellion(0).unwrap();
        war.momentum = rules().momentum_to_win;
        campaign.rebels_win(&world, 0, war);
        let seat = campaign.seat(0).unwrap();
        assert_eq!(seat.ruler, war.organizer);
        assert_eq!(seat.laws, Campaign::people_laws());
        assert_eq!(seat.legitimacy, rules().after_rebel_win.legitimacy as u32);
        assert!(campaign.rebellion(0).is_none());
        assert_eq!(campaign.rebellion_totals().rebel_wins, 1);
    }

    #[test]
    fn a_government_victory_kills_the_organizer_and_restores_order() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.monthly_rebellion(&mut world);
        let war = campaign.rebellion(0).unwrap();
        let ruler = campaign.seat(0).unwrap().ruler;
        campaign.government_wins(&mut world, 0, war);
        assert!(world.people[war.organizer].died.is_some());
        assert_eq!(campaign.seat(0).unwrap().ruler, ruler);
        assert_eq!(campaign.unrest(0), rules().after_government_win.unrest);
        assert!(campaign.rebellion(0).is_none());
    }

    #[test]
    fn the_fighting_kills_both_sides_but_spares_the_organizer_and_the_money() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.monthly_rebellion(&mut world);
        let war = campaign.rebellion(0).unwrap();
        let coins = campaign.total_coins();
        let before = world.living.len();
        for _ in 0..3 {
            campaign.day += 1;
            campaign.monthly_rebellion(&mut world);
        }
        assert!(world.living.len() < before);
        assert!(campaign.rebellion_totals().dead >= 2);
        assert!(world.people[war.organizer].died.is_none());
        assert_eq!(campaign.total_coins(), coins);
    }

    #[test]
    fn a_stalemate_ends_in_a_concession_on_works() {
        let (mut world, mut campaign) = boiling();
        lit(&mut campaign, 0);
        campaign.seats[0].as_mut().unwrap().laws[council::WORKS] = 0;
        campaign.monthly_rebellion(&mut world);
        let war = campaign.rebellion(0).unwrap();
        campaign.stalemate(&world, 0, war);
        assert_eq!(campaign.seat(0).unwrap().laws[council::WORKS], 1);
        assert_eq!(campaign.unrest(0), rules().stalemate_unrest);
        assert_eq!(campaign.rebellion_totals().stalemates, 1);
    }
}
