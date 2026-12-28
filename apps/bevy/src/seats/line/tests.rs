use std::collections::BTreeSet;

use bevy::prelude::*;
use strata_sim::demo_world::World as Island;
use strata_sim::reports;

use super::super::set::{self, What};
use super::super::tests::island;
use super::super::{view, BY_THE_PANEL, PLACE, SCALE};
use super::{caption, reel, set, Kin, Scene, ABOVE, ACROSS};
use crate::camera::FIELD_OF_VIEW;
use crate::palette::Palette;
use crate::scenery::Home;
use crate::seasons::Season;

/// An island old enough for families of some generations, and the biggest of them.
fn family() -> (Island, usize) {
    let world = island(336 * 45);
    let root = reports::largest_lineage(&world).unwrap();
    (world, root)
}

#[test]
fn the_hill_has_everyone_who_comes_from_the_first() {
    let (world, root) = family();
    let kin = Kin::of(&world, root).unwrap();
    let all: usize = kin.counts.iter().map(|&(all, _)| all).sum();
    assert_eq!(all, reports::descendants(&world, root) + 1);
    assert_eq!(kin.living.len() + kin.dead.len(), all);
    let alive: usize = kin.counts.iter().map(|&(_, alive)| alive).sum();
    assert_eq!(alive, kin.living.len());
    assert!(kin.rows.len() >= 3, "{:?}", kin.counts);
    assert_eq!(kin.rows[0].len(), 1);
    for (n, row) in kin.rows.iter().enumerate() {
        assert!(!row.is_empty(), "nobody is seen of generation {n}");
        assert!(row.len() <= ACROSS && row.len() <= kin.counts[n].0);
        for (k, spot) in row.iter().enumerate() {
            let Some(parent) = spot.parent else {
                assert_eq!(n, 0);
                continue;
            };
            let up = kin.rows[n - 1][parent].id;
            let parents = world.person(spot.id).parents.unwrap();
            assert!(parents.contains(&up), "{} is no child of {up}", spot.id);
            // In the order of their parents: no path crosses another.
            assert!(k == 0 || row[k - 1].parent.unwrap() <= parent);
        }
    }
}

#[test]
fn whoever_is_followed_is_always_on_the_hill() {
    let (mut world, root) = family();
    let last = Kin::of(&world, root).unwrap().living.last().copied();
    let id = last.unwrap();
    strata_panels::Command::Follow(id).run(&mut world).unwrap();
    let kin = Kin::of(&world, root).unwrap();
    assert_eq!(kin.own, Some(id));
    assert!(kin.rows.iter().flatten().any(|spot| spot.id == id));
}

#[test]
fn every_scene_of_a_family_shows_its_living_once() {
    let (world, root) = family();
    let mut seen = BTreeSet::new();
    let founders = (0..world.people().len()).step_by(41).chain([root]);
    for id in founders {
        let kin = Kin::of(&world, id).unwrap();
        let scenes = reel(&kin);
        assert_eq!(scenes[0], Scene::Slope);
        for scene in scenes {
            seen.insert(scene);
            for row in 0..kin.rows.len() {
                let set = set(&kin, scene, row);
                assert!(!caption(&kin, scene, row).is_empty());
                let mut here: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
                let count = here.len();
                assert!(here.iter().all(|&id| kin.alive(id)), "{scene:?}");
                here.sort_unstable();
                here.dedup();
                assert_eq!(here.len(), count, "{scene:?} shows someone twice");
                if matches!(
                    scene,
                    Scene::Slope | Scene::Portrait | Scene::Homes | Scene::Trades
                ) {
                    assert!(here.iter().all(|id| kin.living.contains(id)), "{scene:?}");
                }
            }
        }
    }
    for scene in Scene::ALL {
        assert_eq!(Scene::from_key(scene.key()), Some(scene));
        assert!(crate::seats::life::Scene::from_key(scene.key()).is_none());
    }
    assert!(seen.len() >= 5, "{seen:?}");
}

#[test]
fn a_family_nobody_is_left_of_has_its_ruin_and_its_graves() {
    let (world, _) = family();
    let index = reports::children_index(&world);
    let gone = world
        .people()
        .find(|&(id, person)| person.died.is_some() && index[id].is_empty())
        .map(|(id, _)| id)
        .expect("someone died without children");
    let kin = Kin::of(&world, gone).unwrap();
    assert!(!reel(&kin).contains(&Scene::Portrait) && !reel(&kin).contains(&Scene::Homes));
    let set = set(&kin, Scene::Slope, 0);
    assert!(set.actors.is_empty());
    let ruin = What::Kit(Home::Ruin.model());
    assert!(set.props.iter().any(|prop| prop.what == ruin));
    assert!(caption(&kin, Scene::Slope, 0).contains("se acabó"));
}

#[test]
fn a_family_is_painted_with_the_palette_in_every_era() {
    let (world, root) = family();
    let palette = Palette::load().unwrap();
    let mut kin = Kin::of(&world, root).unwrap();
    let mut made = BTreeSet::new();
    for look in 0..7 {
        kin.host.look = look;
        for scene in Scene::ALL {
            for prop in set(&kin, scene, 1).props {
                let step = set::moves(&prop.what).then_some(3);
                for season in [Season::Summer, Season::Harvest, Season::Winter] {
                    if made.insert(set::name(&prop.what, season, step)) {
                        let mesh = set::shape(&prop.what, season, step, &palette);
                        assert!(!mesh.positions.is_empty(), "{:?} is empty", prop.what);
                        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
                        let missing = set::missing(&prop.what, season, &palette);
                        assert!(missing.is_empty(), "{:?}: {missing:?}", prop.what);
                    }
                }
            }
        }
    }
}

#[test]
fn a_family_fits_beside_the_panel() {
    let (world, root) = family();
    let kin = Kin::of(&world, root).unwrap();
    let lens = (FIELD_OF_VIEW / 2.0).tan();
    for window in [Vec2::new(1280.0, 864.0), Vec2::new(1920.0, 1080.0)] {
        for scene in reel(&kin) {
            for row in 0..kin.rows.len() {
                let set = set(&kin, scene, row);
                let orbit = view(&set.eye, window, Vec2::ONE, &BY_THE_PANEL);
                let into = orbit.transform().to_matrix().inverse();
                // On the hill, those of the generation it is about: the rest come and go.
                let near = |at: [f32; 3]| (at[1] - set.eye.at[1] + ABOVE).abs() < 0.03;
                for actor in &set.actors {
                    if scene == Scene::Slope && !near(actor.at) {
                        continue;
                    }
                    let body = PLACE + (Vec3::from_array(actor.at) + Vec3::Y * 0.035) * SCALE;
                    let there = into.transform_point3(body);
                    let across = there.x / -there.z / lens / (window.x / window.y);
                    let up = there.y / -there.z / lens;
                    let edge = 1.0 - 2.0 * 448.0 / window.x;
                    let seen = across > -1.0 && across < edge && up.abs() < 1.0;
                    assert!(seen, "{scene:?} {window}: {across:.2} {up:.2}");
                }
            }
        }
    }
}

#[test]
fn a_lamp_warms_the_night_in_every_era() {
    let (world, root) = family();
    let mut kin = Kin::of(&world, root).unwrap();
    for look in 0..7 {
        kin.host.look = look;
        for scene in [Scene::Slope, Scene::Portrait, Scene::Homes, Scene::Trades] {
            assert!(
                set(&kin, scene, 1).lamp().w > 0.0,
                "{scene:?} in look {look}"
            );
        }
    }
    // It hangs over whichever step of the hill it stands on.
    let high = |row| set(&kin, Scene::Slope, row).lamp().y;
    let steps = (kin.rows.len() - 1) as f32;
    let climbed = high(0) - high(kin.rows.len() - 1);
    assert!((climbed - steps * super::RISE * SCALE).abs() < 1e-3);
}
