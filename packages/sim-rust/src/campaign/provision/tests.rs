//! What a town does when its grain runs low, on a settled island.
use super::*;

const OWNERS: usize = 0;
const PEOPLE: usize = 1;
const FAITHFUL: usize = 2;

/// Town 0 is short of grain and town 1, a day's walk away, has plenty. Every town is ruled by
/// `buyer` or, in town 1, by `seller`. Only town 1 has grain to spare.
fn island(buyer: usize, seller: usize) -> (World, Campaign) {
    let options = CampaignOptions {
        provision: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    for _ in 0..DAYS_PER_YEAR {
        world.advance_day();
    }
    let mut campaign = world.campaign.take().expect("daily campaign");
    campaign.wars.clear();
    campaign.sea_cargo.clear();
    campaign.relations = [[0; MAX_TOWNS]; MAX_TOWNS];
    campaign.pacts = [[false; MAX_TOWNS]; MAX_TOWNS];
    campaign.provision.debts.clear();
    campaign.provision.pinned = Some([seller; MAX_TOWNS]);
    campaign.provision.pinned.as_mut().unwrap()[0] = buyer;
    for town in 0..campaign.town_count {
        // Enough not to buy, and too little for anyone to sell.
        campaign.markets[town].grain = daily(&world, town) * 85;
        campaign.markets[town].price = 20;
    }
    campaign.markets[0].grain = daily(&world, 0) * 5;
    campaign.markets[1].grain = daily(&world, 1) * 220;
    campaign.treasury[0] = 0;
    assert_eq!(campaign.island(0), campaign.island(1));
    (world, campaign)
}

fn daily(world: &World, town: usize) -> u32 {
    world.towns[town].population * GRAIN_PER_DAY
}

fn grain(campaign: &Campaign) -> u32 {
    campaign.markets[0].grain + campaign.markets[1].grain
}

#[test]
fn owners_buy_with_the_towns_business_and_nobody_is_levied() {
    let (mut world, mut campaign) = island(OWNERS, OWNERS);
    let (coins, all) = (campaign.total_coins(), grain(&campaign));
    let homes: Vec<u64> = campaign.homes.iter().map(|home| home.coins).collect();
    let (firm, had) = (campaign.markets[0].firm, campaign.markets[0].grain);
    campaign.provide(&mut world);
    assert!(campaign.markets[0].grain > had);
    assert!(campaign.markets[0].firm < firm);
    assert!(campaign.homes.iter().map(|home| home.coins).eq(homes));
    assert_eq!((campaign.total_coins(), grain(&campaign)), (coins, all));
    assert!(
        campaign.town_debts().is_empty(),
        "owners do not trust a stranger"
    );
}

#[test]
fn the_people_make_the_rich_pay_and_the_poor_nothing() {
    let (mut world, mut campaign) = island(PEOPLE, OWNERS);
    let coins = campaign.total_coins();
    let homes: Vec<u64> = campaign.homes.iter().map(|home| home.coins).collect();
    let line = campaign.rich_home_line(0);
    campaign.provide(&mut world);
    let mut payers = 0;
    for (home, before) in homes.into_iter().enumerate() {
        let after = campaign.homes[home].coins;
        if after < before {
            payers += 1;
            assert!(before >= line && campaign.homes[home].town == 0);
        }
    }
    assert!(payers > 0);
    assert_eq!(campaign.total_coins(), coins);
    assert!(campaign.provision_totals().levied > 0);
}

#[test]
fn the_devout_feed_a_starving_town_for_nothing_and_are_remembered() {
    let (mut world, mut campaign) = island(OWNERS, FAITHFUL);
    let had = campaign.markets[0].grain;
    campaign.provide(&mut world);
    let given = campaign.provision_totals().given;
    assert!(given > 0 && campaign.markets[0].grain >= had + given as u32);
    assert!(campaign.relation(0, 1) > 0);
}

#[test]
fn a_friend_is_trusted_and_the_debt_is_paid_from_what_the_town_takes_in() {
    let (mut world, mut campaign) = island(OWNERS, OWNERS);
    campaign.relations[1][0] = 500;
    let coins = campaign.total_coins();
    campaign.provide(&mut world);
    let owed = campaign.town_debts()[0].owed;
    assert!(owed > 0);
    let firm = campaign.markets[1].firm;
    campaign.repay_towns(&mut world);
    assert!(campaign.town_debts()[0].owed < owed);
    assert!(campaign.markets[1].firm > firm);
    assert_eq!(campaign.total_coins(), coins);
}

#[test]
fn a_debt_nobody_pays_spoils_the_friendship() {
    let (mut world, mut campaign) = island(OWNERS, OWNERS);
    campaign.provision.debts.push(TownDebt {
        debtor: 0,
        creditor: 1,
        owed: 5_000,
        due: campaign.day,
    });
    (campaign.markets[0].firm, campaign.treasury[0]) = (0, 0);
    campaign.repay_towns(&mut world);
    assert!(campaign.town_debts().is_empty());
    assert_eq!(campaign.relation(1, 0), -rules().unpaid);
}

#[test]
fn an_enemy_sells_nothing() {
    let (mut world, mut campaign) = island(PEOPLE, FAITHFUL);
    campaign.wars.push(diplomacy::War {
        attacker: 1,
        defender: 0,
        since_day: campaign.day,
        rounds: 0,
        momentum: 0,
        exhaustion: 0,
        event: 0,
    });
    let had = campaign.markets[0].grain;
    campaign.provide(&mut world);
    assert_eq!(campaign.markets[0].grain, had);
}

#[test]
fn a_town_with_little_to_spare_refuses_and_the_hungry_resent_it() {
    let (mut world, mut campaign) = island(PEOPLE, PEOPLE);
    let keep = rules().groups[PEOPLE].keep_days;
    campaign.markets[1].grain = daily(&world, 1) * (keep - 1);
    campaign.provide(&mut world);
    assert_eq!(campaign.markets[1].grain, daily(&world, 1) * (keep - 1));
    assert_eq!(campaign.relation(0, 1), -rules().refused);
}

#[test]
fn the_people_look_ahead_further_than_the_owners() {
    for (group, buys) in [(OWNERS, false), (PEOPLE, true)] {
        let (mut world, mut campaign) = island(group, OWNERS);
        let had = daily(&world, 0) * 47;
        campaign.markets[0].grain = had;
        campaign.provide(&mut world);
        assert_eq!(campaign.markets[0].grain > had, buys, "group {group}");
    }
}

#[test]
fn grain_for_another_island_goes_by_ship() {
    let (mut world, mut campaign) = island(PEOPLE, OWNERS);
    let far = (0..campaign.town_count)
        .find(|&town| campaign.sea_days(town, 0).is_some())
        .unwrap();
    campaign.markets[1].grain = daily(&world, 1) * 85;
    campaign.markets[far].grain = daily(&world, far) * 220;
    let had = campaign.markets[0].grain;
    campaign.provide(&mut world);
    assert_eq!(campaign.markets[0].grain, had);
    let cargo = campaign.sea_cargo()[0];
    assert_eq!((cargo.from, cargo.to, cargo.merchant), (far, 0, None));
    // What is on its way counts: the town does not buy it twice.
    let ships = campaign.sea_cargo().len();
    campaign.markets[0].grain = daily(&world, 0) * 100;
    campaign.provide(&mut world);
    assert_eq!(campaign.sea_cargo().len(), ships);
}

#[test]
fn a_dear_tariff_is_added_to_the_price_unless_there_is_a_pact() {
    let (world, mut campaign) = island(PEOPLE, OWNERS);
    campaign.seats[1].as_mut().unwrap().laws[council::TARIFF] = 2;
    let dear = campaign.asking_permille(&world, 1, 0);
    campaign.pacts[0][1] = true;
    campaign.pacts[1][0] = true;
    assert_eq!(
        dear - campaign.asking_permille(&world, 1, 0),
        campaign.statute(1, council::TARIFF).unwrap()
    );
}

#[test]
fn what_is_given_feeds_the_poor_and_what_is_bought_is_sold() {
    for (buyer, seller, shares) in [
        (OWNERS, OWNERS, false),
        (PEOPLE, OWNERS, false),
        (OWNERS, FAITHFUL, true),
    ] {
        let (mut world, mut campaign) = island(buyer, seller);
        (campaign.posito[0], campaign.posito_open[0]) = (0, 0);
        campaign.provide(&mut world);
        assert_eq!(
            campaign.posito_grain(0) > 0,
            shares,
            "{buyer} from {seller}"
        );
        assert_eq!(campaign.posito_open[0] > campaign.day, shares);
    }
}

#[test]
fn the_bread_of_the_poor_waits_for_the_ship() {
    let (mut world, mut campaign) = island(OWNERS, FAITHFUL);
    let far = (0..campaign.town_count)
        .find(|&town| campaign.sea_days(town, 0).is_some())
        .unwrap();
    campaign.markets[1].grain = daily(&world, 1) * 85;
    campaign.markets[far].grain = daily(&world, far) * 220;
    (campaign.posito[0], campaign.posito_open[0]) = (0, 0);
    campaign.provide(&mut world);
    assert_eq!(campaign.posito_grain(0), 0);
    let cargo = campaign.sea_cargo()[0];
    assert!(cargo.for_poor > 0 && cargo.for_poor <= cargo.grain);
    campaign.day = cargo.arrival;
    campaign.unload_ships(&mut world);
    assert_eq!(campaign.posito_grain(0), cargo.for_poor);
    assert!(campaign.posito_open[0] > campaign.day);
}

#[test]
fn only_owners_spend_the_coin_that_pays_the_alms() {
    for (buyer, spends) in [(OWNERS, true), (PEOPLE, false), (FAITHFUL, false)] {
        let (mut world, mut campaign) = island(buyer, OWNERS);
        campaign.treasury[0] = 10_000;
        campaign.provide(&mut world);
        assert_eq!(campaign.treasury[0] < 10_000, spends, "group {buyer}");
    }
}
