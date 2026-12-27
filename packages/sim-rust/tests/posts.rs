//! Posts (`campaign/posts.rs`): a named person in charge of each area and of the treasury.
use strata_sim::campaign::{CampaignOptions, Difficulty, Post};
use strata_sim::demo_world::World;
use strata_sim::replay;

const MONTH: u32 = 28;
const POSTS: CampaignOptions = CampaignOptions {
    hands: true,
    posts: true,
    careers: true,
    land: true,
    offices: true,
    ..CampaignOptions::GAME
};

fn start(seed: u32, options: CampaignOptions, days: u32) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.quiet_rulers(true);
    live(&mut world, days);
    world
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

/// The first town with a ruler and people for the fields.
fn ruled(world: &World) -> usize {
    let campaign = world.campaign().unwrap();
    (0..campaign.town_count())
        .find(|&t| {
            campaign.seat(t).is_some() && !campaign.candidates(world, t, Post::Sea).is_empty()
        })
        .unwrap()
}

#[test]
fn candidates_are_few_and_nobody_twice() {
    let world = start(1, POSTS, 12 * MONTH);
    let campaign = world.campaign().unwrap();
    let mut tied = 0;
    for town in (0..campaign.town_count()).filter(|&t| campaign.seat(t).is_some()) {
        let ruler = campaign.seat(town).unwrap().ruler;
        for post in Post::ALL {
            let list = campaign.candidates(&world, town, post);
            let sea = campaign.default_shares(town)[1] > 0;
            assert_eq!(list.is_empty(), post == Post::Sea && !sea);
            assert!(list.len() <= 6);
            for (i, one) in list.iter().enumerate() {
                assert!(one.person != ruler && world.person(one.person).town == town);
                assert!(list[..i].iter().all(|other| other.person != one.person));
                assert!(world.can_name_to_post(town, post, one.person).is_ok());
                tied += usize::from(one.tie.is_some());
            }
        }
    }
    assert!(tied > 0, "some ruler has family or friends to name");
}

#[test]
fn no_number_leaks() {
    let world = start(1, POSTS, 12 * MONTH);
    let campaign = world.campaign().unwrap();
    for town in (0..campaign.town_count()).filter(|&t| campaign.seat(t).is_some()) {
        for post in Post::ALL {
            for one in campaign.candidates(&world, town, post) {
                assert!(!one.said.is_empty());
                assert!(
                    !one.said.chars().any(|c| c.is_ascii_digit()),
                    "{}",
                    one.said
                );
            }
        }
    }
}

#[test]
fn refusals_are_not_recorded() {
    let mut world = start(1, POSTS, 3 * MONTH);
    let town = ruled(&world);
    let campaign = world.campaign().unwrap();
    let ruler = campaign.seat(town).unwrap().ruler;
    let someone = campaign.candidates(&world, town, Post::Fields)[0].person;
    let find = |want: &dyn Fn(usize) -> bool| world.people().map(|(id, _)| id).find(|&id| want(id));
    let child =
        find(&|id| world.person(id).town == town && world.person(id).age(world.month()) < 16)
            .unwrap();
    let stranger =
        find(&|id| world.person(id).town != town && world.person(id).age(world.month()) > 20)
            .unwrap();
    let dead = find(&|id| world.person(id).died.is_some());
    let bytes = replay::encode(&world);
    for person in [
        Some(ruler),
        Some(child),
        Some(stranger),
        dead,
        Some(usize::MAX),
    ]
    .into_iter()
    .flatten()
    {
        assert!(world.name_to_post(town, Post::Fields, person).is_err());
    }
    assert!(world.name_to_post(99, Post::Fields, someone).is_err());
    assert!(
        world.dismiss(town, Post::Fields).is_err(),
        "nobody to dismiss"
    );
    assert_eq!(replay::encode(&world), bytes);
    world.name_to_post(town, Post::Fields, someone).unwrap();
    let bytes = replay::encode(&world);
    assert!(
        world.name_to_post(town, Post::Woods, someone).is_err(),
        "one post each"
    );
    assert!(world.name_to_post(town, Post::Fields, someone).is_err());
    assert_eq!(replay::encode(&world), bytes);
    let hands_only = CampaignOptions {
        posts: false,
        ..POSTS
    };
    let mut plain = start(1, hands_only, 3 * MONTH);
    assert!(plain.name_to_post(town, Post::Fields, someone).is_err());
    assert!(plain.dismiss(town, Post::Fields).is_err());
}

#[test]
fn names_replay_to_the_same_world() {
    let mut world = start(1, POSTS, 3 * MONTH);
    // A save knows nothing of quiet: rulers act in both.
    world = replay::restore(&replay::encode(&world)).unwrap();
    let town = ruled(&world);
    for post in Post::ALL {
        let person = world.campaign().unwrap().candidates(&world, town, post)[0].person;
        world.name_to_post(town, post, person).unwrap();
        live(&mut world, 10);
    }
    world.dismiss(town, Post::Sea).unwrap();
    live(&mut world, 2 * MONTH);
    let (loaded, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), loaded.campaign().unwrap());
    assert!(a.events().eq(b.events()));
    for post in Post::ALL {
        assert_eq!(a.holder(town, post), b.holder(town, post));
        assert_eq!(
            a.candidates(&world, town, post),
            b.candidates(&loaded, town, post)
        );
    }
}
