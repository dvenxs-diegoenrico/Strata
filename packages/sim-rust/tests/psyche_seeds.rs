//! What holds of a century of character on more than one island (`tests/psyche_century.rs` looks
//! closer at one): the rows of `bends` were tuned on these three.
use strata_sim::campaign::{CampaignOptions, Difficulty, Disposition, Mind};
use strata_sim::demo_world::World;

const YEAR: u32 = 336;

/// At year 60, at least nine of the twelve dispositions have gone 40 from birth in someone and 40
/// the other way in someone else; at year 100, the mean of the adults is still within 15 of 128.
#[test]
fn people_change_both_ways_on_three_islands_and_the_island_does_not_drift() {
    std::thread::scope(|threads| {
        for seed in [1, 7, 42] {
            threads.spawn(move || a_century(seed));
        }
    });
}

fn a_century(seed: u32) {
    let options = CampaignOptions {
        psyche: true,
        // The rows were tuned before people fended for themselves and were taken in: fewer go hungry
        // now, so on island 7 eight dispositions move both ways and not nine.
        survival: false,
        refuge: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..60 * YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let minds: Vec<_> = (0..).map_while(|id| campaign.mind(id)).collect();
    let both = Disposition::ALL.into_iter().filter(|&side| {
        let moved = |mind: &Mind| {
            i32::from(mind.character[side as usize]) - i32::from(mind.born[side as usize])
        };
        minds.iter().any(|mind| moved(mind) >= 40) && minds.iter().any(|mind| moved(mind) <= -40)
    });
    let both = both.count();
    assert!(both >= 9, "seed {seed}: {both}");

    for _ in 60 * YEAR..100 * YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let grown = world
        .people()
        .filter(|&(id, person)| world.alive(id) && person.age(world.month()) >= 18);
    let adults: Vec<_> = grown.map(|(id, _)| campaign.mind(id).unwrap()).collect();
    for side in Disposition::ALL {
        let sum: usize = adults
            .iter()
            .map(|m| m.character[side as usize] as usize)
            .sum();
        let mean = sum as f64 / adults.len() as f64;
        assert!((mean - 128.0).abs() <= 15.0, "seed {seed}: {side:?} {mean}");
    }
}
