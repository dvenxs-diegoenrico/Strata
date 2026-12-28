use super::*;
use crate::replay;

const ON: CampaignOptions = CampaignOptions {
    holdings: true,
    ..CampaignOptions::GAME
};

fn start(seed: u32) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

fn state(world: &World) -> &Campaign {
    world.campaign().unwrap()
}

fn family(campaign: &Campaign, town: usize, n: usize) -> usize {
    let homes = campaign.active_homes.iter().copied();
    let mut here = homes.filter(|&home| campaign.homes[home].town == town);
    here.nth(n).unwrap()
}

/// A field with a private owner in the first town.
fn owned_field(campaign: &Campaign) -> usize {
    let mut all = campaign.holdings.all.iter();
    all.position(|h| {
        h.kind == HoldingKind::Field && h.town == 0 && matches!(h.parts[0].owner, Owner::Person(_))
    })
    .unwrap()
}

#[test]
fn price_follows_ground_condition_and_rent() {
    let mut world = start(1);
    with(&mut world, |campaign, _| {
        let field = owned_field(campaign);
        let price = campaign.price(field);
        let mut purses: Vec<u64> = (campaign.active_homes.iter())
            .filter(|&&home| campaign.homes[home].town == 0)
            .map(|&home| campaign.homes[home].coins)
            .collect();
        purses.sort_unstable();
        let median = purses[purses.len() / 2];
        assert!((median / 4..median).contains(&price), "{price} of {median}");
        campaign.holdings.all[field].condition = 450;
        assert!(campaign.price(field) < price * 6 / 10);
        campaign.holdings.all[field].condition = 900;
        campaign.holdings.wanted[0] = [8, 0];
        assert_eq!(campaign.price(field), price * 2);
        campaign.holdings.wanted[0] = [0, 90];
        assert_eq!(campaign.price(field), price / 2);
        campaign.holdings.wanted[0] = [0, 0];
        // What it gave all year counts more than the custom.
        campaign.holdings.all[field].earned = [3_000; 12];
        assert_eq!(campaign.price(field), 3_000 * 8 * 9 / 10);
        campaign.holdings.month[0] = 0;
        campaign.holdings.all[field].earned = [0; 12];
        assert_eq!(campaign.price(field), 1, "never free");
    });
}

#[test]
fn a_sale_moves_coin_and_owner_once() {
    let mut world = start(1);
    let (seller, buyer) = (family(state(&world), 0, 0), family(state(&world), 0, 1));
    let field = owned_field(state(&world));
    let owner = with(&mut world, |campaign, world| {
        let owner = campaign.heads(world, seller)[0];
        campaign.holdings.all[field].parts = shared(&[owner]);
        campaign.homes[buyer].coins = 100_000;
        owner
    });
    let head = state(&world).heads(&world, buyer)[0];
    world.follow(owner).unwrap();
    let price = state(&world).price(field);
    let (all, purse) = (
        state(&world).total_coins(),
        state(&world).homes[seller].coins,
    );
    world.sell_holding(field, head).unwrap();
    let campaign = state(&world);
    assert_eq!(campaign.homes[seller].coins, purse + price);
    assert_eq!(campaign.homes[buyer].coins, 100_000 - price);
    assert_eq!(campaign.total_coins(), all);
    assert_eq!(
        campaign.own_permille(buyer, &campaign.holdings.all[field]),
        1_000
    );
    let event = *campaign.holdings.all[field].history.last().unwrap();
    assert!(campaign
        .event(event)
        .unwrap()
        .text
        .contains("vende un campo"));
    assert_eq!(world.sell_holding(field, head), Err("No es tuyo."));
}

#[test]
fn bad_sales_are_refused_and_not_recorded() {
    let mut world = start(1);
    let (mine, other) = (family(state(&world), 0, 0), family(state(&world), 0, 1));
    let me = state(&world).heads(&world, mine)[0];
    let them = state(&world).heads(&world, other)[0];
    let Roof::Own(house) = state(&world).roof(mine) else {
        panic!("a founder's house")
    };
    let Roof::Own(theirs) = state(&world).roof(other) else {
        panic!("a founder's house")
    };
    assert!(world.sell_holding(house, them).is_err(), "following nobody");
    world.follow(me).unwrap();
    let orders = state(&world).inputs.len();
    with(&mut world, |campaign, _| {
        campaign.homes[other].coins = 100_000
    });
    let child = (0..world.people.len())
        .find(|&id| world.people[id].age(world.month) < 10)
        .unwrap();
    let common = (state(&world).holdings.all.iter())
        .position(|h| h.parts[0].owner == Owner::Common)
        .unwrap();
    let refused = [
        world.sell_holding(theirs, me),
        world.sell_holding(theirs, them),
        world.sell_holding(house, me),
        world.sell_holding(house, child),
        world.sell_holding(house, 999_999),
        world.sell_holding(999_999, them),
        world.buy_holding(common, me),
        world.buy_holding(theirs, them),
        world.buy_holding(theirs, me),
        world.set_rent(theirs, 1_000),
        world.set_rent(house, 0),
        world.answer_arrears(house, Mercy::Forgive),
    ];
    for (n, result) in refused.into_iter().enumerate() {
        assert!(result.is_err(), "{n}");
    }
    with(&mut world, |campaign, _| campaign.homes[other].coins = 1);
    assert!(world.sell_holding(house, them).is_err(), "broke");
    assert_eq!(state(&world).inputs.len(), orders);
    let mut plain = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    assert!(plain.sell_holding(0, 0).is_err());
}

#[test]
fn heirs_get_parts_like_coin() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let field = owned_field(campaign);
        let own = |campaign: &mut Campaign| campaign.holdings.all[field].parts = shared(&[10]);
        let parts = |campaign: &Campaign| {
            let parts = campaign.holdings.all[field].parts.iter();
            parts.map(|p| (p.owner, p.permille)).collect::<Vec<_>>()
        };
        let person = Owner::Person;
        own(campaign);
        campaign.inherit_holdings(world, 10, Some(11), &[12, 13], 0);
        assert_eq!(
            parts(campaign),
            [(person(12), 334), (person(11), 333), (person(13), 333)]
        );
        own(campaign);
        campaign.inherit_holdings(world, 10, Some(11), &[], 0);
        assert_eq!(parts(campaign), [(person(11), 1_000)]);
        own(campaign);
        campaign.inherit_holdings(world, 10, None, &[], 0);
        assert_eq!(parts(campaign), [(Owner::Town(0), 1_000)]);
        // Seven heirs: the largest keeps what is over four, and pays for it.
        own(campaign);
        let coins = campaign.total_coins();
        campaign.inherit_holdings(world, 10, None, &[20, 21, 22, 23, 24, 25, 26], 0);
        let left = parts(campaign);
        assert_eq!(left.len(), 4);
        assert_eq!(left.iter().map(|&(_, part)| part).sum::<u16>(), 1_000);
        assert_eq!(campaign.total_coins(), coins);
    });
}

#[test]
fn an_unpaid_levy_ends_in_a_seizure() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let home = family(campaign, 0, 0);
        let coins = campaign.total_coins();
        campaign.treasury[0] += std::mem::take(&mut campaign.homes[home].coins);
        campaign.owe_town(home, 10);
        campaign.collect_dues(world);
        assert_eq!(
            campaign.holdings.dues[&home].0, 10,
            "nothing to pay with yet"
        );
        let before = (0..campaign.holdings.all.len())
            .filter(|&id| campaign.own_permille(home, &campaign.holdings.all[id]) > 0)
            .count();
        campaign.day = rules().estates.grace_days;
        campaign.collect_dues(world);
        let after = (0..campaign.holdings.all.len())
            .filter(|&id| campaign.own_permille(home, &campaign.holdings.all[id]) > 0)
            .count();
        assert_eq!(after, before - 1);
        assert!(!campaign.holdings.dues.contains_key(&home));
        assert!(
            campaign.homes[home].coins > 0,
            "what it was worth over the debt"
        );
        assert_eq!(campaign.total_coins(), coins);
        let last = campaign.events().last().unwrap();
        assert!(last.text.contains("no pagó la herencia"), "{}", last.text);
    });
}

#[test]
fn a_landlord_without_coin_counts_as_rich() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let home = family(campaign, 0, 0);
        let head = campaign.heads(world, home)[0];
        for holding in &mut campaign.holdings.all {
            if holding.town == 0 && holding.kind == HoldingKind::Field {
                holding.parts = shared(&[head]);
            }
        }
        campaign.homes[home].coins = 0;
        campaign.count_worth();
        let theirs = campaign.wealth_of_home(home);
        let others = (campaign.active_homes.iter())
            .filter(|&&other| other != home && campaign.homes[other].town == 0)
            .map(|&other| campaign.wealth_of_home(other));
        assert!(theirs > others.max().unwrap());
        let groups = campaign.grouping(world, 0);
        let faithful = groups[2].contains(&head);
        assert!(faithful || groups[0].contains(&head), "among the owners");
        // The levy counts it, and takes no coin that is not there.
        assert_eq!(campaign.means(home), 0);
    });
    live(&mut world, 56);
}

/// Gives a household every field of its town, so that what it owes for them is more than its coin.
fn great_estate(campaign: &mut Campaign, world: &World, home: usize) -> usize {
    let head = campaign.heads(world, home)[0];
    for holding in &mut campaign.holdings.all {
        if holding.town == 0 && holding.kind == HoldingKind::Field {
            holding.parts = shared(&[head]);
        }
    }
    head
}

#[test]
fn the_levy_on_land_leaves_a_household_its_bread() {
    let mut world = start(1);
    let mut campaign = world.campaign.take().unwrap();
    let home = family(&campaign, 0, 0);
    great_estate(&mut campaign, &world, home);
    let bread = campaign.bread_cost(home) * rules().prices.buyer_bread_days;
    for coins in [bread / 2, bread, bread + 3] {
        campaign.homes[home].coins = coins;
        campaign.count_worth();
        assert!(
            campaign.holdings_worth(home) > 100 * bread,
            "a great estate"
        );
        campaign.monthly_state(&mut world);
        let left = campaign.homes[home].coins;
        assert!(left >= coins.min(bread), "{left} left of {coins}");
    }
}

#[test]
fn the_levy_on_inherited_land_waits_for_the_heirs_bread() {
    let mut world = start(1);
    with(&mut world, |campaign, world| {
        let home = family(campaign, 0, 0);
        let head = great_estate(campaign, world, home);
        let coins = campaign.homes[home].coins;
        let taken = campaign.levy_estate(home, 0, (coins, head, Some(home)));
        assert_eq!(taken, 0, "their coin is under what is exempt");
        assert_eq!(campaign.homes[home].coins, coins);
        assert!(campaign.holdings.dues[&home].0 > 0, "the heirs owe it");
        campaign.collect_dues(world);
        let bread = campaign.bread_cost(home) * rules().prices.buyer_bread_days;
        assert!(campaign.homes[home].coins >= coins.min(bread));
    });
}

#[test]
fn a_riot_brings_the_hardest_rents_down() {
    let mut world = start(1);
    with(&mut world, |campaign, _| {
        let fields: Vec<usize> = (0..campaign.holdings.all.len())
            .filter(|&id| campaign.holdings.all[id].town == 0)
            .filter(|&id| campaign.landlord(id).is_some())
            .filter(|&id| campaign.holdings.all[id].kind == HoldingKind::Field)
            .take(10)
            .collect();
        for (n, &id) in fields.iter().enumerate() {
            campaign.holdings.all[id].rent_permille = 300 + 10 * n as u16;
        }
        let evictor = campaign.landlord(fields[2]).unwrap();
        campaign.riot_rents(0);
        assert_eq!(campaign.holdings.all[fields[9]].rent_permille, 250);
        assert_eq!(campaign.holdings.all[fields[8]].rent_permille, 380);
        campaign.holdings.put_out.insert(evictor, campaign.day);
        campaign.riot_rents(0);
        assert_eq!(campaign.holdings.all[fields[2]].rent_permille, 250);
        assert_eq!(campaign.holdings.all[fields[8]].rent_permille, 380);
    });
}

/// A game in which the followed household gives all four orders comes back the same.
#[test]
fn orders_replay_to_the_same_world() {
    let mut world = start(3);
    live(&mut world, 28);
    let mut given = [0; 4];
    for _ in 0..60 {
        let campaign = state(&world);
        let owner = campaign.active_homes.iter().find_map(|&home| {
            let head = campaign.grown_head(&world, home)?;
            (campaign.owed(home) == 0 && !campaign.holdings_of(head).is_empty()).then_some(head)
        });
        let debt = campaign
            .active_homes
            .iter()
            .find_map(|&home| match campaign.roof(home) {
                Roof::Rented(house) if campaign.owed(home) > 0 => {
                    Some((campaign.landlord(house)?, house))
                }
                _ => None,
            });
        if let Some((landlord, house)) = debt {
            world.follow(landlord).unwrap();
            given[3] += u32::from(world.answer_arrears(house, Mercy::Forgive).is_ok());
        }
        let owner = owner.unwrap();
        world.follow(owner).unwrap();
        let mine = state(&world).holdings_of(owner);
        given[2] += u32::from(world.set_rent(mine[0], 350).is_ok());
        for id in mine {
            for (buyer, _) in state(&world).buyers(&world, id) {
                given[0] += u32::from(world.sell_holding(id, buyer).is_ok());
            }
        }
        let rich = (state(&world).active_homes.iter().copied())
            .max_by_key(|&home| state(&world).purse(home))
            .unwrap();
        let rich = state(&world).heads(&world, rich)[0];
        world.follow(rich).unwrap();
        for id in 0..state(&world).holdings.all.len() {
            if world.buy_holding(id, rich).is_ok() {
                given[1] += 1;
                break;
            }
        }
        live(&mut world, 28);
    }
    assert!(given.iter().all(|&n| n > 0), "{given:?}");
    let save = replay::encode(&world);
    let back = replay::restore(&save).unwrap();
    assert_eq!(state(&back).holdings.all, state(&world).holdings.all);
    assert_eq!(replay::encode(&back), save);
}

#[test]
fn an_order_pays_what_is_asked_like_everybody_else() {
    let mut world = start(1);
    let (seller, buyer) = (family(state(&world), 0, 0), family(state(&world), 0, 1));
    let field = owned_field(state(&world));
    let ask = with(&mut world, |campaign, world| {
        let owner = campaign.heads(world, seller)[0];
        campaign.holdings.all[field].parts = shared(&[owner]);
        campaign.homes[buyer].coins = 100_000;
        campaign.homes[seller].coins = 0;
        // Two months on sale without a buyer.
        campaign.day += 56;
        campaign.holdings.offers.insert(field, campaign.day - 56);
        campaign.asked(field).unwrap()
    });
    assert!(ask < state(&world).price(field));
    let head = state(&world).heads(&world, buyer)[0];
    world.follow(head).unwrap();
    world.buy_holding(field, head).unwrap();
    assert_eq!(state(&world).homes[buyer].coins, 100_000 - ask);
}

#[test]
fn a_replayed_game_is_told_from_one_with_other_roofs_debts_or_rents() {
    let mut world = start(1);
    let mut seen = vec![replay::state_digest(&world)];
    let home = family(state(&world), 0, 0);
    let changes: [fn(&mut Campaign, usize); 5] = [
        |campaign, home| campaign.holdings.roofs[home] = Roof::Rough,
        |campaign, home| campaign.owe_town(home, 7),
        |campaign, home| {
            let mut arrears = rent::Arrears::default();
            arrears.coins = 3;
            campaign.holdings.arrears.insert(home, arrears);
        },
        |campaign, _| campaign.holdings.all[0].rent_permille += 1,
        |campaign, _| campaign.holdings.all[0].gone = true,
    ];
    for change in changes {
        with(&mut world, |campaign, _| change(campaign, home));
        let now = replay::state_digest(&world);
        assert!(!seen.contains(&now));
        seen.push(now);
    }
}
