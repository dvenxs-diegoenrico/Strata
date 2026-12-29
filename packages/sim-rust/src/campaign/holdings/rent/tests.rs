use super::super::homes::tests::{family, let_house, start, with};
use super::*;
use crate::demo_world::World;

/// The dwelling of the scene that is a house.
fn drawn(campaign: &Campaign, house: usize) -> usize {
    let mut all = campaign.scene.houses[0].iter();
    all.position(|d| d.holding == Some(house as u32)).unwrap()
}

/// Everybody of the first town but these has no coin to spare, and nothing is for sale.
fn quiet(campaign: &mut Campaign, but: &[usize]) {
    for home in campaign.active_homes.clone() {
        if !but.contains(&home) {
            campaign.homes[home].coins = 0;
        }
    }
}

#[test]
fn asking_more_rent_does_not_make_a_thing_dearer() {
    let mut world = start(2);
    let (owner, house, field) = with(&mut world, |campaign, world| {
        let (_, owner, house) = let_house(campaign, world);
        let mut all = campaign.holdings.all.iter();
        let field = all.position(|h| h.kind == HoldingKind::Field && h.town == 0);
        campaign.holdings.all[field.unwrap()].parts = shared(&[owner]);
        (owner, house, field.unwrap())
    });
    world.follow(owner).unwrap();
    for (id, most) in [(house, 3_000), (field, 500)] {
        let before = world.campaign().unwrap().price(id);
        world.set_rent(id, most).unwrap();
        assert_eq!(world.campaign().unwrap().price(id), before);
    }
    // Whoever gets it asks what is usual until they say otherwise.
    with(&mut world, |campaign, world| {
        let buyer = family(campaign, 0, 2);
        campaign.homes[buyer].coins = 100_000;
        campaign.change_hands(world, house, buyer, 100, None);
        assert_eq!(campaign.holdings.all[house].rent_permille, 1_000);
        let custom = campaign.customary(house);
        assert_eq!(campaign.holdings.all[house].rent, custom);
        campaign.change_hands(world, field, buyer, 100, None);
        let usual = rules().owner_permille;
        assert_eq!(campaign.holdings.all[field].rent_permille, usual);
    });
}

/// A year on their own field with a hard rent on paper is worth what the custom says.
#[test]
fn what_a_household_works_for_itself_is_counted_at_the_custom_and_brings_no_coin() {
    let mut world = start(1);
    with(&mut world, |campaign, _| {
        let own = |c: &Campaign, id| c.standing_of(id) == Some(Standing::Own);
        let hand = (0..campaign.lives.len()).find(|&id| own(campaign, id));
        let hand = hand.unwrap();
        let (field, home) = (
            campaign.field_of(hand).unwrap(),
            campaign.lives[hand].household,
        );
        // Whole, so that nobody outside the house has a part.
        let owner = campaign.holdings.all[field].parts[0].owner;
        campaign.holdings.all[field].parts = vec![Part {
            owner,
            permille: 1_000,
        }];
        campaign.holdings.all[field].rent_permille = 500;
        let month = ((campaign.day - 1) / DAYS_PER_MONTH % 12) as usize;
        campaign.holdings.all[field].earned = [0; 12];
        let year = campaign.property_year(home);
        campaign.homes[home].coins = 1_000;
        assert_eq!(campaign.pay_owners(hand, 1_000), 1_000);
        assert_eq!(campaign.holdings.all[field].earned[month], 250);
        assert_eq!(campaign.holdings.all[field].paid(), 0);
        assert_eq!(campaign.property_year(home), year);
        // A stranger's work does bring coin.
        let stranger = campaign.homes[family(campaign, 0, 9)].members[0];
        assert_ne!(campaign.lives[stranger].household, home);
        campaign.holdings.toil[stranger] = fields::Toil::On { field, since: 0 };
        let theirs = campaign.lives[stranger].household;
        campaign.homes[theirs].coins = 1_000;
        assert_eq!(campaign.pay_owners(stranger, 1_000), 500);
        assert_eq!(campaign.holdings.all[field].paid(), 500);
        assert_eq!(campaign.property_year(home), year + 500);
        // And its care costs some.
        let owner = campaign.holdings.all[field].parts[0].owner;
        assert!(campaign.keep_up(owner, 0, 20));
        assert_eq!(campaign.property_year(home), year + 480);
    });
}

#[test]
fn an_order_leaves_a_household_its_own_accounts() {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    with(&mut world, |campaign, _| {
        campaign.holdings.offers.insert(house, campaign.day);
        // Greedy: left to character they would put anybody out.
        campaign.lives[owner].values[0] = 90;
    });
    world.follow(owner).unwrap();
    world.set_rent(house, 900).unwrap();
    with(&mut world, |campaign, world| {
        assert!(!campaign.holdings.offers.contains_key(&house), "withdrawn");
        campaign.homes[tenant].coins = 0;
        for _ in 0..5 {
            campaign.pay_rent(world, tenant, house);
        }
        assert_eq!(campaign.roof(tenant), Roof::Rented(house), "nobody asked");
        // They have most coin, and people lack a roof: still nothing is built for them.
        let host = campaign.lives[owner].household;
        quiet(campaign, &[host]);
        campaign.homes[host].coins = 1_000_000;
        let homeless = (3..30).map(|n| family(campaign, 0, n)).collect::<Vec<_>>();
        for &home in &homeless {
            campaign.holdings.set_roof(home, Roof::Rough);
        }
        let built = campaign.scene.houses[0].len();
        let all: BTreeSet<usize> = (0..campaign.holdings.all.len()).collect();
        campaign.build_to_let(world, 0, &homeless, &all);
        campaign.build_to_let(world, 0, &[&homeless[..], &[host]].concat(), &all);
        assert_eq!(campaign.scene.houses[0].len(), built);
        campaign.holdings.minded.clear();
        campaign.build_to_let(world, 0, &[&homeless[..], &[host]].concat(), &all);
        assert_eq!(campaign.scene.houses[0].len(), built + 1);
        // One at a time is enough for nobody without a roof.
        campaign.build_to_let(world, 0, &[host], &all);
        assert_eq!(campaign.scene.houses[0].len(), built + 1);
        // And not without a year of bread left.
        let year = campaign.bread_cost(host) * u64::from(DAYS_PER_YEAR);
        campaign.homes[host].coins = campaign.house_cost() + year - 1;
        campaign.build_to_let(world, 0, &[&homeless[..], &[host]].concat(), &all);
        assert_eq!(campaign.scene.houses[0].len(), built + 1);
    });
}

#[test]
fn what_is_owed_for_a_house_stays_there() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.lives[owner].values[0] = 90;
        campaign.homes[tenant].coins = 0;
        campaign.pay_rent(world, tenant, house);
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.owed(tenant), 20, "the old month and the new one");
        // Another house and another owner: they start clean.
        let other = house + 2;
        campaign.holdings.all[other].parts = shared(&[owner]);
        campaign.holdings.all[other].rent = 7;
        campaign.holdings.set_roof(tenant, Roof::Rented(other));
        assert_eq!(campaign.owed(tenant), 0);
        campaign.pay_rent(world, tenant, other);
        assert_eq!(campaign.roof(tenant), Roof::Rented(other));
        assert_eq!(campaign.owed(tenant), 7);
        // Whoever buys it is owed the coin, and gives them time of their own.
        campaign.pay_rent(world, tenant, other);
        let buyer = family(campaign, 0, 3);
        campaign.homes[buyer].coins = 100_000;
        campaign.answered(tenant, Mercy::PutOut);
        campaign.change_hands(world, other, buyer, 100, None);
        assert_eq!(campaign.owed(tenant), 14);
        campaign.pay_rent(world, tenant, other);
        assert_eq!(campaign.roof(tenant), Roof::Rented(other));
    });
}

#[test]
fn whoever_was_put_out_is_let_nothing_for_a_while() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.homes[tenant].coins = 0;
        campaign.pay_rent(world, tenant, house);
        campaign.settle_arrears(world, tenant, house, Mercy::PutOut);
        assert_eq!(campaign.roof(tenant), Roof::Rough);
        // Another empty house of the same owner, and they earn enough for it now.
        let other = house + 2;
        campaign.holdings.all[other].parts = shared(&[owner]);
        campaign.holdings.all[other].rent = 5;
        for home in campaign.active_homes.clone() {
            if campaign.roof(home).house() == Some(other) {
                campaign.holdings.set_roof(home, Roof::Own(house + 1));
            }
        }
        campaign
            .holdings
            .income
            .resize(campaign.homes.len(), [0; 2]);
        campaign.holdings.income[tenant] = [0, 10_000];
        campaign.weekly_roofs(world, 0, 0);
        assert!(!matches!(campaign.roof(tenant), Roof::Rented(_)));
        campaign.day += 84;
        // Too dear is not taken either.
        campaign.holdings.all[other].rent = 10_000;
        campaign.weekly_roofs(world, 0, 0);
        assert!(!matches!(campaign.roof(tenant), Roof::Rented(_)));
        campaign.holdings.all[other].rent = 5;
        // Never the house they were put out of, however cheap.
        campaign.holdings.all[house].rent = 1;
        campaign.weekly_roofs(world, 0, 0);
        assert_eq!(campaign.roof(tenant), Roof::Rented(other));
    });
}

#[test]
fn whoever_leaves_a_town_leaves_its_roof_and_its_field_that_day() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, _, house) = let_house(campaign, world);
        let hand = campaign.homes[tenant].members[0];
        let field = campaign.holdings.all.iter();
        let field = field.clone().position(|h| h.kind == HoldingKind::Field);
        let field = field.unwrap();
        campaign.holdings.toil[hand] = fields::Toil::On { field, since: 0 };
        campaign.homes[tenant].coins = 0;
        campaign.pay_rent(world, tenant, house);
        campaign.homes[tenant].town = 1;
        campaign.home_moved(tenant, 0);
        assert_eq!(campaign.field_of(hand), None);
        assert_eq!(campaign.roof(tenant), Roof::Rough);
        assert_eq!(campaign.owed(tenant), 0);
    });
}

#[test]
fn a_player_waits_as_long_as_anybody_before_putting_a_tenant_out() {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    world.follow(owner).unwrap();
    let owe = |world: &mut World| {
        with(world, |campaign, world| {
            campaign.homes[tenant].coins = 0;
            campaign.pay_rent(world, tenant, house);
        });
    };
    owe(&mut world);
    world.answer_arrears(house, Mercy::Wait).unwrap();
    assert!(world.can_answer(house, Mercy::PutOut).is_err());
    assert!(world.answer_arrears(house, Mercy::PutOut).is_err());
    owe(&mut world);
    owe(&mut world);
    world.answer_arrears(house, Mercy::PutOut).unwrap();
    assert_eq!(world.campaign().unwrap().roof(tenant), Roof::Rough);
}

#[test]
fn property_orders_end_with_the_game_and_the_log() {
    let mut world = start(1);
    let (_, owner, house) = with(&mut world, let_house);
    world.follow(owner).unwrap();
    let month = world.month;
    world.month = world.end_month();
    assert!(world.set_rent(house, 900).is_err());
    world.month = month;
    world.set_rent(house, 900).unwrap();
    with(&mut world, |campaign, _| {
        let last = campaign.inputs[campaign.inputs.len() - 1].clone();
        campaign.inputs.resize(MAX_INPUTS, last);
    });
    assert!(world.set_rent(house, 800).is_err());
}

#[test]
fn a_towns_house_is_free_and_kin_are_forgiven() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.lives[owner].values[0] = 90;
        campaign.homes[tenant].coins = 100_000;
        let whose = campaign.holdings.all[house].parts.clone();
        campaign.holdings.all[house].parts = vec![Part {
            owner: Owner::Town(0),
            permille: 1_000,
        }];
        campaign.pay_rent(world, tenant, house);
        assert_eq!(campaign.homes[tenant].coins, 100_000);
        campaign.holdings.all[house].parts = whose;
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::PutOut);
        // The owner's answer lasts while the debt does.
        campaign.homes[tenant].coins = 0;
        campaign.pay_rent(world, tenant, house);
        campaign.answered(tenant, Mercy::Wait);
        for _ in 0..4 {
            campaign.pay_rent(world, tenant, house);
        }
        assert_eq!(campaign.roof(tenant), Roof::Rented(house));
        let relative = campaign.homes[tenant].members[0];
        campaign.lives[relative].children.push(owner);
        assert_eq!(campaign.mercy(world, tenant, house), Mercy::Forgive);
        let before = campaign.events().count();
        campaign.settle_arrears(world, tenant, house, Mercy::Forgive);
        let told = campaign.events().nth(before).unwrap();
        assert!(told.text.contains("perdona"), "{}", told.text);
    });
}

#[test]
fn friends_mind_who_is_put_out_in_winter() {
    for (month, minds) in [(5, false), (12, true)] {
        let mut world = start(1);
        with(&mut world, |campaign, world| {
            let (tenant, owner, house) = let_house(campaign, world);
            let adult = campaign.heads(world, tenant)[0];
            let friend = campaign.homes[family(campaign, 0, 5)].members[0];
            campaign.lives[adult].opinions = vec![(friend, 30)];
            campaign.lives[friend].opinions.clear();
            campaign.day = 28 * month;
            campaign.homes[tenant].coins = 0;
            campaign.pay_rent(world, tenant, house);
            campaign.settle_arrears(world, tenant, house, Mercy::PutOut);
            let theirs = &campaign.lives[friend].opinions;
            let minded = theirs.contains(&(owner, rules().rents.winter_opinion));
            assert_eq!(minded, minds, "{month}: {theirs:?}");
            assert_eq!(campaign.holdings.put_out.get(&owner), Some(&campaign.day));
        });
    }
}

#[test]
fn a_sitting_tenants_rent_waits_for_the_new_year_and_a_house_costs_its_care() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        campaign.homes[tenant].coins = 100_000;
        campaign.day = 28 * 5;
        campaign.monthly_rents(world);
        assert_eq!(campaign.holdings.all[house].rent, 10);
        campaign.day = 28 * 12;
        campaign.monthly_rents(world);
        assert_eq!(campaign.holdings.all[house].rent, campaign.customary(house));
        assert_ne!(campaign.holdings.all[house].rent, 10);
        let host = campaign.lives[owner].household;
        let (purse, firm) = (campaign.homes[host].coins, campaign.markets[0].firm);
        campaign.care_for_houses(0, &BTreeSet::from([house]));
        assert!(campaign.homes[host].coins < purse && campaign.markets[0].firm > firm);
        assert!(drawn(campaign, house) < campaign.scene.houses[0].len());
    });
}

#[test]
fn a_bad_roof_is_felt_and_lodgers_go_with_their_hosts() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, _, _) = let_house(campaign, world);
        let host = family(campaign, 0, 3);
        quiet(campaign, &[]);
        campaign.holdings.set_roof(tenant, Roof::Lodging(host));
        campaign.weekly_roofs(world, 0, 0);
        assert_eq!(campaign.roof_comfort(tenant), rules().homes.lodging_comfort);
        assert_eq!(campaign.roof_comfort(host), rules().homes.lodging_comfort);
        // The host's house burns: neither has a roof there any more.
        let house = campaign.roof(host).house().unwrap();
        let index = drawn(campaign, house);
        campaign.scene.houses[0][index].fallen = Some(Fall::Disaster(campaign.day));
        campaign.weekly_roofs(world, 0, 0);
        assert_ne!(campaign.roof(tenant), Roof::Lodging(host));
        campaign.holdings.set_roof(tenant, Roof::Rough);
        assert_eq!(campaign.roof_comfort(tenant), rules().homes.rough_comfort);
        assert_eq!(campaign.holdings.sickness(tenant, 0, 100), 120);
        assert_eq!(campaign.holdings.sickness(tenant, 5, 100), 100);
        assert!(campaign.sleeps_rough(tenant) && !campaign.sleeps_rough(family(campaign, 0, 7)));
    });
}

#[test]
fn a_household_moves_to_its_own_house_when_it_is_empty_and_raises_one_at_a_time() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let (tenant, owner, house) = let_house(campaign, world);
        let host = campaign.lives[owner].household;
        let Roof::Own(taken) = campaign.roof(host) else {
            panic!("a founder's house")
        };
        // The tenant's household has a part in the house its owner lives in: they do not squeeze in.
        let head = campaign.heads(world, tenant)[0];
        campaign.holdings.all[taken].parts = shared(&[owner, head]);
        campaign.weekly_roofs(world, 0, 0);
        assert_eq!(campaign.roof(tenant), Roof::Rented(house));
        campaign.homes[tenant].coins = 1_000_000;
        campaign.holdings.all[taken].parts = shared(&[owner]);
        assert!(campaign.raise_house(world, tenant, 0, 5));
        assert!(!campaign.raise_house(world, tenant, 0, 5), "one is coming");
    });
}

#[test]
fn a_second_inheritance_brings_its_own_time_to_pay() {
    let mut world = start(1);
    with(&mut world, |campaign, _| {
        campaign.owe_town(3, 100);
        campaign.day += 600;
        campaign.owe_town(3, 50);
        assert_eq!(campaign.holdings.dues[&3], (150, campaign.day));
    });
}
