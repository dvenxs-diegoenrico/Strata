//! The year plan of the followed life (`choices` rules): a page of leanings, each costing some of
//! the weeks that life has free. What a leaning does is what its activity already does, so the
//! page offers only what any resident of that age, home and town could do by themselves.
use super::{
    people::is_neighbour,
    rules::{life, verbs, STAGES},
    *,
};
use serde::Deserialize;
use std::sync::OnceLock;

const DAYS_PER_WEEK_OF_PLAN: u32 = 7;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawYears {
    year_weeks: u32,
    min_free_weeks: u32,
    owed_weeks: BTreeMap<String, u32>,
    small_child: SmallChild,
    rival_opinion: i8,
    leanings: Vec<RawLeaning>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SmallChild {
    under_age: u32,
    weeks: u32,
    max_weeks: u32,
}

#[derive(Deserialize)]
struct RawLeaning {
    activity: String,
    weeks: u32,
    label: String,
    gives: String,
    #[serde(default)]
    costs: String,
}

struct Leaning {
    activity: Activity,
    weeks: u32,
    label: &'static str,
    gives: &'static str,
    costs: &'static str,
}

struct Years {
    year_weeks: u32,
    min_free_weeks: u32,
    owed_weeks: [u32; STAGES.len()],
    small_child: SmallChild,
    rival_opinion: i8,
    /// A leaning's position here is its id.
    leanings: Vec<Leaning>,
}

fn leak(text: String) -> &'static str {
    // Rules tables live for the whole run, like every other data table.
    Box::leak(text.into_boxed_str())
}

fn years() -> &'static Years {
    static YEARS: OnceLock<Years> = OnceLock::new();
    YEARS.get_or_init(|| {
        let raw: RawYears =
            serde_json::from_str(include_str!("../../../../data/people/years.json"))
                .expect("Strata year data");
        let owed_weeks = STAGES.map(|stage| *raw.owed_weeks.get(stage).expect("owed weeks"));
        assert!(
            owed_weeks.iter().all(|&weeks| weeks <= raw.year_weeks),
            "a stage owes no more than the year"
        );
        for (index, row) in raw.leanings.iter().enumerate() {
            assert!(
                (1..=raw.year_weeks).contains(&row.weeks),
                "a leaning fits in the year"
            );
            assert!(
                !row.label.is_empty() && !row.gives.is_empty(),
                "a leaning says what it is and gives"
            );
            assert!(
                raw.leanings[..index]
                    .iter()
                    .all(|other| other.activity != row.activity),
                "one leaning per activity"
            );
        }
        Years {
            year_weeks: raw.year_weeks,
            min_free_weeks: raw.min_free_weeks,
            owed_weeks,
            small_child: raw.small_child,
            rival_opinion: raw.rival_opinion,
            leanings: raw
                .leanings
                .into_iter()
                .map(|row| Leaning {
                    activity: Activity::ALL
                        .into_iter()
                        .find(|activity| activity.key() == row.activity)
                        .expect("a leaning names an activity"),
                    weeks: row.weeks,
                    label: leak(row.label),
                    gives: leak(row.gives),
                    costs: leak(row.costs),
                })
                .collect(),
        }
    })
}

/// One row of the page. `index` names the leaning, whatever rows this age is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeaningOption {
    pub index: usize,
    pub label: &'static str,
    pub gives: &'static str,
    pub costs: &'static str,
    pub days: u32,
    pub chosen: bool,
    /// Why it cannot be taken up right now.
    pub blocked: Option<&'static str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearPage {
    pub person: usize,
    pub age: u32,
    pub free_days: u32,
    pub left_days: u32,
    pub last_year: Vec<String>,
    pub options: Vec<LeaningOption>,
    pub begun: bool,
}

impl Campaign {
    /// Weeks of the year not already owed to the stage of life and to small children. The
    /// character still decides how to spend the owed ones.
    fn free_weeks(&self, world: &World, person: usize) -> u32 {
        let rules = years();
        let age = world.people[person].age(world.month);
        let small = self.lives[person]
            .children
            .iter()
            .filter(|&&child| {
                let child = &world.people[child];
                child.died.is_none() && child.age(world.month) < rules.small_child.under_age
            })
            .count() as u32;
        let owed = rules.owed_weeks[life().stage(age)]
            + (small * rules.small_child.weeks).min(rules.small_child.max_weeks);
        rules
            .year_weeks
            .saturating_sub(owed)
            .max(rules.min_free_weeks)
    }

    /// Whether this person could do it at all today, apart from the time it takes.
    fn hindrance(&self, world: &World, person: usize, activity: Activity) -> Option<&'static str> {
        let home = self.lives[person].household;
        if verbs()[activity as usize].unaffordable(self.homes[home].coins) {
            return Some("En casa no alcanza el dinero.");
        }
        let rival = |&(peer, opinion): &(usize, i8)| {
            opinion <= years().rival_opinion
                && is_neighbour(
                    &world.people,
                    &self.lives,
                    peer,
                    world.people[person].town,
                    home,
                )
        };
        (activity == Activity::Quarrel && !self.lives[person].opinions.iter().any(rival))
            .then_some("No tienes rivales.")
    }

    /// The page of a living person who has `chosen` these leanings.
    fn page(&self, world: &World, person: usize, chosen: &[usize]) -> YearPage {
        let rules = years();
        let age = world.people[person].age(world.month);
        let stage = life().stage(age);
        let free = self.free_weeks(world, person);
        let planned: u32 = chosen
            .iter()
            .filter_map(|&index| rules.leanings.get(index))
            .map(|leaning| leaning.weeks)
            .sum();
        let left = free.saturating_sub(planned);
        let options = rules
            .leanings
            .iter()
            .enumerate()
            .filter(|(_, leaning)| verbs()[leaning.activity as usize].allows(stage))
            .map(|(index, leaning)| {
                let taken = chosen.contains(&index);
                LeaningOption {
                    index,
                    label: leaning.label,
                    gives: leaning.gives,
                    costs: leaning.costs,
                    days: leaning.weeks * DAYS_PER_WEEK_OF_PLAN,
                    chosen: taken,
                    // A chosen row can always be put down again.
                    blocked: if taken {
                        None
                    } else {
                        self.hindrance(world, person, leaning.activity)
                            .or((leaning.weeks > left).then_some("No te quedan días."))
                    },
                }
            })
            .collect();
        YearPage {
            person,
            age,
            free_days: free * DAYS_PER_WEEK_OF_PLAN,
            left_days: left * DAYS_PER_WEEK_OF_PLAN,
            last_year: Vec::new(),
            options,
            begun: false,
        }
    }
}

impl World {
    /// The year's page of the followed life. Nobody else has one.
    pub fn year_page(&self, person: usize) -> Option<YearPage> {
        let campaign = self.campaign.as_ref()?;
        if !campaign.choices_on
            || self.finished()
            || campaign.followed() != Some(person)
            || self.people.get(person)?.died.is_some()
        {
            return None;
        }
        Some(campaign.page(self, person, &[]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};

    /// A followed adult of a fresh island, with the layer on.
    fn followed() -> (World, usize) {
        let options = CampaignOptions {
            choices: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        world.advance_day();
        let person = world
            .living
            .iter()
            .copied()
            .find(|&id| (30..50).contains(&world.people[id].age(world.month)))
            .expect("an adult");
        world.follow(person).unwrap();
        (world, person)
    }

    fn reason(page: &YearPage, label: &str) -> Option<&'static str> {
        let option = page.options.iter().find(|option| option.label == label);
        option.expect("listed").blocked
    }

    #[test]
    fn the_page_never_offers_more_than_the_home_can_pay() {
        let (mut world, person) = followed();
        let campaign = world.campaign.as_mut().unwrap();
        let home = campaign.lives[person].household;
        for (coins, help, treat) in [(100, true, true), (150, false, true), (151, false, false)] {
            world.campaign.as_mut().unwrap().homes[home].coins = coins;
            let page = world.year_page(person).unwrap();
            let poor = Some("En casa no alcanza el dinero.");
            assert_eq!(reason(&page, "Echar una mano"), poor.filter(|_| help));
            assert_eq!(reason(&page, "Darse un gusto"), poor.filter(|_| treat));
        }
    }

    #[test]
    fn standing_up_to_a_rival_needs_a_living_rival_in_town() {
        let (mut world, person) = followed();
        let town = world.people[person].town;
        let campaign = world.campaign.as_mut().unwrap();
        let home = campaign.lives[person].household;
        let peer = world
            .living
            .iter()
            .copied()
            .find(|&id| world.people[id].town == town && campaign.lives[id].household != home)
            .expect("a neighbour");
        for (opinion, blocked) in [(-49, Some("No tienes rivales.")), (-50, None)] {
            world.campaign.as_mut().unwrap().lives[person].opinions = vec![(peer, opinion)];
            let page = world.year_page(person).unwrap();
            assert_eq!(reason(&page, "Plantar cara a un rival"), blocked);
        }
    }

    #[test]
    fn small_children_never_take_more_than_nine_weeks() {
        let (mut world, person) = followed();
        let small: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].age(world.month) < 5)
            .take(5)
            .collect();
        assert_eq!(small.len(), 5);
        for (children, weeks) in [(2, 12), (3, 9), (5, 9)] {
            world.campaign.as_mut().unwrap().lives[person].children = small[..children].to_vec();
            let page = world.year_page(person).unwrap();
            assert_eq!(page.free_days, weeks * 7, "{children} small children");
        }
    }

    #[test]
    fn there_is_no_page_once_the_game_is_over() {
        let (mut world, person) = followed();
        world.month = world.end_month();
        assert!(world.finished() && world.people[person].died.is_none());
        assert!(world.year_page(person).is_none());
    }

    #[test]
    fn a_chosen_leaning_takes_its_weeks_from_the_rest() {
        let (world, person) = followed();
        let campaign = world.campaign().unwrap();
        let open = world.year_page(person).unwrap();
        let labor = open.options.iter().find(|o| o.label == "Trabajar más");
        let labor = labor.expect("listed").index;
        let page = campaign.page(&world, person, &[labor]);
        assert_eq!(page.left_days, page.free_days - 12 * 7);
        assert!(page.options.iter().all(|o| o.chosen == (o.index == labor)));
        assert_eq!(reason(&page, "Trabajar más"), None, "it can be put down");
        for option in page.options.iter().filter(|o| !o.chosen) {
            if option.days > page.left_days {
                assert!(option.blocked.is_some(), "{}", option.label);
            }
        }
        assert_eq!(reason(&page, "Estudiar"), Some("No te quedan días."));
    }
}
