use super::*;

/// Town 0 is short of grain but not hungry, town 1 has plenty, and both are ruled by owners.
fn island(thrift: bool, days_of_coin: u64, days_of_grain: u32) -> (World, Campaign) {
    let options = CampaignOptions {
        thrift,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    let mut campaign = world.campaign.take().expect("daily campaign");
    campaign.wars.clear();
    campaign.sea_cargo.clear();
    campaign.provision.debts.clear();
    campaign.provision.pinned = Some([0; MAX_TOWNS]);
    for town in 0..campaign.town_count {
        campaign.markets[town].grain = daily(&world, town) * 85;
        campaign.markets[town].price = 20;
    }
    campaign.markets[0].grain = daily(&world, 0) * days_of_grain;
    campaign.markets[1].grain = daily(&world, 1) * 220;
    // What the people and the business of town 0 hold, in days of bread a head. The rest of
    // their coin goes to town 1's treasury, so none is made or lost.
    let coin = days_of_coin * u64::from(world.towns[0].population) * 20;
    let mut taken = campaign.markets[0].firm;
    campaign.markets[0].firm = 0;
    for home in campaign.homes.iter_mut().filter(|home| home.town == 0) {
        taken += std::mem::take(&mut home.coins);
    }
    taken += std::mem::take(&mut campaign.treasury[0]);
    assert!(taken >= coin, "the founders have that much");
    campaign.markets[0].firm = coin;
    campaign.treasury[1] += taken - coin;
    (world, campaign)
}

fn daily(world: &World, town: usize) -> u32 {
    world.towns[town].population * intervention::GRAIN_PER_DAY
}

fn bought(campaign: &mut Campaign, world: &mut World) -> u64 {
    let (coins, had) = (campaign.total_coins(), campaign.markets[0].grain);
    campaign.provide(world);
    assert_eq!(campaign.total_coins(), coins);
    u64::from(campaign.markets[0].grain - had)
}

#[test]
fn a_town_without_coin_that_still_has_bread_does_not_buy() {
    let (mut world, mut campaign) = island(true, 20, 20);
    let firm = campaign.markets[0].firm;
    assert_eq!(bought(&mut campaign, &mut world), 0);
    assert_eq!(campaign.markets[0].firm, firm);
    assert!(campaign.town_debts().is_empty());
    let (mut world, mut campaign) = island(false, 20, 20);
    assert!(
        bought(&mut campaign, &mut world) > 0,
        "without the layer it does"
    );
}

#[test]
fn a_hungry_town_buys_however_little_coin_it_has() {
    let (mut world, mut campaign) = island(true, 20, 5);
    assert!(bought(&mut campaign, &mut world) > 0);
}

#[test]
fn a_town_with_a_month_of_bread_in_coin_buys_as_before() {
    let days = u64::from(rules().coin_days);
    let [with, without] = [true, false].map(|on| {
        let (mut world, mut campaign) = island(on, days, 20);
        (bought(&mut campaign, &mut world), campaign.markets[0].firm)
    });
    assert!(with.0 > 0);
    assert_eq!(with, without);
}

#[test]
fn it_needs_the_provision_layer() {
    let options = CampaignOptions {
        thrift: true,
        provision: false,
        ..CampaignOptions::GAME
    };
    let world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
    assert!(!world.campaign().unwrap().thrift_enabled());
}
