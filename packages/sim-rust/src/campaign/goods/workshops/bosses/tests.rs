//! Whose a workshop is, who runs it, how, and what those who work there make of it.
use super::super::super::homes::tests::{change, family};
use super::super::tests::{days, month, open, shop};
use super::*;

const SHOP: WorkshopKind = WorkshopKind::Bakery;

/// The oven of the town of the good hand, a holding of the town's, with its records in order.
fn bakery() -> (World, usize) {
    let (mut world, baker) = open();
    let campaign = change(&mut world);
    assert!(campaign.holdings_enabled());
    campaign.bosses_turn_on();
    let event = campaign.event_add(EventKind::Goods, Some(0), &[baker], None, "abre".into());
    let holding = campaign.own_shop(0, SHOP, event);
    let shops = &mut campaign.goods.shops.open[0];
    shops.iter_mut().find(|s| s.kind == SHOP).unwrap().holding = Some(holding);
    with(&mut world, |campaign, world| campaign.name_bosses(world, 0));
    (world, baker)
}

fn with<T>(world: &mut World, act: impl FnOnce(&mut Campaign, &World) -> T) -> T {
    let mut campaign = world.campaign.take().unwrap();
    let result = act(&mut campaign, world);
    world.campaign = Some(campaign);
    result
}

/// A family other than the baker's buys it. Returns who runs it.
fn sold() -> (World, usize, usize) {
    let (mut world, baker) = bakery();
    let home = (0..)
        .map(|turn| family(&world, turn))
        .find(|&home| home != world.campaign().unwrap().lives[baker].household)
        .unwrap();
    with(&mut world, |campaign, world| {
        let holding = campaign.shop_holding(0, SHOP).unwrap();
        campaign.change_hands(world, holding, home, 500, None);
    });
    let owner = world.campaign().unwrap().shop_boss(0, SHOP).unwrap();
    (world, baker, owner)
}

/// Makes somebody love wealth this much, and be as unfair.
fn like(world: &mut World, person: usize, greed: u8) {
    let life = &mut change(world).lives[person];
    (life.values[0], life.values[6], life.traits[3]) = (greed, 100 - greed, 100 - greed);
}

fn style(greed: u8) -> Style {
    let (mut world, _, owner) = sold();
    like(&mut world, owner, greed);
    world.campaign().unwrap().work_manner(owner)
}

fn at(world: &World) -> usize {
    let shops = world.campaign().unwrap().workshops(0).iter();
    shops.clone().position(|s| s.kind == SHOP).unwrap()
}

fn ill(world: &mut World, person: usize) {
    change(world).lives[person].condition = Some(Condition::Fever);
}

fn says(world: &World, kind: EventKind, text: &str) -> bool {
    let mut events = world.campaign().unwrap().events();
    events.any(|event| event.kind == kind && event.text.contains(text))
}

#[test]
fn an_oven_is_the_towns_until_a_family_buys_it() {
    let (world, baker) = bakery();
    let campaign = world.campaign().unwrap();
    let holding = campaign.shop_holding(0, SHOP).unwrap();
    assert_eq!(campaign.holdings()[holding].parts[0].owner, Owner::Town(0));
    assert_eq!(campaign.shop_boss(0, SHOP), Some(baker), "its best worker");
    assert!(campaign.on_sale(0).iter().any(|&(id, _)| id == holding));
    let total = campaign.total_coins();
    let (sold, _, owner) = sold();
    let campaign = sold.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    assert_ne!(owner, baker);
    assert!(campaign.household_part(owner, holding) > 0);
}

#[test]
fn what_is_left_goes_to_its_owner() {
    let (mut world, _, owner) = sold();
    let index = at(&world);
    let campaign = change(&mut world);
    campaign.goods.shops.open[0][index].till += 5_000;
    let home = campaign.lives[owner].household;
    let (before, treasury) = (campaign.homes[home].coins, campaign.treasury[0]);
    let total = campaign.total_coins();
    let mut campaign = world.campaign.take().unwrap();
    campaign.settle_shops(&mut world, 0);
    world.campaign = Some(campaign);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    assert!(campaign.homes[home].coins > before + 1_000);
    assert_eq!(campaign.treasury[0], treasury);
    assert!(campaign.boss_totals().earned > 1_000);
}

#[test]
fn a_manner_comes_from_who_they_are_and_what_they_lived() {
    assert_eq!(
        [style(90), style(50), style(10)],
        [Style::Hard, Style::Even, Style::Kind]
    );
    let (mut world, _, owner) = sold();
    like(&mut world, owner, 50);
    change(&mut world).live_work(owner, 50);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.lived_at_work(owner), 20, "life has a limit");
    assert_eq!(campaign.work_manner(owner), Style::Hard);
}

#[test]
fn a_hard_boss_pays_less_and_asks_more() {
    let (world, baker, owner) = sold();
    let run = |greed: u8| {
        let mut world = world.clone();
        like(&mut world, owner, greed);
        let home = world.campaign().unwrap().lives[baker].household;
        with(&mut world, |campaign, _| {
            campaign.price_shops(0);
            campaign.homes[home].coins = 0;
        });
        let index = at(&world);
        let shop = &world.campaign().unwrap().goods.shops.open[0][index];
        let asked = world.campaign().unwrap().shop_asks_percent(shop);
        let price = shop.price;
        let total = world.campaign().unwrap().total_coins();
        days(&mut world, 28);
        assert_eq!(world.campaign().unwrap().total_coins(), total);
        (world.campaign().unwrap().homes[home].coins, asked, price)
    };
    let (hard, even, kind) = (run(90), run(50), run(10));
    assert!(
        hard.0 < even.0 && even.0 < kind.0,
        "{hard:?} {even:?} {kind:?}"
    );
    assert!(hard.1 > even.1 && even.1 > kind.1);
    assert!(hard.2 >= kind.2);
}

/// A month in bed of somebody who works for `greed`. Returns the world, and who.
fn absent(greed: u8) -> (World, usize, usize) {
    let (mut world, baker, owner) = sold();
    like(&mut world, owner, greed);
    ill(&mut world, baker);
    days(&mut world, 27);
    (world, baker, owner)
}

#[test]
fn whoever_is_ill_loses_the_place_or_keeps_it() {
    let (hard, baker, boss) = absent(90);
    let campaign = hard.campaign().unwrap();
    assert_eq!(campaign.workplace(baker), None);
    assert!(campaign.opinion_of(baker, boss) <= -20);
    assert!(says(&hard, EventKind::Work, "está en cama"));
    let (kind, baker, boss) = absent(10);
    let campaign = kind.campaign().unwrap();
    assert_eq!(campaign.workplace(baker), Some(SHOP));
    assert!(campaign.opinion_of(baker, boss) > 0);
    assert!(says(&kind, EventKind::Work, "guarda"));
}

/// What the inner life is told of a place lost, kept or left. Most islands sack nobody in decades.
#[test]
fn each_end_of_a_place_says_what_news_it_is() {
    type Act = fn(&mut Campaign, &World, usize, usize);
    let cases: [(Act, i8); 4] = [
        (|c, w, at, id| c.replace_absent(w, 0, at, id), -1),
        (|c, w, at, _| c.send_home(w, 0, at), -1),
        (|c, w, at, id| c.keep_worker(w, 0, at, id), 1),
        (
            |c, w, _, id| {
                let boss = c.shop_boss(0, SHOP).unwrap();
                c.move_opinion(id, boss, -100);
                c.month_at_work(w, 0);
            },
            -2,
        ),
    ];
    for (act, tone) in cases {
        let (mut world, baker, owner) = sold();
        like(&mut world, owner, 10);
        change(&mut world).psyche_turn_on();
        let index = at(&world);
        let home = world.campaign().unwrap().lives[owner].household;
        let other = world.campaign().unwrap().homes[home].members[0];
        change(&mut world).goods.shops.open[0][index].workers = vec![other, baker];
        with(&mut world, |campaign, world| {
            act(campaign, world, index, baker)
        });
        let campaign = world.campaign().unwrap();
        let mut told = campaign.events();
        let event = told.rfind(|event| event.kind == EventKind::Work).unwrap();
        assert_eq!(event.actors.last(), Some(&baker), "{}", event.text);
        assert_eq!(campaign.test_tone(event.id), Some(tone), "{}", event.text);
    }
}

#[test]
fn nobody_stands_a_hard_boss_for_ever() {
    let (mut world, baker, owner) = sold();
    like(&mut world, owner, 90);
    like(&mut world, baker, 80);
    for _ in 0..12 {
        with(&mut world, |campaign, world| {
            campaign.day += DAYS_PER_MONTH;
            campaign.month_at_work(world, 0);
        });
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.boss_totals().left >= 1);
    assert_eq!(campaign.workplace(baker), None);
    assert!(campaign.lived_at_work(baker) > 0, "it hardened them");
    assert!(campaign.lived_at_work(owner) < 0, "and it taught the boss");
    let index = at(&world);
    let shop = &campaign.goods.shops.open[0][index];
    assert!(!campaign
        .who_could(&world, 0, shop, |_, _| true)
        .contains(&baker));
}

#[test]
fn a_bad_month_is_paid_by_the_kind() {
    for (greed, pays) in [(10, true), (50, false), (90, false)] {
        let (mut world, _, owner) = sold();
        like(&mut world, owner, greed);
        let index = at(&world);
        let total = world.campaign().unwrap().total_coins();
        let (paid, spent) = with(&mut world, |campaign, world| {
            let home = campaign.lives[owner].household;
            let before = campaign.homes[home].coins;
            let mut shops = std::mem::take(&mut campaign.goods.shops.open[0]);
            let paid = campaign.lean_month(world, 0, &mut shops[index], 40);
            campaign.goods.shops.open[0] = shops;
            (paid, before - campaign.homes[home].coins)
        });
        assert_eq!((paid, spent > 0), (pays, pays), "{greed}");
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), total);
        assert_eq!(campaign.goods.shops.open[0][index].cut, greed == 90);
    }
}

#[test]
fn a_hard_boss_does_with_one_less() {
    let (mut world, baker, owner) = sold();
    let index = at(&world);
    let home = world.campaign().unwrap().lives[owner].household;
    let other = world.campaign().unwrap().homes[home].members[0];
    let shop = &mut change(&mut world).goods.shops.open[0][index];
    shop.workers = vec![other, baker];
    for (greed, workers) in [(50, 2), (90, 1)] {
        like(&mut world, owner, greed);
        with(&mut world, |campaign, world| {
            let mut shops = std::mem::take(&mut campaign.goods.shops.open[0]);
            campaign.thin_month(&mut shops[index]);
            campaign.goods.shops.open[0] = shops;
            campaign.lay_off(world, 0);
        });
        let campaign = world.campaign().unwrap();
        let shop = &campaign.goods.shops.open[0][index];
        assert_eq!(shop.workers.len(), workers, "{greed}");
    }
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.workplace(baker), None);
    assert!(campaign.opinion_of(baker, owner) < 0);
    assert!(says(&world, EventKind::Work, "despide"));
}

#[test]
fn each_boss_takes_somebody_else() {
    let (mut world, _, owner) = sold();
    let index = at(&world);
    let shop = world.campaign().unwrap().goods.shops.open[0][index].clone();
    let taken = |world: &mut World, greed: u8| {
        like(world, owner, greed);
        with(world, |campaign, world| {
            campaign.take_on(world, 0, &shop, |c, id| !c.of_the_house(&shop, id))
        })
        .unwrap()
    };
    let mut wages = [90, 50, 10].map(|greed| {
        let mut world = world.clone();
        let id = taken(&mut world, greed);
        let campaign = world.campaign().unwrap();
        (
            campaign.wage_permille(id),
            campaign.skill_in(id, Skill::Baking),
        )
    });
    assert!(
        wages[0].0 <= wages[1].0,
        "the hard look at the wage: {wages:?}"
    );
    assert!(wages[1].1 >= wages[0].1, "the even at the skill: {wages:?}");
    // Whoever thinks badly of them does not come.
    let id = taken(&mut world, 50);
    change(&mut world).move_opinion(id, owner, -40);
    assert_ne!(taken(&mut world, 50), id);
    wages.sort_unstable();
}

#[test]
fn a_trusted_worker_takes_over() {
    let (mut world, baker, owner) = sold();
    let home = world.campaign().unwrap().lives[owner].household;
    for id in world.campaign().unwrap().homes[home].members.clone() {
        ill(&mut world, id);
    }
    with(&mut world, |campaign, world| campaign.name_bosses(world, 0));
    assert_eq!(world.campaign().unwrap().shop_boss(0, SHOP), Some(baker));
    assert!(says(&world, EventKind::Goods, "se hace cargo"));
}

#[test]
fn an_apprentice_learns_with_a_name_and_may_inherit() {
    let (mut world, _, owner) = sold();
    like(&mut world, owner, 50);
    with(&mut world, |campaign, world| campaign.teach(world, 0));
    let index = at(&world);
    let id = world.campaign().unwrap().goods.shops.open[0][index]
        .apprentice
        .expect("somebody of the town is of age to learn");
    assert!(says(&world, EventKind::Work, "de aprendiz"));
    let before = world.campaign().unwrap().skill_in(id, Skill::Baking);
    for _ in 0..60 {
        change(&mut world).day += DAYS_PER_MONTH;
        with(&mut world, |campaign, world| {
            if campaign.goods.shops.open[0][index].apprentice == Some(id) {
                campaign.teach(world, 0);
            }
        });
    }
    let campaign = world.campaign().unwrap();
    assert!(campaign.skill_in(id, Skill::Baking) > before);
    assert_eq!(campaign.learnt_with(id), Some(owner));
    let holding = campaign.shop_holding(0, SHOP).unwrap();
    change(&mut world).goods.shops.staff.insert(id, (SHOP, 5));
    change(&mut world).move_opinion(id, owner, 30);
    let heir = with(&mut world, |campaign, world| {
        campaign.shop_heir(world, holding, owner, 0)
    });
    assert_eq!(heir, Some(id));
}

#[test]
fn closing_teaches_whoever_ran_it() {
    let (mut world, _, owner) = sold();
    let holding = world.campaign().unwrap().shop_holding(0, SHOP).unwrap();
    let total = world.campaign().unwrap().total_coins();
    let mut campaign = world.campaign.take().unwrap();
    campaign.close_shop(&mut world, 0, SHOP, None);
    world.campaign = Some(campaign);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    assert_eq!(campaign.lived_at_work(owner), 8);
    assert!(campaign.holdings()[holding].gone);
    assert!(shop(&world, SHOP).is_none());
}

/// The followed owner is asked, and what they say is done.
#[test]
fn whoever_is_followed_decides() {
    let (mut world, baker, owner) = sold();
    like(&mut world, owner, 90);
    change(&mut world).followed = Some(owner);
    ill(&mut world, baker);
    days(&mut world, 27);
    with(&mut world, |campaign, _| campaign.ask_manner(0));
    let asks = with(&mut world, |campaign, _| campaign.take_shop_asks());
    let matters: Vec<_> = asks.iter().map(|ask| ask.matter).collect();
    assert_eq!(matters, [ShopMatter::Absence, ShopMatter::Manner]);
    assert_eq!(world.campaign().unwrap().workplace(baker), Some(SHOP));
    with(&mut world, |campaign, world| {
        assert_eq!(campaign.usual_shop(owner, &asks[0]), 2);
        assert!(campaign.shop_ask_stands(world, owner, &asks[0]));
        campaign.run_shop(world, owner, &asks[0], 0, true);
        campaign.run_shop(world, owner, &asks[1], 0, true);
    });
    let campaign = world.campaign().unwrap();
    assert_eq!(
        campaign.workplace(baker),
        Some(SHOP),
        "kept, against character"
    );
    assert_eq!(campaign.work_manner(owner), Style::Kind, "as they said");
    month(&mut world);
    let mut campaign = world.campaign.take().unwrap();
    campaign.followed = None;
    assert_eq!(campaign.work_manner(owner), Style::Hard, "only in the seat");
}

#[test]
fn an_owner_can_save_the_oven_from_a_third_bad_month() {
    for (option, bad) in [(0, 2), (1, 3)] {
        let (mut world, _, owner) = sold();
        change(&mut world).followed = Some(owner);
        let index = at(&world);
        let total = world.campaign().unwrap().total_coins();
        with(&mut world, |campaign, world| {
            let mut shops = std::mem::take(&mut campaign.goods.shops.open[0]);
            shops[index].bad_months = 2;
            let shop = &mut shops[index];
            assert!(
                campaign.lean_month(world, 0, shop, 40),
                "not lost before asking"
            );
            campaign.goods.shops.open[0] = shops;
            let ask = campaign.take_shop_asks()[0];
            assert_eq!((ask.matter, ask.coins), (ShopMatter::Lean, 40));
            campaign.run_shop(world, owner, &ask, option, true);
        });
        let campaign = world.campaign().unwrap();
        assert_eq!(campaign.total_coins(), total);
        assert_eq!(campaign.goods.shops.open[0][index].bad_months, bad);
    }
}

/// Puts an ask aside for the followed owner of a bad month of 40 coins, and takes it.
fn lean(world: &mut World) -> (bool, Option<asked::ShopAsk>) {
    let index = at(world);
    with(world, |campaign, world| {
        let mut shops = std::mem::take(&mut campaign.goods.shops.open[0]);
        let paid = campaign.lean_month(world, 0, &mut shops[index], 40);
        campaign.goods.shops.open[0] = shops;
        (paid, campaign.take_shop_asks().first().copied())
    })
}

#[test]
fn nobody_gets_two_places() {
    let (mut world, baker, owner) = sold();
    let index = at(&world);
    let free: Vec<usize> = with(&mut world, |campaign, world| {
        let shop = campaign.goods.shops.open[0][index].clone();
        campaign.who_could(world, 0, &shop, |_, _| true)
    });
    let ask = asked::ShopAsk {
        town: 0,
        kind: SHOP,
        matter: ShopMatter::Hire,
        other: Some(baker),
        picks: [baker, free[0], free[1]],
        coins: 0,
    };
    let stands = |world: &World| {
        world
            .campaign()
            .unwrap()
            .shop_ask_stands(world, owner, &ask)
    };
    assert!(stands(&world));
    // Another of them got the next place meanwhile.
    let shops = &mut change(&mut world).goods.shops;
    shops.open[0][index].workers.push(free[0]);
    shops.staff.insert(free[0], (SHOP, 5));
    assert!(!stands(&world));
}

#[test]
fn nobody_puts_in_the_coin_of_another_home() {
    // The owner's home is ill and the baker runs it: kind, and followed or not.
    for followed in [false, true] {
        let (mut world, baker, owner) = sold();
        let home = world.campaign().unwrap().lives[owner].household;
        for id in world.campaign().unwrap().homes[home].members.clone() {
            ill(&mut world, id);
        }
        with(&mut world, |campaign, world| campaign.name_bosses(world, 0));
        like(&mut world, baker, 10);
        change(&mut world).followed = followed.then_some(baker);
        let coins = world.campaign().unwrap().homes[home].coins;
        assert_eq!(lean(&mut world), (false, None), "{followed}");
        assert_eq!(world.campaign().unwrap().homes[home].coins, coins);
    }
}

#[test]
fn a_bad_month_is_asked_or_counted() {
    let (mut world, baker, owner) = sold();
    change(&mut world).followed = Some(owner);
    let index = at(&world);
    let asked = |world: &mut World| {
        let mut shops = std::mem::take(&mut change(world).goods.shops.open[0]);
        with(world, |campaign, world| {
            assert!(campaign.lean_month(world, 0, &mut shops[index], 40));
        });
        change(world).goods.shops.open[0] = shops;
    };
    let evening = |world: &mut World| {
        let mut campaign = world.campaign.take().unwrap();
        campaign.shop_evening(world);
        world.campaign = Some(campaign);
    };
    // Whoever would have gone is there no more: they are still asked.
    asked(&mut world);
    let shop = &mut change(&mut world).goods.shops.open[0][index];
    shop.workers = vec![owner];
    change(&mut world).goods.shops.staff.remove(&baker);
    evening(&mut world);
    assert_eq!(world.moment_kind(owner), Some(MomentKind::Shop));
    // The month counts if they no longer run it.
    let (mut world, baker, owner) = sold();
    change(&mut world).followed = Some(owner);
    asked(&mut world);
    change(&mut world).goods.shops.open[0][index].boss = Some(baker);
    evening(&mut world);
    assert_eq!(world.moment_kind(owner), None);
    let shop = &world.campaign().unwrap().goods.shops.open[0][index];
    assert_eq!(shop.bad_months, 1);
}

#[test]
fn only_the_living_decide_and_only_about_whoever_works_there() {
    let long = |world: &mut World, id: usize| {
        let index = at(world);
        let days = bossing().replace_days;
        let shop = &mut change(world).goods.shops.open[0][index];
        shop.missed.insert(id, days);
        with(world, |campaign, world| campaign.look_at_absent(world, 0));
        let totals = world.campaign().unwrap().boss_totals();
        totals.kept + totals.replaced
    };
    let (mut world, baker, owner) = sold();
    ill(&mut world, baker);
    let alive = world.clone();
    world.people[owner].died = Some(0);
    assert_eq!(long(&mut world, baker), 0, "a dead boss says nothing");
    let mut world = alive.clone();
    assert_eq!(long(&mut world, baker), 1);
    let mut world = alive.clone();
    world.people[baker].died = Some(0);
    assert_eq!(long(&mut world, baker), 0, "nor is a dead worker replaced");
    let mut world = alive;
    let index = at(&world);
    change(&mut world).goods.shops.open[0][index]
        .workers
        .clear();
    assert_eq!(long(&mut world, baker), 0, "nor whoever left");
}

#[test]
fn half_a_year_of_help_is_the_most() {
    let (mut world, _, owner) = sold();
    change(&mut world).followed = Some(owner);
    let ask = lean(&mut world).1.unwrap();
    assert_eq!(world.campaign().unwrap().help_ends(&ask), None);
    let index = at(&world);
    change(&mut world).goods.shops.open[0][index].covered = bossing().cover_months;
    assert_eq!(
        world.campaign().unwrap().help_ends(&ask),
        Some(asked::HelpEnds::Months)
    );
}

#[test]
fn bad_data_is_refused() {
    let good = include_str!("../../../../../../../data/world/bosses.json");
    assert!(parse(good).is_ok());
    for (from, to) in [
        ("\"hardFrom\": 55", "\"hardFrom\": 10"),
        ("\"fadeMonths\": 3", "\"fadeMonths\": 0"),
        ("[0, 500, 1000]", "[0, 500, 1001]"),
        ("\"leastPercent\": 50", "\"leastPercent\": 500"),
    ] {
        assert!(good.contains(from), "{from}");
        assert!(parse(&good.replace(from, to)).is_err(), "{to}");
    }
}
