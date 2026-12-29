//! What the page of the year offers, and to whom.
use super::*;

#[test]
fn free_days_shrink_with_small_children() {
    for (children, days) in [(0, 18 * 7), (2, 12 * 7)] {
        let mut world = game(3, 0, ON);
        let id = birthday(&mut world, |world, id| {
            (30..50).contains(&age(world, id)) && small_children(world, id) == children
        });
        let page = world.year_page(id).unwrap();
        assert_eq!(
            (page.free_days, page.left_days),
            (days, days),
            "{children} children"
        );
        assert_eq!((page.age, page.begun), (age(&world, id), false));
    }
}

#[test]
fn a_page_offers_only_what_that_age_can_do() {
    for (years, there, absent) in [(30, "Estudiar", "Jugar"), (8, "Jugar", "Estudiar")] {
        let mut world = game(3, 0, ON);
        let id = birthday(&mut world, |world, id| age(world, id) == years);
        let labels = labels(&world, id);
        assert!(labels.contains(&there), "{years}: {labels:?}");
        assert!(!labels.contains(&absent), "{years}: {labels:?}");
    }
}

#[test]
fn nobody_else_gets_a_page() {
    let mut world = game(3, 0, ON);
    let id = birthday(&mut world, |world, id| age(world, id) == 30);
    let other = world.villager(0, Some(id)).unwrap();
    assert!(world.year_page(id).is_some());
    assert!(world.year_page(other).is_none());
    assert!(world.year_page(usize::MAX).is_none());

    let without = CampaignOptions {
        choices: false,
        ..CampaignOptions::GAME
    };
    let mut plain = game(3, 0, without);
    plain.follow(id).unwrap();
    assert!(plain.year_page(id).is_none(), "the layer is off");
}

#[test]
fn the_page_never_offers_more_than_the_home_can_pay() {
    let mut world = game(3, 0, ON);
    for poor in [false, true] {
        let id = birthday(&mut world, |world, id| {
            age(world, id) >= 18 && (coins(world, id) <= 100) == poor
        });
        let page = world.year_page(id).unwrap();
        for label in ["Echar una mano", "Darse un gusto"] {
            let option = page.options.iter().find(|option| option.label == label);
            let reason = poor.then_some("En casa no alcanza el dinero.");
            let rich = coins(&world, id) > 150;
            if poor || rich {
                assert_eq!(option.unwrap().blocked, reason, "{label}");
            }
        }
    }
}

#[test]
fn every_leaning_names_a_real_activity() {
    let mut world = game(3, 0, ON);
    let mut seen = std::collections::BTreeMap::new();
    for years in [8, 15, 35] {
        let id = birthday(&mut world, |world, id| age(world, id) == years);
        for option in world.year_page(id).unwrap().options {
            assert_eq!(option.days % 7, 0);
            assert!(option.days > 0 && !option.gives.is_empty());
            seen.insert(option.index, option.label);
        }
    }
    // One leaning for each of the thirteen things a resident can do with a week.
    assert_eq!(
        seen.keys().copied().collect::<Vec<_>>(),
        (0..13).collect::<Vec<_>>()
    );
}
