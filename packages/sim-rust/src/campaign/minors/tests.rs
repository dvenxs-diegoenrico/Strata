//! Why a child takes something, and what a theft moves. Each reason is put in place by hand.
use super::rules::{minors, CHANCE_OF};
use super::*;

const WEEKS_A_YEAR: u32 = DAYS_PER_YEAR / DAYS_PER_WEEK;

fn island(options: CampaignOptions) -> World {
    let options = CampaignOptions {
        state: true,
        justice: true,
        rumors: true,
        minors: true,
        ..options
    };
    World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options)
}

/// Half the homes rich and half poor, and nobody with any scruple; every child who can steal does.
fn unequal() -> (World, Campaign) {
    let mut world = island(CampaignOptions::NONE);
    let mut campaign = world.campaign.take().unwrap();
    for (i, id) in campaign.active_homes.clone().into_iter().enumerate() {
        campaign.homes[id].coins = if i % 2 == 0 { 50_000 } else { 100 };
    }
    let everybody: Vec<usize> = world.living.clone();
    scruples(&mut campaign, &everybody, 0);
    campaign.minors.chances = [CHANCE_OF; 6];
    (world, campaign)
}

fn scruples(campaign: &mut Campaign, people: &[usize], value: u8) {
    for &id in people {
        let life = &mut campaign.lives[id];
        (life.traits[1], life.traits[3]) = (value, value);
        (life.values[5], life.values[6]) = (value, value);
    }
}

/// The children's thefts of so many weeks, and nothing else.
fn weeks(world: &mut World, campaign: &mut Campaign, weeks: u32) -> Vec<Offence> {
    let mut offences = Vec::new();
    for _ in 0..weeks * DAYS_PER_WEEK {
        campaign.day += 1;
        offences.extend(campaign.weekly_young_thefts(world));
    }
    offences
}

/// A home with a child of 7 to 12, a small one and somebody grown; and two more children of the
/// town near the first one's age. Nobody is hungry, bold, upset or known to anybody.
struct Case {
    world: World,
    child: usize,
    small: usize,
    grown: usize,
    friends: [usize; 2],
}

fn case() -> Case {
    let mut world = island(CampaignOptions::NONE);
    let mut campaign = world.campaign.take().unwrap();
    for life in &mut campaign.lives {
        life.hunger = 0;
        life.traits[0] = 0;
        life.opinions.clear();
    }
    let age = |id: usize| world.people[id].age(0);
    let [child, small, grown] = (campaign.active_homes.iter())
        .find_map(|&home| {
            let one = |from: u32, to: u32| {
                let mut members = campaign.homes[home].members.iter().copied();
                members.find(|&id| (from..=to).contains(&age(id)))
            };
            Some([one(7, 12)?, one(0, 6)?, one(20, 60)?])
        })
        .unwrap();
    let friends: Vec<usize> = (world.living.iter().copied())
        .filter(|&id| {
            world.people[id].town == world.people[child].town
                && campaign.lives[id].household != campaign.lives[child].household
                && age(id).abs_diff(age(child)) <= 3
        })
        .take(2)
        .collect();
    world.campaign = Some(campaign);
    Case {
        world,
        child,
        small,
        grown,
        friends: [friends[0], friends[1]],
    }
}

impl Case {
    fn campaign(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    fn reason(&self) -> Option<Reason> {
        let campaign = self.world.campaign().unwrap();
        campaign.reason_to_steal(&self.world, self.child)
    }

    fn sentence(&mut self, thief: usize, owner: usize) -> usize {
        let text = "sentencia".to_owned();
        (self.campaign()).event_add(EventKind::Justice, None, &[thief, owner], None, text)
    }

    /// A theft of this child for this reason, and its event.
    fn steal(&mut self, reason: Reason, noticed: bool) -> (Option<Offence>, Event) {
        let mut campaign = self.world.campaign.take().unwrap();
        let home = campaign.lives[self.friends[0]].household;
        campaign.homes[home].coins = 50_000;
        let offence = campaign.young_theft(&self.world, self.child, home, reason, noticed);
        let crime = offence.map(|offence| campaign.events[offence.crime].clone());
        self.world.campaign = Some(campaign);
        (offence, crime.unwrap())
    }
}

#[test]
fn each_reason_is_found_and_the_strongest_wins() {
    let mut case = case();
    let (child, small, grown) = (case.child, case.small, case.grown);
    let [first, second] = case.friends;
    assert_eq!(case.reason(), Some(Reason::Wanting));

    // A dare: from a friend they think well of, and bold.
    case.campaign().lives[child].opinions = vec![(first, 30), (second, 30)];
    case.campaign().lives[second].traits[0] = 60;
    assert_eq!(case.reason(), Some(Reason::Dare(second)));
    case.campaign().lives[first].traits[0] = 60;
    assert_eq!(case.reason(), Some(Reason::Dare(first)), "the lowest id");
    case.campaign().lives[child].opinions = vec![(first, 30), (second, 31)];
    assert_eq!(case.reason(), Some(Reason::Dare(second)), "the best liked");
    case.campaign().lives[child].opinions = vec![(first, 29), (second, 29)];
    assert_eq!(case.reason(), Some(Reason::Wanting));
    case.campaign().lives[child].opinions = vec![(first, 30), (grown, 90)];
    case.campaign().lives[grown].traits[0] = 100;
    assert_eq!(case.reason(), Some(Reason::Dare(first)), "near their age");

    // An example: a sentence of somebody else at home, not one for robbing them.
    case.sentence(child, first);
    case.sentence(first, grown);
    assert_eq!(case.reason(), Some(Reason::Dare(first)));
    case.sentence(grown, first);
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    let lasts = minors().example_weeks * DAYS_PER_WEEK;
    case.campaign().day += lasts;
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    case.campaign().day += 1;
    assert_eq!(case.reason(), Some(Reason::Dare(first)));
    case.campaign().day -= 1;

    // Hunger: that of a small one at home, and above all their own.
    case.campaign().lives[grown].hunger = 90;
    assert_eq!(case.reason(), Some(Reason::Example(grown)));
    case.campaign().lives[small].hunger = 1;
    assert_eq!(case.reason(), Some(Reason::Sibling(small)));
    case.campaign().lives[child].hunger = 1;
    assert_eq!(case.reason(), Some(Reason::Hunger));
}

/// Anger or grief is a reason with the inner life on: before a dare, after an example.
#[test]
fn a_bad_moment_is_a_reason_with_the_inner_life_on() {
    let mut world = island(CampaignOptions {
        psyche: true,
        ..CampaignOptions::NONE
    });
    let mut upset = None;
    for _ in 0..DAYS_PER_YEAR {
        world.advance_day();
        let campaign = world.campaign.as_mut().unwrap();
        for life in &mut campaign.lives {
            life.hunger = 0;
        }
        let campaign = world.campaign.as_ref().unwrap();
        let reason = |&&id: &&usize| campaign.reason_to_steal(&world, id) == Some(Reason::Upset);
        upset = world.living.iter().find(reason).copied();
        if upset.is_some() {
            break;
        }
    }
    let child = upset.expect("a year brings some child grief or anger");
    let campaign = world.campaign.as_ref().unwrap();
    let mind = campaign.mind(child).unwrap();
    let mut calm = mind.clone();
    assert!(thefts::is_upset(mind));
    for feeling in [psyche::Feeling::Anger, psyche::Feeling::Grief] {
        calm.feelings = [0; 10];
        calm.feelings[feeling as usize] = 99;
        assert!(!thefts::is_upset(&calm));
        calm.feelings[feeling as usize] = 100;
        assert!(thefts::is_upset(&calm));
    }
    calm.feelings = [255; 10];
    calm.feelings[psyche::Feeling::Anger as usize] = 0;
    calm.feelings[psyche::Feeling::Grief as usize] = 0;
    assert!(!thefts::is_upset(&calm));

    let home = &campaign.homes[campaign.lives[child].household];
    let other = home.members.iter().copied().find(|&id| id != child);
    let other = other.expect("somebody at home");
    let friend = (world.living.iter().copied())
        .find(|&id| {
            id != child
                && world.people[id].town == world.people[child].town
                && world.people[id]
                    .age(world.month)
                    .abs_diff(world.people[child].age(world.month))
                    < 3
        })
        .unwrap();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.lives[child].opinions = vec![(friend, 100)];
    campaign.lives[friend].traits[0] = 100;
    let reason = |world: &World| world.campaign().unwrap().reason_to_steal(world, child);
    assert_eq!(reason(&world), Some(Reason::Upset));
    let text = "sentencia".to_owned();
    let campaign = world.campaign.as_mut().unwrap();
    campaign.event_add(EventKind::Justice, None, &[other, friend], None, text);
    assert_eq!(reason(&world), Some(Reason::Example(other)));
}

#[test]
fn only_a_living_child_of_these_ages_has_a_reason() {
    let mut case = case();
    let reason = |case: &Case, id: usize| {
        let campaign = case.world.campaign().unwrap();
        campaign.reason_to_steal(&case.world, id)
    };
    assert_eq!(reason(&case, case.child), Some(Reason::Wanting));
    assert_eq!(reason(&case, case.small), None);
    assert_eq!(reason(&case, case.grown), None);
    assert_eq!(reason(&case, usize::MAX), None);
    let child = case.child;
    case.world.people[child].died = Some(0);
    assert_eq!(reason(&case, child), None);
}

/// The words of a theft, its cause and what moves, for each reason, seen and unseen.
#[test]
fn a_theft_is_told_with_its_reason() {
    let mut case = case();
    let (child, small, grown) = (case.child, case.small, case.grown);
    let friend = case.friends[1];
    let hungry = |case: &mut Case, id: usize| {
        let text = "hambre".to_owned();
        let event = (case.campaign()).event_add(EventKind::Hunger, None, &[id], None, text);
        case.campaign().lives[id].hunger = 50;
        case.campaign().lives[id].hunger_cause = Some(event);
        event
    };
    let own = hungry(&mut case, child);
    let its = hungry(&mut case, small);
    let sentence = case.sentence(grown, friend);
    let name = |case: &Case, id: usize| case.world.people[id].name(id);
    let (who, fed, dared) = (name(&case, child), name(&case, small), name(&case, friend));
    let age = case.world.people[child].age(0);
    for (reason, why, cause) in [
        (
            Reason::Hunger,
            " porque pasaba hambre".to_owned(),
            Some(own),
        ),
        (
            Reason::Sibling(small),
            format!(" para dar de comer a {fed}"),
            Some(its),
        ),
        (
            Reason::Example(grown),
            " como había visto hacer en casa".to_owned(),
            Some(sentence),
        ),
        (Reason::Upset, " en un mal momento".to_owned(), None),
        (
            Reason::Dare(friend),
            format!(" por un reto de {dared}"),
            None,
        ),
        (Reason::Wanting, String::new(), None),
    ] {
        let before = case.campaign().minor_totals();
        let (offence, crime) = case.steal(reason, false);
        let offence = offence.unwrap();
        assert_eq!(
            crime.text,
            format!(
                "{who}, de {age} años, se llevó 60 monedas de un hogar vecino{why} y nadie lo vio."
            )
        );
        assert_eq!((crime.kind, crime.cause), (EventKind::Crime, cause));
        assert_eq!(crime.actors[0], child);
        assert_eq!((offence.thief, offence.taken), (child, 60));

        let (offence, crime) = case.steal(reason, true);
        assert_eq!(
            crime.text,
            format!("{who}, de {age} años, intentó llevarse 60 monedas de un hogar vecino{why}.")
        );
        assert_eq!(crime.cause, cause);
        assert_eq!(offence.unwrap().taken, 0);
        let after = case.campaign().minor_totals();
        assert_eq!(after.thefts, before.thefts + 2);
        assert_eq!(after.seen, before.seen + 1);
        let place = reason.place();
        assert_eq!(after.by_reason[place], before.by_reason[place] + 2);
        assert_eq!(after.by_reason.iter().sum::<u32>(), after.thefts);
    }
}

#[test]
fn nobody_under_seven_or_over_fifteen_steals_here() {
    let (mut world, mut campaign) = unequal();
    campaign.watch = [300; MAX_TOWNS];
    let offences = weeks(&mut world, &mut campaign, WEEKS_A_YEAR);
    assert!(offences.len() > 1_000, "{}", offences.len());
    let ages: std::collections::BTreeSet<u32> = (offences.iter())
        .map(|offence| {
            let day = campaign.events[offence.crime].day;
            world.people[offence.thief].age(day / DAYS_PER_MONTH)
        })
        .collect();
    assert_eq!(ages, (7..=15).collect());
    let totals = campaign.minor_totals();
    assert_eq!(totals.thefts as usize, offences.len());
    let seen = offences.iter().filter(|offence| offence.noticed).count();
    assert!(seen > 0 && seen < offences.len());
    assert_eq!(totals.seen as usize, seen);
}

#[test]
fn a_child_takes_at_most_sixty_and_no_coin_is_lost() {
    let (mut world, mut campaign) = unequal();
    campaign.watch = [300; MAX_TOWNS];
    let coins = campaign.total_coins();
    let mut stolen = 0;
    for _ in 0..DAYS_PER_YEAR {
        campaign.day += 1;
        let rich: Vec<u64> = campaign.homes.iter().map(|home| home.coins).collect();
        let offences = campaign.weekly_young_thefts(&mut world);
        assert_eq!(campaign.total_coins(), coins);
        for (home, before) in rich.into_iter().enumerate() {
            // Whatever a home lost that day, it lost to thieves of sixty at most, or in fines.
            let robbed = (offences.iter())
                .filter(|offence| campaign.lives[offence.victim].household == home)
                .count() as u64;
            let caught = (offences.iter())
                .any(|offence| offence.noticed && campaign.lives[offence.thief].household == home);
            let lost = before.saturating_sub(campaign.homes[home].coins);
            assert!(caught || lost <= robbed * 60, "{lost} in {robbed} thefts");
        }
        for offence in offences {
            assert_eq!(offence.taken, if offence.noticed { 0 } else { 60 });
            stolen += offence.taken;
        }
    }
    assert!(stolen > 0);
    assert_eq!(campaign.justice_totals().stolen, stolen);
}

#[test]
fn the_scrupulous_steal_less() {
    let [without, with] = [0, 100].map(|value| {
        let (mut world, mut campaign) = unequal();
        let everybody: Vec<usize> = world.living.clone();
        scruples(&mut campaign, &everybody, value);
        weeks(&mut world, &mut campaign, 8).len()
    });
    assert!(with > 0 && with * 4 < without * 3, "{with} of {without}");
}

/// The followed child steals in a planned week: it is told, nothing is asked and the week lived is
/// the one that was planned.
#[test]
fn a_followed_child_keeps_their_plan() {
    let live = |chance: u32| {
        let mut world = island(CampaignOptions {
            choices: true,
            ..CampaignOptions::NONE
        });
        let child = (world.living.iter().copied())
            .find(|&id| (8..14).contains(&world.people[id].age(0)))
            .unwrap();
        world.follow(child).unwrap();
        let page = world.year_page(child).unwrap();
        let free = page
            .options
            .iter()
            .find(|o| o.blocked.is_none() && !o.chosen);
        let first = free.unwrap().index;
        world.lean(child, first, true).unwrap();
        world.begin_year(child).unwrap();
        let campaign = world.campaign.as_mut().unwrap();
        scruples(campaign, &[child], 0);
        campaign.minors.chances = [chance; 6];
        for home in campaign.active_homes.clone() {
            campaign.homes[home].coins = 50_000;
        }
        for _ in 0..DAYS_PER_WEEK {
            world.advance_day();
            assert!(!world.waiting());
        }
        let campaign = world.campaign.as_ref().unwrap();
        let thefts = (campaign.events())
            .filter(|event| event.kind == EventKind::Crime && event.actors[0] == child)
            .count();
        let life = &campaign.lives[child];
        (thefts, campaign.year.clone(), life.activity)
    };
    let (none, planned, activity) = live(0);
    let (one, kept, same) = live(CHANCE_OF);
    assert_eq!([none, one], [0, 1]);
    assert_eq!(activity, same);
    assert_eq!(kept, planned);
    assert!(kept.unwrap().begun);
}
