use bevy::prelude::*;
use strata_sim::campaign::Activity;
use strata_sim::demo_world::World as Island;

use super::life::{self, Scene, Seen};
use super::set::{self, Gesture, Set, What};
use super::{opening, view, Act, Stage, BY_THE_PANEL, PLACE, SCALE};
use crate::camera::FIELD_OF_VIEW;
use crate::kit::figures::Trade;
use crate::palette::Palette;
use crate::seasons::Season;
use crate::sim::{first_adult, Sim};

pub(super) fn island(days: u32) -> Island {
    let mut sim = Sim::new(42);
    sim.skip_days(days);
    sim.world().clone()
}

/// People of the island with something to tell: every so many of them, alive or not.
fn some(world: &Island, step: usize) -> impl Iterator<Item = Seen<'_>> {
    (0..world.people().len())
        .step_by(step)
        .filter_map(|id| Seen::of(world, id))
}

fn people(set: &Set) -> Vec<usize> {
    set.actors.iter().map(|actor| actor.id).collect()
}

#[test]
fn everything_a_day_can_be_spent_on_has_its_scene() {
    let activities = [
        Activity::Work,
        Activity::Thrift,
        Activity::Rest,
        Activity::Loaf,
        Activity::Socialize,
        Activity::Help,
        Activity::Spend,
        Activity::Pray,
        Activity::Study,
        Activity::Quarrel,
        Activity::Play,
        Activity::Learn,
        Activity::Chore,
    ];
    let trades = Trade::ALL;
    let mut seen = std::collections::BTreeSet::new();
    for activity in activities {
        for trade in trades {
            seen.insert(Scene::of_activity(activity, trade));
        }
    }
    // The rest are turns of a life, which come by themselves.
    let turns = [
        Scene::Farewell,
        Scene::Mourning,
        Scene::Wedding,
        Scene::Birth,
        Scene::Sickbed,
        Scene::Home,
        // And what the town's workshops and the home's bread are about.
        Scene::Miller,
        Scene::Baker,
        Scene::Brewer,
        Scene::Bread,
        // And what it owes or has put by.
        Scene::Accounts,
    ];
    for scene in Scene::ALL {
        assert_ne!(seen.contains(&scene), turns.contains(&scene), "{scene:?}");
        assert_eq!(Scene::from_key(scene.key()), Some(scene));
    }
}

#[test]
fn a_life_always_has_something_to_show_and_its_person_is_there() {
    let world = island(500);
    let mut dead = 0;
    for seen in some(&world, 7) {
        let reel = life::reel(&seen);
        assert!(!reel.is_empty());
        if seen.life.death.is_some() {
            assert_eq!(reel, [Scene::Farewell]);
            dead += 1;
        } else {
            assert_eq!(reel.last(), Some(&Scene::Home));
        }
        for scene in reel {
            let set = life::set(&seen, scene);
            let here = people(&set);
            let alone = here.iter().all(|&id| seen.alive(id));
            assert!(alone, "{scene:?} shows someone who has died");
            // The one gone is under the cross, and a child too young to sit is in the cradle.
            let shown = seen.life.death.is_none() && seen.age(seen.id) >= 3;
            assert!(here.contains(&seen.id) || !shown, "{scene:?}");
            let mut once = here.clone();
            once.sort_unstable();
            once.dedup();
            assert_eq!(once.len(), here.len(), "{scene:?} shows someone twice");
        }
    }
    assert!(dead > 0, "nobody has died in these days");
}

#[test]
fn nobody_is_twice_in_any_scene_nor_away_from_the_eye() {
    let world = island(300);
    for seen in some(&world, 97) {
        for scene in Scene::ALL {
            let set = life::set(&seen, scene);
            let mut here = people(&set);
            here.sort_unstable();
            let count = here.len();
            here.dedup();
            assert_eq!(here.len(), count, "{scene:?} of {}", seen.id);
            assert!(!life::caption(&seen, scene).is_empty());
        }
    }
}

#[test]
fn the_table_tells_hunger_and_the_chest_tells_the_coin() {
    let world = island(300);
    let mut foods = std::collections::BTreeSet::new();
    let mut chests = std::collections::BTreeSet::new();
    for seen in some(&world, 1).filter(|seen| seen.life.death.is_none()) {
        foods.insert(seen.food());
        chests.insert(seen.chest());
        if seen.hungry() {
            assert_eq!(seen.food(), 0);
            let set = life::set(&seen, Scene::Home);
            let me = set.actors.iter().find(|actor| actor.id == seen.id);
            assert!(me.is_none_or(|me| me.gesture == Gesture::SitHungry || me.at[0] > 0.13));
        }
        let coins = seen
            .campaign
            .household(seen.life.household)
            .map_or(0, |home| home.coins);
        if coins == 0 {
            assert_eq!(seen.chest(), 0);
        }
    }
    assert!(
        foods.len() >= 2 && chests.len() >= 2,
        "{foods:?} {chests:?}"
    );
}

#[test]
fn whoever_lives_at_home_sits_at_its_table() {
    let world = island(300);
    let seen = some(&world, 1)
        .filter(|seen| seen.life.death.is_none())
        .find(|seen| (3..=5).contains(&seen.household().len()))
        .expect("a family lives on the island");
    let set = life::set(&seen, Scene::Home);
    let here = people(&set);
    for id in seen.household() {
        assert_eq!(here.contains(&id), seen.age(id) >= 2);
    }
}

#[test]
fn every_scene_is_painted_with_the_palette_in_every_era() {
    let world = island(300);
    let palette = Palette::load().unwrap();
    let id = first_adult(&world).unwrap();
    let mut seen = Seen::of(&world, id).unwrap();
    let mut made = std::collections::BTreeSet::new();
    for look in 0..7 {
        seen.look = look;
        for scene in Scene::ALL {
            for prop in life::set(&seen, scene).props {
                let step = set::moves(&prop.what).then_some(3);
                for season in [Season::Summer, Season::Winter] {
                    if made.insert(set::name(&prop.what, season, step)) {
                        let mesh = set::shape(&prop.what, season, step, &palette);
                        assert!(!mesh.positions.is_empty(), "{:?} is empty", prop.what);
                        let whole = mesh.positions.iter().flatten().all(|v| v.is_finite());
                        assert!(whole, "{:?} is broken", prop.what);
                        assert!(
                            set::missing(&prop.what, season, &palette).is_empty(),
                            "{:?} asks for colors that are not there",
                            prop.what
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn a_scene_fits_beside_the_panel() {
    let world = island(300);
    let id = first_adult(&world).unwrap();
    let seen = Seen::of(&world, id).unwrap();
    let lens = (FIELD_OF_VIEW / 2.0).tan();
    for window in [Vec2::new(1280.0, 864.0), Vec2::new(1920.0, 1080.0)] {
        for scene in Scene::ALL {
            let set = life::set(&seen, scene);
            let orbit = view(&set.eye, window, Vec2::ONE, &BY_THE_PANEL);
            let eye = orbit.transform();
            let into = eye.to_matrix().inverse();
            for actor in &set.actors {
                for seconds in [0.0, 2.0, 5.0] {
                    let (at, _) = actor.place(seconds);
                    // The middle of the body.
                    let body = PLACE + (Vec3::from_array(at) + Vec3::Y * 0.035) * SCALE;
                    let there = into.transform_point3(body);
                    let across = there.x / -there.z / lens / (window.x / window.y);
                    let up = there.y / -there.z / lens;
                    let edge = 1.0 - 2.0 * 448.0 / window.x;
                    let seen = across > -1.0 && across < edge && up.abs() < 1.0;
                    let who = actor.id;
                    assert!(seen, "{scene:?} {window}: {who} at {across:.2} {up:.2}");
                }
            }
        }
    }
}

/// Every calling at work, in every era: whoever works is there once, everything is in the kit
/// and in the palette, and nobody is under the panel.
#[test]
fn every_calling_is_seen_at_its_own_work() {
    let world = island(300);
    let palette = Palette::load().unwrap();
    let id = first_adult(&world).unwrap();
    let mut seen = Seen::of(&world, id).unwrap();
    let mut sets = std::collections::BTreeSet::new();
    for look in 0..7 {
        seen.look = look;
        for trade in Trade::ALL.into_iter().filter(|trade| trade.is_calling()) {
            let set = life::callings::scene(&seen, trade);
            let mut here = people(&set);
            assert!(here.contains(&id), "{trade:?}");
            let shown = here.len();
            here.sort_unstable();
            here.dedup();
            assert_eq!(here.len(), shown, "{trade:?} shows someone twice");
            all_in_sight(&set, &format!("{trade:?} in look {look}"));
            let mut names = String::new();
            for prop in &set.props {
                if let What::Kit(name) = prop.what {
                    assert!(crate::kit::find(name).is_some(), "{trade:?}: {name}");
                    names.push_str(name);
                }
                let lost = set::missing(&prop.what, Season::Summer, &palette);
                assert!(lost.is_empty(), "{trade:?}: {lost:?}");
            }
            let eyes = set.actors.iter().map(|actor| actor.gesture);
            names.push_str(&format!("{:?}", eyes.collect::<Vec<_>>()));
            assert!(sets.insert((look, names)), "{trade:?} looks like another");
        }
    }
}

fn acts(scenes: &[Scene]) -> Vec<Act> {
    scenes.iter().copied().map(Act::Life).collect()
}

#[test]
fn the_stage_changes_scene_by_itself_unless_one_is_chosen() {
    let mut stage = Stage::default();
    let days = acts(&[Scene::Field, Scene::Home]);
    stage.direct(days.clone(), 0.1);
    assert_eq!(stage.scene(), Some(Scene::Field.into()));
    stage.direct(days.clone(), super::TURN + 0.1);
    assert_eq!(stage.scene(), Some(Scene::Home.into()));
    stage.choose(Scene::Home);
    stage.direct(days, super::TURN * 3.0);
    assert_eq!(stage.scene(), Some(Scene::Home.into()), "it was chosen");
    // Something happens: a chosen scene stays, and one left to itself gives way.
    let news = acts(&[Scene::Birth, Scene::Field, Scene::Home]);
    stage.direct(news.clone(), 0.1);
    assert_eq!(stage.scene(), Some(Scene::Home.into()));
    let mut stage = Stage::default();
    stage.direct(acts(&[Scene::Field, Scene::Home]), 0.1);
    stage.direct(news, 0.1);
    assert_eq!(stage.scene(), Some(Scene::Birth.into()));
    // Its days are over: back to what the life is about now.
    stage.direct(acts(&[Scene::Stroll, Scene::Home]), 0.1);
    assert_eq!(stage.scene(), Some(Scene::Stroll.into()));
}

#[test]
fn grass_and_sand_never_rise_over_the_scene() {
    use super::ground::{Ground, LEVEL};
    for ground in [
        Ground::Yard,
        Ground::Plaza,
        Ground::Field,
        Ground::Shore,
        Ground::Meadow,
    ] {
        for k in 0..40 {
            let a = k as f32 * 0.157;
            let (x, z) = (LEVEL * 0.55 * a.sin(), LEVEL * 0.55 * a.cos());
            if ground != Ground::Shore || z < 0.05 {
                assert!(ground.height(x, z).abs() < 0.004, "{ground:?} {x} {z}");
            }
        }
    }
}

#[test]
fn everything_named_in_a_scene_is_in_the_kit() {
    let world = island(300);
    let id = first_adult(&world).unwrap();
    let mut seen = Seen::of(&world, id).unwrap();
    for look in 0..7 {
        seen.look = look;
        for scene in Scene::ALL {
            for prop in life::set(&seen, scene).props {
                if let What::Kit(name) = prop.what {
                    assert!(crate::kit::find(name).is_some(), "{scene:?}: {name}");
                }
            }
        }
    }
}

/// Asserts that everyone in a set stands clear of the panel, that every name can be read and
/// that no name is over another.
pub(super) fn all_in_sight(set: &Set, what: &str) {
    let window = Vec2::new(1280.0, 720.0);
    let orbit = view(&set.eye, window, Vec2::splat(100.0), &BY_THE_PANEL);
    let camera = orbit.transform().compute_affine().inverse();
    let lens = (FIELD_OF_VIEW / 2.0).tan();
    let spot = |at: [f32; 3]| {
        let point = camera.transform_point3(PLACE + Vec3::from_array(at) * SCALE);
        let deep = -point.z;
        assert!(deep > 0.0, "{what} is behind the eye");
        let half = window.y / 2.0 / (deep * lens);
        Vec2::new(
            window.x / 2.0 + point.x * half,
            window.y / 2.0 - point.y * half,
        )
    };
    for actor in &set.actors {
        for seconds in [0.0, 2.0, 5.0] {
            let (at, _) = actor.place(seconds);
            let head = spot([at[0], at[1] + 0.075 * actor.who.size, at[2]]);
            assert!(
                head.x > 0.0 && head.x < window.x - 440.0 && head.y > 0.0,
                "{what}: {at:?} at {head}"
            );
        }
    }
    let names: Vec<(Vec2, &str)> = set
        .names
        .iter()
        .map(|(at, words)| (spot(*at), &words[..]))
        .collect();
    for (n, (at, words)) in names.iter().enumerate() {
        assert!(
            at.x > 30.0 && at.x < window.x - 466.0 && at.y < window.y - 80.0,
            "{what}: {words:?} at {at}"
        );
        // What a line of the label takes up, at 14 pixels or so.
        let wide = |words: &str| {
            let longest = words.lines().map(|line| line.chars().count()).max();
            // Longer ones fold (`tags`).
            (longest.unwrap_or(0) as f32 * 7.2).min(160.0)
        };
        for (other, more) in &names[..n] {
            let apart = (at.x - other.x).abs() > (wide(words) + wide(more)) / 2.0
                || (at.y - other.y).abs() > 34.0;
            assert!(apart, "{what}: {words:?} over {more:?}");
        }
    }
}

/// Asserts that everything in a set is in the kit and drawn with colors of the palette.
pub(super) fn all_drawn(set: &Set, what: &str, palette: &Palette) {
    for prop in &set.props {
        if let What::Kit(id) | What::Raised(id, _) | What::Struck(id, _) = prop.what {
            assert!(crate::kit::find(id).is_some(), "{what}: no model {id}");
        }
        let missing = set::missing(&prop.what, Season::Summer, palette);
        assert!(missing.is_empty(), "{what}: {missing:?}");
    }
}

#[test]
fn a_scene_opens_like_a_pop_up_book_and_then_stays_as_it_is() {
    for n in [0, 1, 5, 40] {
        assert!(
            opening(0.0, n) < 0.05,
            "{n} is there before the scene opens"
        );
        let most = (0..60)
            .map(|k| opening(k as f32 / 60.0, n))
            .fold(0.0, f32::max);
        assert!((1.02..1.25).contains(&most), "{n} springs to {most}");
        assert_eq!(opening(1.0, n), 1.0);
    }
    // One after another.
    assert!(opening(0.2, 0) > opening(0.2, 4));
}

#[test]
fn only_what_turns_with_the_year_is_drawn_again_each_season() {
    let world = island(300);
    let palette = Palette::load().unwrap();
    let seen = Seen::of(&world, first_adult(&world).unwrap()).unwrap();
    let mut told = std::collections::BTreeSet::new();
    for scene in Scene::ALL {
        for prop in life::set(&seen, scene).props {
            if !told.insert(format!("{:?}", prop.what)) {
                continue;
            }
            let drawn = |season| {
                let mesh = set::shape(&prop.what, season, None, &palette);
                (mesh.positions, mesh.colors)
            };
            let summer = drawn(Season::Summer);
            let same = [Season::Spring, Season::Harvest, Season::Winter]
                .into_iter()
                .all(|season| drawn(season) == summer);
            assert_ne!(set::turns(&prop.what), same, "{:?}", prop.what);
            let names = [Season::Summer, Season::Winter].map(|s| set::name(&prop.what, s, None));
            assert_eq!(names[0] == names[1], same, "{:?}", prop.what);
        }
    }
}

#[test]
fn what_stays_in_a_scene_keeps_its_drawing() {
    let world = island(300);
    let seen = Seen::of(&world, first_adult(&world).unwrap()).unwrap();
    let old = life::set(&seen, Scene::Home);
    let count = old.props.len() + old.actors.len();
    let last: Vec<Option<usize>> = (0..count).map(Some).collect();
    assert_eq!(set::carried(&old, &last, &old), last);
    // Someone comes, and a thing goes: everything else is as it was.
    let mut new = old.clone();
    new.props.remove(2);
    let mut guest = new.actors[0];
    guest.id = usize::MAX;
    new.actors.insert(0, guest);
    let kept = set::carried(&old, &last, &new);
    assert_eq!(kept.len(), count);
    let props = new.props.len();
    assert_eq!(kept.iter().filter(|slot| slot.is_none()).count(), 1);
    assert_eq!(kept[props], None);
    assert_eq!(kept[props + 1], Some(old.props.len()));
    // Drawings that were never made are not invented.
    assert!(set::carried(&old, &[] as &[Option<usize>], &new)
        .iter()
        .all(Option::is_none));
}
