use super::super::homes::tests::{family, let_house, start, with};
use super::*;
use crate::campaign::{Card, Concern};
use crate::demo_world::World;
use crate::replay;

fn head(world: &World, home: usize) -> usize {
    world.campaign().unwrap().head_of(world, home).unwrap()
}

/// The month's asks reach the followed life.
fn evening(world: &mut World) {
    let mut campaign = world.campaign.take().unwrap();
    campaign.property_evening(world);
    world.campaign = Some(campaign);
}

fn card(world: &World, id: usize) -> Card {
    let card = world.moment(id).expect("asked");
    let texts = card
        .options
        .iter()
        .flat_map(|option| [option.label, option.cost.as_str()]);
    for text in texts.chain([card.situation.as_str()]) {
        assert!(!text.contains('{'), "{text}");
    }
    card
}

fn answer(world: &mut World, id: usize, option: usize) {
    let coins = world.campaign().unwrap().total_coins();
    world.answer(id, Some(option)).unwrap();
    assert_eq!(world.campaign().unwrap().total_coins(), coins);
}

/// A landlord who is followed, and a tenant who has not paid for these months.
fn late(months: u32) -> (World, usize, usize, usize) {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    world.follow(owner).unwrap();
    with(&mut world, |campaign, world| {
        campaign.homes[tenant].coins = 0;
        for _ in 0..months {
            campaign.pay_rent(world, tenant, house);
        }
    });
    evening(&mut world);
    (world, tenant, owner, house)
}

#[test]
fn a_landlord_is_asked_at_the_third_month_and_not_before() {
    let (world, .., owner, _) = late(2);
    assert!(world.moment(owner).is_none());
    let (world, _, owner, house) = late(3);
    let card = card(&world, owner);
    assert!(card.situation.contains("3 meses") && card.situation.contains("30 monedas"));
    assert!(matches!(
        world.concern(owner),
        Some(Concern::Rent { owed: true, house: id, .. }) if id == house
    ));
}

#[test]
fn each_answer_to_a_late_tenant_does_what_it_says() {
    for option in 0..3 {
        let (mut world, tenant, owner, house) = late(3);
        answer(&mut world, owner, option);
        let campaign = world.campaign().unwrap();
        let (owed, roof) = (campaign.owed(tenant), campaign.roof(tenant));
        match option {
            0 => assert_eq!((owed, roof), (30, Roof::Rented(house))),
            1 => assert_eq!((owed, roof), (0, Roof::Rented(house))),
            _ => assert_ne!(roof, Roof::Rented(house)),
        }
    }
}

/// One answer lasts a year, for whoever owes them.
#[test]
fn what_a_landlord_answers_holds_a_year_for_every_tenant() {
    for (option, stays) in [(0, true), (2, false)] {
        let (mut world, _, owner, _) = late(3);
        answer(&mut world, owner, option);
        let (other, house) = with(&mut world, |campaign, _| {
            let homes: Vec<usize> = (2..9).map(|n| family(campaign, 0, n)).collect();
            let other = homes
                .into_iter()
                .find(|&home| matches!(campaign.roof(home), Roof::Own(_)));
            let other = other.unwrap();
            let house = campaign.roof(other).house().unwrap();
            campaign.holdings.all[house].parts = shared(&[owner]);
            campaign.holdings.all[house].rent = 10;
            campaign.holdings.set_roof(other, Roof::Rented(house));
            (other, house)
        });
        let mut owe = |days: u32| {
            with(&mut world, |campaign, world| {
                campaign.day += days;
                campaign.holdings.arrears.remove(&other);
                campaign.holdings.set_roof(other, Roof::Rented(house));
                campaign.homes[other].coins = 0;
                for _ in 0..3 {
                    campaign.pay_rent(world, other, house);
                }
            });
            evening(&mut world);
            let roof = world.campaign().unwrap().roof(other);
            (world.moment(owner).is_some(), roof == Roof::Rented(house))
        };
        assert_eq!(owe(28), (false, stays));
        assert_eq!(owe(336), (true, true), "a year later they are asked again");
    }
}

/// Two who owe at once are one question, and the second waits for the answer.
#[test]
fn whoever_owes_the_same_month_waits_for_the_answer() {
    let (world, _, owner, house) = late(3);
    let campaign = world.campaign().unwrap();
    let asked = campaign.rent_word(campaign.lives[owner].household);
    assert_eq!(asked, Some(None), "asked today");
    assert!(world.moment(owner).unwrap().situation.contains("un año"));
    assert!(!campaign.holdings.all[house].gone);
}

/// The last of a home may die in the night, before anybody says what becomes of their debt.
#[test]
fn a_tenant_who_is_gone_is_not_asked_about() {
    let (mut world, tenant, owner, _) = late(3);
    assert!(world.moment(owner).is_some());
    with(&mut world, |campaign, _| {
        campaign.homes[tenant].members.clear()
    });
    assert!(world.moment(owner).is_none());
    assert!(world.answer(owner, Some(0)).is_err());
    // Nor does character decide about nobody.
    let mut campaign = world.campaign.take().unwrap();
    let told = campaign.events().count();
    campaign.settle_moments(&mut world);
    assert_eq!(campaign.events().count(), told);
    world.campaign = Some(campaign);
}

/// Neither a sale nor a caller comes again for two years, whatever was answered.
#[test]
fn deals_leave_a_home_in_peace_for_two_years() {
    for option in 0..3 {
        let (mut world, id, buyer, _) = for_sale(0);
        answer(&mut world, id, option);
        with(&mut world, |campaign, _| {
            assert!(!campaign.is_rested(buyer));
            campaign.day += 671;
            campaign.forget_answers();
            assert!(!campaign.is_rested(buyer));
            campaign.day += 1;
            campaign.forget_answers();
            assert!(campaign.is_rested(buyer));
        });
    }
}

/// Managing one's sales does not silence rents, nor does leaving rents to character sell anything.
#[test]
fn rents_left_to_character_are_settled_by_it_and_sales_stay_with_the_player() {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    // Greedy: they put anybody out.
    with(&mut world, |campaign, _| {
        campaign.lives[owner].values[0] = 90
    });
    world.follow(owner).unwrap();
    world.set_rent(house, 900).unwrap();
    world.delegate(owner, MomentKind::Rent, true).unwrap();
    assert!(world.campaign().unwrap().minds_property(owner));
    with(&mut world, |campaign, world| {
        campaign.homes[tenant].coins = 0;
        for _ in 0..3 {
            campaign.pay_rent(world, tenant, house);
        }
        assert_ne!(campaign.roof(tenant), Roof::Rented(house));
    });
}

/// A tenant who is followed, two months behind, with this much coin.
fn owing(coins: u64) -> (World, usize, usize, usize, usize) {
    let mut world = start(1);
    let (tenant, owner, house) = with(&mut world, let_house);
    let id = head(&world, tenant);
    world.follow(id).unwrap();
    with(&mut world, |campaign, world| {
        campaign.homes[tenant].coins = 0;
        for _ in 0..2 {
            campaign.pay_rent(world, tenant, house);
        }
        campaign.homes[tenant].coins = coins;
    });
    evening(&mut world);
    (world, id, tenant, owner, house)
}

#[test]
fn a_tenant_is_asked_a_month_before_the_owner_decides() {
    let (mut world, id, tenant, ..) = owing(25);
    assert!(card(&world, id).situation.contains("20 monedas"));
    answer(&mut world, id, 0);
    let campaign = world.campaign().unwrap();
    assert_eq!(
        (campaign.owed(tenant), campaign.homes[tenant].coins),
        (0, 5)
    );
    // Without the coin it cannot be chosen.
    let (mut world, id, ..) = owing(19);
    assert!(card(&world, id).options[0].blocked.is_some());
    assert!(world.answer(id, Some(0)).is_err());
}

#[test]
fn asking_for_time_gets_what_the_owner_is_like_and_costs_their_opinion() {
    for (wealth, stays) in [(50, true), (90, false)] {
        let (mut world, id, tenant, owner, house) = owing(0);
        with(&mut world, |campaign, _| {
            campaign.lives[owner].values[0] = wealth;
        });
        let before = world.campaign().unwrap().opinion_of(owner, id);
        answer(&mut world, id, 1);
        with(&mut world, |campaign, world| {
            assert!(campaign.opinion_of(owner, id) < before);
            campaign.homes[tenant].coins = 0;
            campaign.pay_rent(world, tenant, house);
            assert_eq!(campaign.roof(tenant) == Roof::Rented(house), stays);
        });
    }
}

/// Time is lent, not given: when it is over, the owner judges again as they are that day.
#[test]
fn the_time_an_owner_gives_runs_out() {
    let (mut world, id, tenant, owner, house) = owing(0);
    with(&mut world, |campaign, _| {
        campaign.lives[owner].values[0] = 50;
    });
    answer(&mut world, id, 1);
    let days = haggling().time_days;
    with(&mut world, |campaign, world| {
        // They care more for coin from now on.
        campaign.lives[owner].values[0] = 90;
        let asked = campaign.day;
        for (day, stays) in [(days - 1, true), (days, false)] {
            campaign.day = asked + day;
            campaign.homes[tenant].coins = 0;
            campaign.pay_rent(world, tenant, house);
            assert_eq!(campaign.roof(tenant) == Roof::Rented(house), stays, "{day}");
        }
    });
}

/// A followed owner of a field nobody of theirs works, and a rich home that would buy it.
fn wanted(listed: bool) -> (World, usize, usize, usize) {
    let mut world = start(1);
    let (seller, buyer) = with(&mut world, |campaign, _| {
        (family(campaign, 0, 0), family(campaign, 0, 1))
    });
    let id = head(&world, seller);
    world.follow(id).unwrap();
    let field = with(&mut world, |campaign, world| {
        let mut all = campaign.holdings.all.iter().enumerate();
        let free = all.find(|&(id, h)| {
            let common = h.parts[0].owner == Owner::Common;
            h.kind == HoldingKind::Field
                && h.town == 0
                && common
                && campaign.workers_of(id).is_empty()
        });
        let field = free.unwrap().0;
        campaign.holdings.all[field].parts = shared(&[id]);
        for home in campaign.active_homes.clone() {
            campaign.homes[home].coins = 0;
        }
        campaign.homes[seller].coins = 1_000_000;
        campaign.homes[buyer].coins = 1_000_000;
        let head = campaign.heads(world, buyer)[0];
        campaign.lives[head].values[0] = 50;
        for person in campaign.homes[buyer].members.clone() {
            campaign.lives[person].opinions.clear();
        }
        if listed {
            campaign.holdings.offers.insert(field, campaign.day);
            let price = campaign.asked(field).unwrap();
            assert!(campaign.ask_about_sale(world, field, buyer, price, 1_000_000));
        } else {
            let register = campaign.register();
            campaign.approach(world, seller, &[field], &register);
        }
        field
    });
    evening(&mut world);
    (world, id, buyer, field)
}

fn owns(world: &World, home: usize, holding: usize) -> bool {
    let campaign = world.campaign().unwrap();
    campaign.own_permille(home, &campaign.holdings.all[holding]) > 0
}

#[test]
fn a_neighbour_comes_with_an_offer_nobody_asked_for() {
    for option in 0..3 {
        let (mut world, id, buyer, field) = wanted(false);
        let price = world.campaign().unwrap().price(field);
        let before = world.campaign().unwrap().homes[buyer].coins;
        let said = card(&world, id);
        assert!(said.situation.contains(&price.to_string()), "{said:?}");
        answer(&mut world, id, option);
        assert_eq!(owns(&world, buyer, field), option < 2);
        let paid = before - world.campaign().unwrap().homes[buyer].coins;
        assert_eq!(paid, [price, price * 1_200 / 1_000, 0][option]);
    }
}

/// A ruin is cheap, and the card says why.
#[test]
fn a_card_tells_the_state_of_what_is_sold() {
    let (mut world, id, _, field) = wanted(true);
    let said = |world: &World| card(world, id).situation;
    assert!(said(&world).contains("Deja al dueño"));
    assert!(!said(&world).contains("cansada"));
    with(&mut world, |campaign, _| {
        campaign.holdings.all[field].condition = 200;
    });
    assert!(said(&world).contains("cansada"), "{}", said(&world));
}

/// Whoever cares for coin does not pay more than the price, however much they have.
#[test]
fn a_careful_buyer_walks_away_and_the_thing_stays_on_sale() {
    let (mut world, id, buyer, field) = wanted(true);
    with(&mut world, |campaign, world| {
        let head = campaign.heads(world, buyer)[0];
        campaign.lives[head].values[0] = 90;
    });
    answer(&mut world, id, 1);
    assert!(!owns(&world, buyer, field));
    let campaign = world.campaign().unwrap();
    assert!(campaign.holdings.offers.contains_key(&field));
    let told = campaign.events().next_back().unwrap();
    assert!(told.text.contains("se va") && !told.text.contains('{'));
}

#[test]
fn what_its_owner_keeps_is_not_put_on_sale_for_a_year() {
    let (mut world, id, _, field) = wanted(true);
    answer(&mut world, id, 2);
    let home = world.campaign().unwrap().lives[id].household;
    for (days, listed) in [(0, false), (335, false), (336, true)] {
        with(&mut world, |campaign, world| {
            let day = campaign.day;
            campaign.day += days;
            campaign.forget_answers();
            // In need, character would sell what is not used.
            campaign.homes[home].coins = 0;
            campaign.holdings.income[home] = [0; 2];
            for (id, holding) in campaign.holdings.all.iter_mut().enumerate() {
                if holding.kind == HoldingKind::House && id != field {
                    holding.parts = vec![Part {
                        owner: Owner::Common,
                        permille: 1_000,
                    }];
                }
            }
            let register = campaign.register();
            campaign.look_at_property(world, home, &register);
            assert_eq!(campaign.holdings.offers.contains_key(&field), listed);
            campaign.day = day;
        });
    }
}

/// A followed home with plenty, and a field on sale by another that has waited `days`.
fn for_sale(days: u32) -> (World, usize, usize, usize) {
    let mut world = start(1);
    let buyer = with(&mut world, |campaign, _| family(campaign, 0, 0));
    let id = head(&world, buyer);
    world.follow(id).unwrap();
    let field = with(&mut world, |campaign, world| {
        let seller = family(campaign, 0, 1);
        let owner = campaign.heads(world, seller)[0];
        let mut fields = campaign.holdings.all.iter().enumerate();
        let mut free = fields.by_ref().filter(|&(id, h)| {
            h.kind == HoldingKind::Field && h.town == 0 && !campaign.uses(buyer, id)
        });
        let field = free.next().unwrap().0;
        campaign.holdings.all[field].parts = shared(&[owner]);
        campaign.homes[seller].coins = 1_000_000;
        campaign.homes[buyer].coins = 1_000_000;
        campaign.holdings.offers.insert(field, campaign.day - days);
        let price = campaign.asked(field).unwrap();
        assert!(campaign.ask_about_sale(world, field, buyer, price, 1_000_000));
        field
    });
    evening(&mut world);
    (world, id, buyer, field)
}

#[test]
fn what_is_on_sale_can_be_bought_haggled_for_or_let_pass() {
    for (option, bought) in [(0, true), (1, false), (2, false)] {
        let (mut world, id, buyer, field) = for_sale(0);
        assert!(card(&world, id).situation.contains("vende un campo"));
        answer(&mut world, id, option);
        assert_eq!(owns(&world, buyer, field), bought, "option {option}");
    }
}

/// Nobody came for two months: they take less.
#[test]
fn a_seller_who_has_waited_takes_less() {
    let mut world = for_sale(0).0;
    with(&mut world, |campaign, world| {
        campaign.day += 56;
        let (seller, buyer) = (family(campaign, 0, 1), family(campaign, 0, 0));
        let owner = campaign.heads(world, seller)[0];
        let mut offers = campaign.holdings.offers.keys().copied();
        let field = offers
            .find(|&id| campaign.landlord(id) == Some(owner))
            .unwrap();
        let price = campaign.asked(field).unwrap();
        let least = campaign.least_taken(field, price);
        assert_eq!(least, price * 850 / 1_000);
        assert_ne!(seller, buyer);
    });
}

/// Printing a game does not tell how far somebody would go.
#[test]
fn an_ask_does_not_print_what_the_other_would_pay() {
    let ask = Ask::Sell {
        holding: 7,
        buyer: 3,
        price: 100,
        most: 987_654,
        listed: false,
    };
    assert!(!format!("{ask:?}").contains("987654"));
}

/// Years of a rich life: it is asked, what it answers is saved, and the save replays.
#[test]
fn a_life_that_answers_its_offers_replays_the_same() {
    let mut asked = 0;
    for seed in 1..=3 {
        let mut world = start(seed);
        let id = {
            let campaign = world.campaign().unwrap();
            let month = world.month;
            let mut heads = campaign
                .active_homes
                .iter()
                .filter_map(|&home| {
                    let id = *campaign.homes[home].members.first()?;
                    (20..30)
                        .contains(&world.people[id].age(month))
                        .then_some((campaign.homes[home].coins, id))
                })
                .collect::<Vec<_>>();
            heads.sort_unstable();
            heads.last().unwrap().1
        };
        world.follow(id).unwrap();
        for day in 0..12 * DAYS_PER_YEAR {
            while let Some(kind) = world.moment_kind(id) {
                let deal = matches!(kind, MomentKind::Deal | MomentKind::Rent);
                asked += u32::from(deal);
                let option = deal.then_some(day as usize % 3);
                if option.is_none() || world.answer(id, option).is_err() {
                    world.answer(id, None).unwrap();
                }
            }
            world.advance_day();
        }
        let bytes = replay::encode(&world);
        let back = replay::restore(&bytes).unwrap();
        assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    }
    assert!(asked > 3, "asked {asked}");
}
