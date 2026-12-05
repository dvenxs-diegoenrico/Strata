use std::time::Instant;
use strata_sim::demo_world::{Decree, World, END_MONTH};

#[test]
fn same_seed_and_decrees_reproduce_a_full_game() {
    let play = || {
        let mut world = World::new(42, 1_100);
        for month in 0..END_MONTH {
            if month % 36 == 0 && !world.finished() {
                world.decree(1, Decree::Bless).unwrap();
            }
            world.advance();
            assert_eq!(
                world.population(),
                world
                    .towns()
                    .iter()
                    .map(|town| town.population as usize)
                    .sum::<usize>()
            );
        }
        assert_eq!(world.month(), END_MONTH);
        assert!(world.population() >= 500);
        assert!(world.generation() > 1);
        assert_eq!(
            1_100 + world.births() - world.deaths(),
            world.population() as u32
        );
        world
    };
    let a = play();
    let b = play();
    assert_eq!(a.towns(), b.towns());
    assert_eq!(
        (a.births(), a.deaths(), a.generation()),
        (b.births(), b.deaths(), b.generation())
    );
    assert_eq!(
        a.entries().collect::<Vec<_>>(),
        b.entries().collect::<Vec<_>>()
    );
}

#[test]
fn stresses_the_population_loop_without_graphics() {
    let mut world = World::new(42, 20_000);
    let start = Instant::now();
    for _ in 0..120 {
        world.advance();
    }
    let elapsed = start.elapsed();
    assert_eq!(world.month(), 120);
    assert!(world.population() > 10_000 && world.births() > 0 && world.deaths() > 0);
    println!(
        "20,000 founders, 120 months: {:.2} ms overall; {:.3} ms/month average; {} alive",
        elapsed.as_secs_f64() * 1000.0,
        elapsed.as_secs_f64() * 1000.0 / 120.0,
        world.population()
    );
}
