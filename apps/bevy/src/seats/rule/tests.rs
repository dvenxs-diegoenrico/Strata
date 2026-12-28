use std::collections::BTreeSet;

use bevy::prelude::*;
use strata_sim::campaign::GROUPS;
use strata_sim::demo_world::World as Island;

use super::super::furniture::{Thing, PILE};
use super::super::set::{self, What};
use super::super::tests::island;
use super::super::{view, Act, BY_THE_PANEL, PLACE, SCALE};
use super::{caption, reel, set, Reign, Scene};
use crate::camera::FIELD_OF_VIEW;
use crate::palette::Palette;
use crate::seasons::Season;

fn towns(world: &Island) -> impl Iterator<Item = Reign<'_>> {
    (0..world.town_count()).filter_map(|town| Reign::of(world, town))
}

/// The town at a few moments of its history.
fn moments() -> Vec<Island> {
    [30, 336 * 12, 336 * 38 + 100].map(island).into()
}

fn sacks(set: &set::Set) -> usize {
    let piles = set.props.iter().filter_map(|prop| match prop.what {
        What::Thing(Thing::Sacks(count), _) => Some(usize::from(count)),
        _ => None,
    });
    piles.sum()
}

#[test]
fn each_scene_has_a_name_of_its_own() {
    let mut keys = BTreeSet::new();
    let mut titles = BTreeSet::new();
    for scene in Scene::ALL {
        assert!(keys.insert(scene.key()) && titles.insert(scene.title()));
        // No scene of a life or a family answers to the same name.
        assert_eq!(Act::from_key(scene.key()), Some(Act::Rule(scene)));
    }
}

#[test]
fn the_hall_is_always_there_and_what_presses_comes_first() {
    for world in moments() {
        for reign in towns(&world) {
            let reel = reel(&reign);
            if reign.living.is_empty() {
                assert_eq!(reel, [Scene::Empty]);
                continue;
            }
            assert!(reel.contains(&Scene::Hall));
            assert!(!reel.contains(&Scene::Empty));
            let calm = reel.iter().position(|scene| !scene.presses()).unwrap();
            assert!(reel[calm..].iter().all(|scene| !scene.presses()));
            let campaign = reign.campaign;
            assert_eq!(
                reel.contains(&Scene::Rising),
                campaign.rebellion(reign.town).is_some()
            );
            assert_eq!(
                reel.contains(&Scene::Sickness),
                campaign.epidemic_watch(reign.town).is_some()
            );
        }
    }
}

#[test]
fn whoever_is_in_a_scene_lives_and_is_there_once() {
    for world in moments() {
        for reign in towns(&world) {
            for scene in reel(&reign) {
                let set = set(&reign, scene);
                let ids: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
                let once: BTreeSet<usize> = ids.iter().copied().collect();
                assert_eq!(once.len(), ids.len(), "{scene:?} has someone twice");
                for actor in &set.actors {
                    let person = world.person(actor.id);
                    assert!(person.died.is_none(), "{scene:?} has a dead person");
                    if scene != Scene::Towns {
                        assert_eq!(person.town, reign.town, "{scene:?}");
                        // Only who rules wears the signs of it.
                        assert_eq!(actor.who.rules, Some(actor.id) == reign.ruler);
                    }
                }
                for prop in &set.props {
                    if let What::Kit(id) | What::Raised(id, _) = prop.what {
                        assert!(crate::kit::find(id).is_some(), "{scene:?}: no model {id}");
                    }
                }
                let text = caption(&reign, scene);
                assert!(!text.trim().is_empty(), "{scene:?} says nothing");
                assert!(text.chars().count() < 260, "{scene:?}: {text}");
            }
        }
    }
}

#[test]
fn the_hall_shows_the_chair_the_laws_the_chest_and_the_groups() {
    for world in moments() {
        for reign in towns(&world).filter(|reign| !reign.living.is_empty()) {
            let set = set(&reign, Scene::Hall);
            let has = |thing: Thing| {
                let of = |what: &What| matches!(what, What::Thing(other, _) if *other == thing);
                set.props.iter().any(|prop| of(&prop.what))
            };
            assert!(has(Thing::Throne(reign.firm())));
            assert!(has(Thing::Laws(reign.seat.laws)));
            assert!(has(Thing::Chest(reign.chest())));
            assert_eq!(
                set.actors.iter().any(|actor| actor.who.rules),
                reign.ruler.is_some()
            );
            for (group, name) in GROUPS.iter().enumerate() {
                let told = set.names.iter().any(|(_, words)| words.starts_with(name));
                assert_eq!(told, !reign.groups[group].is_empty(), "{name}");
            }
        }
    }
}

#[test]
fn the_chair_shakes_as_the_ruler_loses_the_town() {
    let world = island(30);
    let mut reign = towns(&world).next().unwrap();
    let mut last = 3;
    for legitimacy in [1_000, 751, 750, 401, 400, 200, 199, 0] {
        reign.seat.legitimacy = legitimacy;
        assert!(reign.firm() <= last);
        last = reign.firm();
    }
    assert_eq!(last, 0);
}

#[test]
fn the_granary_has_as_many_sacks_as_its_grain_lasts() {
    for world in moments() {
        for reign in towns(&world).filter(|reign| !reign.living.is_empty()) {
            let Some(days) = reign.grain_days() else {
                continue;
            };
            let set = set(&reign, Scene::Granary);
            let least = (days / 10).min(u64::from(PILE)) as usize;
            assert!(sacks(&set) >= least, "{days} days in {} sacks", sacks(&set));
            assert!(sacks(&set) <= days as usize / 10 + 2);
        }
    }
}

#[test]
fn everyone_and_their_names_are_before_the_eye() {
    let window = Vec2::new(1280.0, 720.0);
    let world = island(336 * 12);
    for reign in towns(&world) {
        for scene in Scene::ALL {
            let set = set(&reign, scene);
            let orbit = view(&set.eye, window, Vec2::splat(100.0), &BY_THE_PANEL);
            let camera = orbit.transform().compute_affine().inverse();
            let lens = (FIELD_OF_VIEW / 2.0).tan();
            let spot = |at: [f32; 3]| {
                let point = camera.transform_point3(PLACE + Vec3::from_array(at) * SCALE);
                let deep = -point.z;
                assert!(deep > 0.0, "{scene:?} is behind the eye");
                let half = window.y / 2.0 / (deep * lens);
                Vec2::new(
                    window.x / 2.0 + point.x * half,
                    window.y / 2.0 - point.y * half,
                )
            };
            for actor in &set.actors {
                let head = spot([
                    actor.at[0],
                    actor.at[1] + 0.075 * actor.who.size,
                    actor.at[2],
                ]);
                assert!(
                    head.x > 0.0 && head.x < window.x - 440.0 && head.y > 0.0,
                    "{scene:?}: {:?} at {head}",
                    actor.at
                );
            }
            for (at, words) in &set.names {
                let at = spot(*at);
                assert!(
                    at.x > 30.0 && at.x < window.x - 466.0 && at.y < window.y - 100.0,
                    "{scene:?}: {words:?} at {at}"
                );
            }
        }
    }
}

#[test]
fn what_a_ruler_has_is_drawn_with_colors_of_the_palette() {
    let palette = Palette::load().unwrap();
    let mut things = vec![
        Thing::Map,
        Thing::Peak,
        Thing::Sacks(PILE),
        Thing::Books(9),
        Thing::Tide,
    ];
    things.extend((0..=3).map(Thing::Throne));
    things.extend([[0; 4], [1; 4], [2; 4]].map(Thing::Laws));
    things.extend((0..4).map(|field| Thing::Lore(field, 4)));
    for look in 0..7 {
        for thing in &things {
            let what = What::Thing(*thing, look);
            let missing = set::missing(&what, Season::Summer, &palette);
            assert!(missing.is_empty(), "{what:?} asks for {missing:?}");
            let mesh = set::shape(&what, Season::Summer, None, &palette);
            assert!(!mesh.positions.is_empty());
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.positions.iter().all(|p| p[1] > -0.002),
                "{what:?} sinks"
            );
        }
    }
}
