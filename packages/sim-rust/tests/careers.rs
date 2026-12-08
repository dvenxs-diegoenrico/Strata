use strata_sim::campaign::{track_count, Difficulty, EventKind, RANKS};
use strata_sim::demo_world::World;
use strata_sim::replay;

fn run(seed: u32, years: u32) -> World {
    let mut world = World::new_campaign_with_careers(seed, 1_100, Difficulty::Gentle);
    for _ in 0..years * 336 {
        world.advance_day();
    }
    world
}

#[test]
fn ranks_form_a_pyramid_across_seeds() {
    let mut total = vec![[0u32; RANKS]; track_count()];
    for seed in 1..=8 {
        let world = run(seed, 20);
        for (track, counts) in world
            .campaign()
            .unwrap()
            .rank_histogram()
            .iter()
            .enumerate()
        {
            for rank in 0..RANKS {
                total[track][rank] += counts[rank];
            }
        }
    }
    for (track, counts) in total.iter().enumerate() {
        println!("track {track}: {counts:?}");
        assert!(
            counts[0] > counts[1] && counts[1] > counts[2] && counts[2] > counts[3],
            "track {track} is not a pyramid at the base: {counts:?}"
        );
        assert!(
            counts[3] >= counts[4] && counts[4] >= counts[5],
            "track {track} widens at the top: {counts:?}"
        );
        assert!(
            counts[0] * 100 / counts.iter().sum::<u32>() < 75,
            "too many stay at rank 1"
        );
    }
    let all: Vec<u32> = (0..RANKS)
        .map(|rank| total.iter().map(|t| t[rank]).sum())
        .collect();
    assert!(
        all.windows(2).all(|pair| pair[0] > pair[1]),
        "overall {all:?}"
    );
    assert!(all[RANKS - 1] > 0, "nobody reaches the top rank");
}

#[test]
fn careers_never_mint_or_burn_money() {
    let fresh = World::new_campaign_with_careers(42, 1_100, Difficulty::Gentle);
    let start = fresh.campaign().unwrap().total_coins();
    let world = run(42, 5);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn promotions_and_falls_land_in_the_chronicle() {
    let world = run(42, 12);
    let campaign = world.campaign().unwrap();
    let careers: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::Career)
        .collect();
    assert!(careers.iter().any(|event| event.text.contains("ascendió")));
    assert!(careers.iter().any(|event| event.text.contains("se retiró")));
}

#[test]
fn rank_buys_a_larger_share_of_the_wage_pool() {
    let world = run(42, 15);
    let campaign = world.campaign().unwrap();
    let wealth = |senior: bool| {
        let (mut sum, mut count) = (0u64, 0u64);
        for (id, person) in world.people() {
            let Some(job) = campaign.job(id) else {
                continue;
            };
            if person.died.is_some() || (job.rank >= 4) != senior || (job.rank > 1 && !senior) {
                continue;
            }
            let home = campaign
                .household(campaign.life(id).unwrap().household)
                .unwrap();
            sum += home.coins / home.members.len().max(1) as u64;
            count += 1;
        }
        sum / count.max(1)
    };
    assert!(
        wealth(true) > wealth(false),
        "{} vs {}",
        wealth(true),
        wealth(false)
    );
}

#[test]
fn old_games_are_untouched_and_career_games_replay_exactly() {
    let mut plain = World::new_campaign(42, 1_100, Difficulty::Gentle);
    for _ in 0..90 {
        plain.advance_day();
    }
    assert!(!plain.campaign().unwrap().careers_enabled());
    assert!(plain.campaign().unwrap().job(0).is_none());
    let bytes = replay::encode(&plain);
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 4);

    let mut world = World::new_campaign_with_careers(42, 1_100, Difficulty::Gentle);
    for _ in 0..60 {
        world.advance_day();
    }
    let person = world
        .people()
        .find(|&(id, p)| {
            p.died.is_none()
                && world
                    .campaign()
                    .unwrap()
                    .job(id)
                    .is_some_and(|job| job.rank == 1)
        })
        .map(|(id, _)| id)
        .unwrap();
    let track = usize::from(world.campaign().unwrap().job(person).unwrap().track);
    let other = (track + 1) % track_count();
    world.choose_track(person, other).unwrap();
    assert_eq!(
        world.campaign().unwrap().job(person).unwrap().track as usize,
        other
    );
    for _ in 0..400 {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 10);
    let restored = replay::restore(&bytes).unwrap();
    assert_eq!(replay::encode(&restored), bytes);
    assert_eq!(
        restored.campaign().unwrap().rank_histogram(),
        world.campaign().unwrap().rank_histogram()
    );
    assert_eq!(
        restored.campaign().unwrap().job(person),
        world.campaign().unwrap().job(person)
    );
}

#[test]
fn only_the_first_ranks_can_change_ladder() {
    let world = run(42, 15);
    let campaign = world.campaign().unwrap();
    let senior = world
        .people()
        .find(|&(id, p)| p.died.is_none() && campaign.job(id).is_some_and(|job| job.rank >= 3))
        .map(|(id, _)| id)
        .unwrap();
    let mut world = world;
    let track = usize::from(world.campaign().unwrap().job(senior).unwrap().track);
    assert!(world
        .choose_track(senior, (track + 1) % track_count())
        .is_err());
    assert!(world.choose_track(senior, track).is_err());
    assert!(world.choose_track(senior, 99).is_err());
    let mut plain = World::new_campaign(42, 1_100, Difficulty::Gentle);
    assert!(plain.choose_track(0, 0).is_err());
}
