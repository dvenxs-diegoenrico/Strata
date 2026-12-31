//! The children's thefts of a week: who, how much, whose dice and in what order.
use super::*;

const WEEKS_A_YEAR: u32 = DAYS_PER_YEAR / DAYS_PER_WEEK;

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
            let age = world.people[offence.thief].age(campaign.day / DAYS_PER_MONTH);
            let take = u64::from(age) * 4;
            assert!(take <= 60);
            assert_eq!(offence.taken, if offence.noticed { 0 } else { take });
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

/// Children throw their own dice: nobody else's change by what they do.
#[test]
fn young_thefts_roll_only_their_own_dice() {
    let (mut world, mut campaign) = unequal();
    // Every stream there is has been used once.
    campaign.weekly_crime(&mut world);
    weeks(&mut world, &mut campaign, 1);
    let before = world.rng.export_states();
    assert!(!weeks(&mut world, &mut campaign, 1).is_empty());
    let after = world.rng.export_states();
    assert_eq!(before.len(), after.len());
    let moved: Vec<&str> = (before.iter().zip(&after))
        .filter(|(old, new)| old != new)
        .map(|(old, _)| old.name.as_str())
        .collect();
    assert_eq!(moved, ["campaign.minors"]);
}

/// Each reason has the chance the data gives it, and not another's.
#[test]
fn each_reason_has_its_own_chance() {
    let chances = &rules::minors().chances;
    let data = [
        chances.hunger,
        chances.sibling,
        chances.example,
        chances.upset,
        chances.dare,
        chances.wanting,
    ];
    assert_eq!(
        island(CampaignOptions::NONE)
            .campaign()
            .unwrap()
            .minors
            .chances,
        data
    );
    // Hungry, or with nothing but wanting it: only the chance of that reason counts.
    for (hunger, place) in [(50, 0), (0, 5)] {
        for raised in 0..6 {
            let (mut world, mut campaign) = unequal();
            for life in &mut campaign.lives {
                life.hunger = hunger;
            }
            campaign.watch = [0; MAX_TOWNS];
            campaign.minors.chances = [0; 6];
            campaign.minors.chances[raised] = CHANCE_OF;
            let some = !weeks(&mut world, &mut campaign, 1).is_empty();
            assert_eq!(some, raised == place, "hunger {hunger}, chance {raised}");
        }
    }
    let places = [
        Reason::Hunger,
        Reason::Sibling(0),
        Reason::Example(0),
        Reason::Upset,
        Reason::Dare(0),
        Reason::Wanting,
    ]
    .map(Reason::place);
    assert_eq!(places, [0, 1, 2, 3, 4, 5]);
}

/// Adults steal first and are talked about first, so what the children do moves none of it that day.
#[test]
fn children_come_after_the_adults() {
    let (mut world, campaign) = unequal();
    world.campaign = Some(campaign);
    let mut both = 0;
    for _ in 0..8 * DAYS_PER_WEEK {
        let from = world.campaign().unwrap().events().count();
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let today: Vec<&Event> = campaign.events().skip(from).collect();
        let young = |crime: &Event| world.people[crime.actors[0]].age(world.month) < 16;
        let crimes: Vec<bool> = (today.iter())
            .filter(|event| event.kind == EventKind::Crime)
            .map(|crime| young(crime))
            .collect();
        assert!(crimes.is_sorted(), "{crimes:?}");
        let talked: Vec<bool> = (today.iter())
            .filter(|event| event.kind == EventKind::Rumor)
            .filter_map(|event| campaign.event(event.cause?))
            .filter(|event| event.kind == EventKind::Crime && event.day == campaign.day)
            .map(young)
            .collect();
        assert!(talked.is_sorted(), "{talked:?}");
        both += u32::from(talked.contains(&false) && talked.contains(&true));
    }
    assert!(both > 0, "a day with both");
}
