use strata_sim::campaign::Difficulty;
use strata_sim::demo_world::World;
use strata_sim::reports::{demography, descendants, descent_tree, largest_lineage, stats};

fn run() -> World {
    let mut world = World::new_campaign(42, 400, Difficulty::Gentle);
    while world.month() < 12 * 40 && !world.finished() {
        world.advance();
    }
    world
}

#[test]
fn life_table_is_consistent_and_deterministic() {
    let world = run();
    let a = demography(&world);
    assert_eq!(a, demography(&run()));
    assert!(a.bands.windows(2).all(|w| w[1].survivors <= w[0].survivors));
    assert!(a.bands.iter().all(|b| (0.0..=1.0).contains(&b.q)));
    assert!(a.life_expectancy > 10.0 && a.life_expectancy < 100.0);
    let dead = world.people().filter(|(_, p)| p.died.is_some()).count() as u32;
    assert_eq!(a.bands.iter().map(|b| b.deaths).sum::<u32>(), dead);
    assert_eq!(a.deaths_by_cause.iter().sum::<u32>(), dead);
    let (n, age) = a.first_marriage_women.expect("marriages happened");
    assert!(n > 0 && (10.0..45.0).contains(&age), "{age}");
}

#[test]
fn descent_tree_lists_every_descendant_once() {
    let world = run();
    let root = largest_lineage(&world).unwrap();
    let total = descendants(&world, root);
    assert!(total > 0);
    let lines = descent_tree(&world, root, 99);
    assert_eq!(lines.len(), total + 1);
    assert!(lines[0].contains(&format!("L{}", root + 1)));
    assert!(descent_tree(&world, root, 0).len() == 1);
    assert!(descent_tree(&world, usize::MAX, 3).is_empty());
    assert!(world
        .people()
        .filter(|(_, p)| p.parents.is_none())
        .all(|(id, _)| descendants(&world, id) <= total));
}

#[test]
fn stats_history_ends_at_the_living_population() {
    let world = run();
    let s = stats(&world, 10);
    assert_eq!(s.history.last().unwrap().1 as usize, world.population());
    assert_eq!(s.towns.iter().sum::<u32>() as usize, world.population());
    assert_eq!(s.history[0], (0, 400));
}
