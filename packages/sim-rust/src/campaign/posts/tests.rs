//! What needs a person's true skill, opinions or death to be set.
use super::*;

const MONTH: u32 = DAYS_PER_MONTH;

fn game(seed: u32) -> World {
    let options = CampaignOptions {
        hands: true,
        posts: true,
        careers: true,
        land: true,
        offices: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.quiet_rulers(true);
    live(&mut world, 3 * MONTH);
    world
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn change(world: &mut World) -> &mut Campaign {
    world.campaign.as_mut().unwrap()
}

/// A ruled town with a sea.
fn ruled(world: &World) -> usize {
    let campaign = world.campaign().unwrap();
    (0..campaign.town_count())
        .find(|&t| campaign.seat(t).is_some() && campaign.default_shares(t)[1] > 0)
        .unwrap()
}

fn train(world: &mut World, person: usize, trade: &str, skill: u16) {
    let since = 0;
    let track = track_by_id(trade).unwrap() as u8;
    let job = Job {
        track,
        rank: 1,
        skill,
        since,
    };
    change(world).jobs.insert(person, job);
}

fn opinion(world: &World, of: usize, about: usize) -> i8 {
    let life = world.campaign().unwrap().life(of).unwrap();
    let found = life.opinions.iter().find(|(id, _)| *id == about);
    found.map_or(0, |&(_, value)| value)
}

fn told(world: &World, town: usize, word: &str) -> Vec<Event> {
    let events = world.campaign().unwrap().events();
    events
        .filter(|e| e.town == Some(town) && e.text.contains(word))
        .cloned()
        .collect()
}

#[test]
fn effect_runs_from_worst_to_best() {
    assert_eq!(
        [0, 250, 500, 750, 1_000].map(effect),
        [880, 940, 1_000, 1_075, 1_150]
    );
}

#[test]
fn a_good_head_yields_more_and_a_bad_one_less() {
    let mut world = game(1);
    let town = ruled(&world);
    let person = world.campaign().unwrap().eligible(&world, town)[0];
    for (post, trade) in [
        (Post::Fields, "farmer"),
        (Post::Sea, "fisher"),
        (Post::Woods, "forester"),
        (Post::Works, "craft"),
        (Post::Watch, "guard"),
        (Post::Treasury, "collector"),
    ] {
        world.name_to_post(town, post, person).unwrap();
        for (skill, expected) in [(0, 880), (500, 1_000), (1_000, 1_150)] {
            train(&mut world, person, trade, skill);
            let campaign = world.campaign().unwrap();
            assert_eq!(campaign.post_permille(town, post), expected);
            match Area::ALL.get(post as usize) {
                Some(&area) => assert_eq!(campaign.area_yield(town, area), expected),
                None => assert_eq!(campaign.treasury_catch(town, 400), 400 * expected / 1_000),
            }
        }
        train(&mut world, person, "medicine", 1_000);
        assert!(world.campaign().unwrap().post_permille(town, post) < 1_000);
        world.dismiss(town, post).unwrap();
    }
}

#[test]
fn years_in_a_post_teach_it() {
    let mut world = game(1);
    let town = ruled(&world);
    let person = world.campaign().unwrap().eligible(&world, town)[0];
    train(&mut world, person, "farmer", 500);
    world.name_to_post(town, Post::Fields, person).unwrap();
    for (years, ability) in [(0, 500), (5, 550), (30, 600)] {
        let campaign = change(&mut world);
        campaign.day += years * DAYS_PER_YEAR;
        let holder = campaign.holder(town, Post::Fields).unwrap();
        assert_eq!(campaign.holder_ability(holder, Post::Fields), ability);
        campaign.day -= years * DAYS_PER_YEAR;
    }
}

#[test]
fn an_empty_post_costs_five_percent() {
    let world = game(1);
    let town = ruled(&world);
    let campaign = world.campaign().unwrap();
    for area in Area::ALL {
        assert_eq!(campaign.area_yield(town, area), 950);
    }
    assert_eq!(campaign.treasury_catch(town, 400), 380);
}

#[test]
fn naming_a_relative_over_a_better_one_is_noticed() {
    let mut world = game(1);
    let town = ruled(&world);
    let ruler = world.campaign().unwrap().seat(town).unwrap().ruler;
    let people = world.campaign().unwrap().eligible(&world, town);
    let [cousin, able, friend] = [people[0], people[1], people[2]];
    for &id in &people {
        train(&mut world, id, "farmer", 100);
    }
    train(&mut world, able, "farmer", 900);
    // Two children of the same mother.
    let mother = people[3];
    world.people[ruler].parents = Some([mother, mother]);
    world.people[cousin].parents = Some([mother, mother]);
    change(&mut world).lives[able].opinions = vec![(friend, 60)];
    for id in [cousin, able, friend] {
        change(&mut world).lives[id]
            .opinions
            .retain(|&(peer, _)| peer != ruler);
    }
    world.name_to_post(town, Post::Fields, cousin).unwrap();
    assert_eq!(opinion(&world, cousin, ruler), 20);
    assert_eq!(opinion(&world, able, ruler), -15);
    assert_eq!(opinion(&world, friend, ruler), -5);
    let event = told(&world, town, "sabía más");
    assert_eq!(event.len(), 1);
    assert_eq!(event[0].actors[..], [able, cousin, ruler]);
    assert!(world
        .campaign()
        .unwrap()
        .event(event[0].cause.unwrap())
        .unwrap()
        .text
        .contains("al frente"));
    world.dismiss(town, Post::Fields).unwrap();
    assert_eq!(opinion(&world, cousin, ruler), -10);
    // The same choice of a stranger, or of family as good as anyone, passes without a word.
    world.people[cousin].parents = None;
    world.name_to_post(town, Post::Fields, cousin).unwrap();
    world.people[cousin].parents = Some([mother, mother]);
    train(&mut world, cousin, "farmer", 800);
    world.dismiss(town, Post::Fields).unwrap();
    world.name_to_post(town, Post::Fields, cousin).unwrap();
    assert_eq!(told(&world, town, "sabía más").len(), 1);
}

/// Something that takes a holder (town, person) from their post.
type Ending = fn(&mut World, usize, usize);

#[test]
fn a_post_ends_with_its_holder() {
    let start = game(1);
    let town = ruled(&start);
    let person = start.campaign().unwrap().eligible(&start, town)[0];
    let ends: [(&str, Ending); 4] = [
        ("tras su muerte", |world, person, _| {
            let month = world.month;
            world.people[person].died = Some(month);
        }),
        ("al irse", |world, person, town| {
            world.people[person].town = (town + 1) % TOWN_COUNT;
        }),
        ("por la edad", |world, person, _| {
            world.people[person].born -= 70 * 12;
        }),
        ("al tomar el gobierno", |world, person, town| {
            let mut campaign = world.campaign.take().unwrap();
            campaign.install(world, town, person, 500, "por herencia", None);
            world.campaign = Some(campaign);
        }),
    ];
    for (why, end) in ends {
        let mut world = start.clone();
        world.name_to_post(town, Post::Woods, person).unwrap();
        end(&mut world, person, town);
        let mut campaign = world.campaign.take().unwrap();
        campaign.end_posts(&world);
        world.campaign = Some(campaign);
        assert_eq!(
            world.campaign().unwrap().holder(town, Post::Woods),
            None,
            "{why}"
        );
        let events = told(&world, town, why);
        let last = events.last().unwrap();
        assert!(
            last.text.contains("el monte") && last.cause.is_some(),
            "{why}"
        );
    }
}

#[test]
fn a_holder_who_dies_leaves_the_post_that_day() {
    let mut world = game(1);
    let town = ruled(&world);
    // The oldest who can still be named are the likeliest to go.
    let mut people = world.campaign().unwrap().eligible(&world, town);
    people.sort_by_key(|&id| world.people[id].born);
    for (post, &person) in Post::ALL.into_iter().zip(&people) {
        world.name_to_post(town, post, person).unwrap();
    }
    for _ in 0..8 * DAYS_PER_YEAR {
        world.advance_day();
        for holder in Post::ALL
            .iter()
            .filter_map(|&p| world.campaign().unwrap().holder(town, p))
        {
            assert!(world.people[holder.person].died.is_none());
        }
    }
    let ended = told(&world, town, "Nadie está al frente");
    assert!(!ended.is_empty());
    let campaign = world.campaign().unwrap();
    for event in ended.iter().filter(|e| e.text.contains("muerte")) {
        let cause = campaign.event(event.cause.unwrap()).unwrap();
        assert_eq!((cause.kind, cause.day), (EventKind::Death, event.day));
    }
}

#[test]
fn wages_are_owed_when_the_treasury_is_empty_and_coin_is_conserved() {
    let mut world = game(1);
    let town = ruled(&world);
    let person = world.campaign().unwrap().eligible(&world, town)[0];
    world.name_to_post(town, Post::Works, person).unwrap();
    let coins = world.campaign().unwrap().total_coins();
    let mut campaign = world.campaign.take().unwrap();
    let home = campaign.lives[person].household;
    let owed = |c: &Campaign| c.holder(town, Post::Works).unwrap().owed;
    let wage = campaign.post_wage(town);
    let (before, full) = (campaign.homes[home].coins, campaign.treasury[town]);
    campaign.treasury[town] = 0;
    campaign.monthly_posts(&world);
    campaign.monthly_posts(&world);
    assert!(wage > 0 && owed(&campaign) == 2 * wage);
    assert_eq!(campaign.homes[home].coins, before);
    campaign.treasury[town] = wage + 1;
    campaign.monthly_posts(&world);
    assert_eq!(owed(&campaign), 2 * wage - 1);
    campaign.treasury[town] = 10 * wage;
    campaign.monthly_posts(&world);
    assert_eq!(
        (owed(&campaign), campaign.homes[home].coins),
        (0, before + 4 * wage)
    );
    assert_eq!(
        campaign.total_coins() + full - (wage + 1) - 10 * wage,
        coins
    );
}

/// A poor town does not pile up a debt it would spend decades on: past a few months, unpaid work is
/// just unpaid.
#[test]
fn a_town_owes_a_few_months_at_most() {
    let mut world = game(1);
    let town = ruled(&world);
    let person = world.campaign().unwrap().eligible(&world, town)[0];
    world.name_to_post(town, Post::Works, person).unwrap();
    let mut campaign = world.campaign.take().unwrap();
    campaign.treasury[town] = 0;
    let wage = campaign.post_wage(town);
    for month in 1..=12 {
        campaign.monthly_posts(&world);
        let owed = campaign.holder(town, Post::Works).unwrap().owed;
        assert_eq!(owed, wage * month.min(rules().owed_months));
    }
}

/// The game has no farmers, fishers, foresters or guards by trade while the land and office careers are
/// off: anyone good at their own trade is then a fair hand at the head of those posts.
#[test]
fn without_a_trade_for_a_post_skill_alone_counts() {
    let mut full = game(1);
    let options = CampaignOptions {
        hands: true,
        posts: true,
        ..CampaignOptions::GAME
    };
    let mut plain = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
    let town = ruled(&full);
    let person = full.campaign().unwrap().eligible(&full, town)[0];
    train(&mut full, person, "faith", 900);
    train(&mut plain, person, "faith", 900);
    let knack = |world: &World, post| world.campaign().unwrap().knack(person, post);
    for post in [Post::Fields, Post::Sea, Post::Woods, Post::Watch] {
        assert_eq!(knack(&plain, post), 900 * rules().untraded_fit / 1_000);
        assert!(knack(&full, post) < knack(&plain, post));
    }
    // Craft and trade are trades in every game: works and treasury still ask for them.
    for post in [Post::Works, Post::Treasury] {
        assert_eq!(knack(&full, post), knack(&plain, post));
    }
}

/// What is said of honesty tells people apart: each of the three lines fits a good share of them.
#[test]
fn a_town_has_upright_people_and_people_to_watch() {
    let mut count = [0; 3];
    for seed in 1..4 {
        let world = game(seed);
        let campaign = world.campaign().unwrap();
        for town in 0..campaign.town_count() {
            for person in campaign.eligible(&world, town) {
                let morals = justice::morals(&campaign.lives[person]) as u32;
                count[band(morals, rules().talk.honesty_bands)] += 1;
            }
        }
    }
    let all: usize = count.iter().sum();
    assert!(count.iter().all(|&n| n * 100 >= all * 15), "{count:?}");
}

#[test]
fn gossip_is_stable_and_sometimes_wrong() {
    let mut wrong = 0;
    for person in 0..1_000 {
        let truth = [person % 3, person / 3 % 3];
        let said = heard(42, person, Post::Sea, truth);
        assert_eq!(said, heard(42, person, Post::Sea, truth));
        let off = said[0].abs_diff(truth[0]) + said[1].abs_diff(truth[1]);
        assert!(
            off <= 1,
            "only a neighbouring band, and only one of the two"
        );
        wrong += off;
    }
    assert!((100..=300).contains(&wrong), "{wrong} in a thousand");
}

#[test]
fn talk_with_numbers_or_unknown_trades_is_refused() {
    let text = include_str!("../../../../../data/world/posts.json");
    assert!(compile(text).is_ok());
    assert!(compile(&text.replace("se defiende", "sabe 5")).is_err());
    assert!(compile(&text.replace("\"collector\"", "\"wizard\"")).is_err());
}

#[test]
fn a_charter_that_takes_the_holder_away_is_why_the_post_ends() {
    let options = CampaignOptions {
        hands: true,
        posts: true,
        charters: true,
        // The island this test was written on, before necessity joined the game. With it the
        // person the test picks (by granting the charter on a copy a day early) is not among
        // those the real charter moves a day later.
        necessity: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options);
    world.quiet_rulers(true);
    let ready = |world: &World| {
        (0..TOWN_COUNT).find(|&town| {
            world.can_grant_charter(town).is_ok() && world.campaign().unwrap().seat(town).is_some()
        })
    };
    while ready(&world).is_none() {
        assert!(!world.finished());
        world.advance_day();
    }
    let town = ready(&world).unwrap();
    let mut after = world.clone();
    after.grant_charter(town).unwrap();
    let person = world
        .campaign()
        .unwrap()
        .eligible(&world, town)
        .into_iter()
        .find(|&id| after.people[id].town != town)
        .unwrap();
    // They came to this town long ago: that move did not end anything.
    change(&mut world).event_add(
        EventKind::Relocation,
        Some(town),
        &[person],
        None,
        "Llegó hace años.".into(),
    );
    live(&mut world, 1);
    world.name_to_post(town, Post::Woods, person).unwrap();
    world.grant_charter(town).unwrap();
    assert_eq!(world.campaign().unwrap().holder(town, Post::Woods), None);
    let last = told(&world, town, "al irse").pop().unwrap();
    let cause = last.cause.unwrap();
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.events[cause].kind, EventKind::Charter);
}
