use std::collections::BTreeSet;

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;

use super::super::set::What;
use super::super::tests::{all_drawn, all_in_sight};
use super::super::Act;
use super::{caption, reel, set, Last, Outcome, Scene};
use crate::palette::Palette;

/// The last day of a classic game, with the followed life handed on as a player would, or with
/// nobody followed.
fn ended(seed: u32, follow: bool) -> World {
    let options = CampaignOptions::GAME;
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    if follow {
        let first = world.villager(0, None).unwrap();
        world.follow(first).unwrap();
    }
    while !world.finished() {
        world.advance_day();
        let Some(id) = world.campaign().unwrap().followed() else {
            continue;
        };
        if !world.alive(id) && !world.finished() {
            if let Some(heir) = world.lineage_candidates(id).first() {
                let heir = heir.id;
                world.follow(heir).unwrap();
            }
        }
    }
    world
}

#[test]
fn the_closing_scenes_have_names_of_their_own() {
    let titles: BTreeSet<&str> = Scene::ALL.iter().map(|scene| scene.title()).collect();
    assert_eq!(titles.len(), Scene::ALL.len());
    for scene in Scene::ALL {
        assert_eq!(Act::from_key(scene.key()), Some(Act::End(scene)));
    }
}

#[test]
fn an_island_ends_grown_steady_shrunk_or_empty() {
    assert_eq!(Outcome::of(1_100, 3_000), Outcome::Grown);
    assert_eq!(Outcome::of(1_100, 1_375), Outcome::Grown);
    assert_eq!(Outcome::of(1_100, 1_374), Outcome::Steady);
    assert_eq!(Outcome::of(1_100, 826), Outcome::Steady);
    assert_eq!(Outcome::of(1_100, 825), Outcome::Shrunk);
    assert_eq!(Outcome::of(1_100, 1), Outcome::Shrunk);
    assert_eq!(Outcome::of(1_100, 0), Outcome::Empty);
}

fn ruins(set: &super::Set) -> usize {
    let ruin = |what: &What| matches!(what, What::Kit("building_ruin"));
    set.props.iter().filter(|prop| ruin(&prop.what)).count()
}

#[test]
fn the_last_day_is_shown_as_the_island_ends() {
    let palette = Palette::load().unwrap();
    let games = [(7, true), (4, false)]
        .map(|(seed, follow)| std::thread::spawn(move || (ended(seed, follow), follow)));
    for game in games {
        let (world, follow) = game.join().unwrap();
        let mut last = Last::of(&world).unwrap();
        let scenes = reel(&last);
        assert_eq!(scenes[0], Scene::Square);
        // With nobody followed there is no one of one's own to show.
        assert_eq!(scenes.contains(&Scene::People), follow);
        assert_eq!(last.alive, world.population());
        for &scene in &scenes {
            let what = format!("{scene:?}");
            let set = set(&last, scene).unwrap();
            all_in_sight(&set, &what);
            all_drawn(&set, &what, &palette);
            let ids: BTreeSet<usize> = set.actors.iter().map(|actor| actor.id).collect();
            assert_eq!(ids.len(), set.actors.len(), "{what} has someone twice");
            if scene != Scene::Eras {
                assert!(ids.iter().all(|&id| world.alive(id)), "{what}");
            }
            let text = caption(&last, scene);
            assert!((20..200).contains(&text.chars().count()), "{text}");
        }
        if scenes.contains(&Scene::Eras) {
            let set = set(&last, Scene::Eras).unwrap();
            assert_eq!(set.names.len(), last.eras.len());
        }
        // The same town under the other endings.
        let mut fallen = Vec::new();
        for outcome in [
            Outcome::Grown,
            Outcome::Steady,
            Outcome::Shrunk,
            Outcome::Empty,
        ] {
            last.outcome = outcome;
            let set = set(&last, Scene::Square).unwrap();
            all_in_sight(&set, "Square");
            all_drawn(&set, "Square", &palette);
            fallen.push((set.actors.len(), ruins(&set)));
            assert!(!caption(&last, Scene::Square).is_empty());
        }
        assert!(
            fallen.windows(2).all(|two| two[0].0 > two[1].0),
            "{fallen:?}"
        );
        assert_eq!(fallen[0].1 + fallen[1].1, 0);
        assert!(0 < fallen[2].1 && fallen[2].1 < fallen[3].1);
        // Every number of lives and eras a game can end with.
        let (lives, all) = (last.lives.clone(), last.eras.clone());
        for count in 1..=lives.len() {
            last.lives = lives[..count].to_vec();
            all_in_sight(&set(&last, Scene::People).unwrap(), "People");
        }
        for count in 1..=7 {
            last.eras = (0..count).map(|era| (era as u32 * 400, era)).collect();
            let set = set(&last, Scene::Eras).unwrap();
            assert_eq!(set.names.len(), count);
            all_in_sight(&set, "Eras");
            all_drawn(&set, "Eras", &palette);
        }
        last.eras = all;
    }
}
