use super::*;

fn island(daily_bread: bool) -> (World, Campaign) {
    let options = CampaignOptions {
        daily_bread,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    let campaign = world.campaign.take().expect("daily campaign");
    (world, campaign)
}

/// A home with an adult and somebody else in it, the adult first.
fn family(world: &World, campaign: &Campaign) -> (usize, usize) {
    let home = campaign.active_homes.iter().copied().find(|&home| {
        let members = &campaign.homes[home].members;
        members.len() > 1 && (20..60).contains(&world.people[members[0]].age(0))
    });
    let home = home.expect("a family");
    (home, campaign.homes[home].members[0])
}

#[test]
fn a_small_town_keeps_back_less_before_it_pays() {
    let (_world, mut campaign) = island(true);
    campaign.coin_index = 1_000;
    assert_eq!(campaign.kept_from_wages(220), 1_000);
    assert_eq!(campaign.kept_from_wages(900), 1_000);
    assert_eq!(campaign.kept_from_wages(110), 500);
    assert_eq!(campaign.kept_from_wages(0), 0);
    // Founders' coins: with half the coin a head, half is kept.
    campaign.coin_index = 500;
    assert_eq!(campaign.kept_from_wages(220), 500);
    let (_world, campaign) = island(false);
    for population in [0, 110, 900] {
        assert_eq!(campaign.kept_from_wages(population), 1_000);
    }
}

#[test]
fn a_small_town_with_little_coin_pays_wages_only_with_the_layer() {
    let paid = |on: bool| {
        let (mut world, mut campaign) = island(on);
        // A town of a handful, whose business has less than three thousand coins.
        let town = world.people[world.living[0]].town;
        let few: Vec<_> = world.living.to_vec();
        let kept = few
            .iter()
            .filter(|&&id| world.people[id].town == town)
            .take(40);
        world.towns[town].population = kept.count() as u32;
        campaign.treasury[town] += campaign.markets[town].firm - 2_400;
        campaign.markets[town].firm = 2_400;
        let coins = campaign.total_coins();
        for &id in &few {
            campaign.lives[id].activity = Activity::Work;
        }
        campaign.feed(&mut world);
        assert_eq!(campaign.total_coins(), coins);
        campaign.markets[town].month.wages
    };
    assert_eq!(paid(false), 0);
    assert!(paid(true) > 0);
}

#[test]
fn serious_hunger_without_coin_puts_the_healthy_to_work() {
    let (world, mut campaign) = island(true);
    let (home, adult) = family(&world, &campaign);
    let serious = rules().serious_hunger;
    let bread = campaign.bread_cost(home);
    campaign.homes[home].coins = bread - 1;
    let rest = Activity::Rest;
    assert!(campaign.must_earn(adult, 30, rest, serious));
    // Before it is serious, each does as they are.
    assert!(!campaign.must_earn(adult, 30, rest, serious - 1));
    // Whoever already works goes on with their own work.
    assert!(!campaign.must_earn(adult, 30, Activity::Work, serious));
    // Not a child, nor the old, nor the ill.
    assert!(!campaign.must_earn(adult, 15, rest, serious));
    assert!(!campaign.must_earn(adult, 72, rest, serious));
    campaign.lives[adult].condition = Some(Condition::Fever);
    assert!(!campaign.must_earn(adult, 30, rest, serious));
    campaign.lives[adult].condition = None;
    // Nor where today's bread can be paid.
    campaign.homes[home].coins = bread;
    assert!(!campaign.must_earn(adult, 30, rest, serious));
    campaign.homes[home].coins = 0;
    campaign.daily_bread_on = false;
    assert!(!campaign.must_earn(adult, 30, rest, 100));
}

/// A whole island in serious hunger and without a coin: everyone well who chose that week works,
/// but for whoever had an order.
#[test]
fn an_order_is_obeyed_even_with_hunger_at_home() {
    let (mut world, mut campaign) = island(true);
    let (_, ordered) = family(&world, &campaign);
    campaign
        .queue(ordered, &world.people[ordered], Activity::Rest)
        .unwrap();
    for home in &mut campaign.homes {
        home.coins = 0;
    }
    for life in &mut campaign.lives {
        life.hunger = rules().serious_hunger;
    }
    campaign.day = campaign.pending[&ordered].age_day;
    let offset = campaign.day % DAYS_PER_WEEK;
    campaign.make_decisions(&mut world);
    assert_eq!(campaign.lives[ordered].activity, Activity::Rest);
    let mut earning = 0;
    for &id in &world.living {
        let grown = (20..60).contains(&world.people[id].age(0));
        if grown && id != ordered && campaign.lives[id].offset == offset {
            let does = campaign.lives[id].activity;
            assert!(does.works(), "{does:?}");
            earning += 1;
        }
    }
    assert!(earning > 30, "{earning}");
}

/// What a collapse forbids gives way to serious hunger at home, and to nothing less.
#[test]
fn whoever_is_laid_low_gets_up_when_the_home_is_starving() {
    let week = |hunger: u8| {
        let (mut world, mut campaign) = island(true);
        let (home, adult) = family(&world, &campaign);
        campaign.homes[home].coins = 0;
        for &member in &campaign.homes[home].members {
            campaign.lives[member].hunger = hunger;
        }
        campaign.lay_low(adult, 2);
        campaign.day = campaign.lives[adult].offset;
        campaign.make_decisions(&mut world);
        campaign.lives[adult].activity
    };
    assert_eq!(week(rules().serious_hunger), Activity::Work);
    assert_eq!(week(rules().serious_hunger - 1), Activity::Rest);
}

#[test]
fn no_rent_takes_the_bread_of_the_day() {
    let (_world, mut campaign) = island(true);
    let home = campaign.active_homes[0];
    let bread = campaign.bread_cost(home);
    campaign.homes[home].coins = bread + 30;
    assert_eq!(campaign.past_the_bread(home), 30);
    campaign.homes[home].coins = bread - 1;
    assert_eq!(campaign.past_the_bread(home), 0);
    campaign.daily_bread_on = false;
    assert_eq!(campaign.past_the_bread(home), u64::MAX);
}
