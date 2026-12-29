use std::collections::BTreeSet;
use std::sync::OnceLock;

use strata_panels::Kind;
use strata_sim::demo_world::World;

use super::*;
use crate::asked::{live_until, Ask};
use crate::palette::Palette;
use crate::seats::tests::{all_drawn, all_in_sight};
use crate::sim::Sim;
use crate::SEED;

/// A life with friends, lived once for the tests here.
fn known() -> (World, usize) {
    static LIVED: OnceLock<World> = OnceLock::new();
    let world = LIVED.get_or_init(|| {
        let mut sim = Sim::new(SEED);
        assert!(live_until(&mut sim, Ask::People { talked: false }));
        sim.world().clone()
    });
    let id = world.campaign().unwrap().followed().unwrap();
    (world.clone(), id)
}

#[test]
fn every_scene_has_a_name_of_its_own() {
    let mut keys = BTreeSet::new();
    let mut titles = BTreeSet::new();
    for scene in Scene::all() {
        let act = Act::from_key(scene.key());
        assert_eq!(act, Some(Act::Company(scene, 0)), "{}", scene.key());
        assert!(keys.insert(scene.key()) && titles.insert(scene.title()));
    }
}

#[test]
fn whoever_is_known_is_seen_in_each_thing_that_can_be_done() {
    let (world, id) = known();
    let palette = Palette::load().unwrap();
    let mut seen = Seen::of(&world, id).unwrap();
    let people = world.people_known(id);
    assert!(people.len() > 3);
    let mut airs = Vec::new();
    for (n, one) in people.iter().enumerate() {
        airs.push((at_home(&seen, one.id), air(&seen, one.id)));
        let mut looks = BTreeSet::new();
        for scene in Scene::all() {
            let what = format!("{} with {} ({})", scene.key(), one.id, one.bond);
            let set = set(&seen, one.id, scene);
            all_in_sight(&set, &what);
            let ids: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
            let once: BTreeSet<usize> = ids.iter().copied().collect();
            assert_eq!(ids.len(), once.len(), "{what} has someone twice");
            assert!(ids.contains(&id) && ids.contains(&one.id), "{what}");
            assert!(ids.iter().all(|&id| seen.alive(id)), "{what}");
            assert!(looks.insert(format!("{:?}", set)), "{what} is like another");
            let words = caption(&seen, one, scene);
            assert!((15..200).contains(&words.chars().count()), "{words}");
            if n < 2 {
                for look in 0..7 {
                    let own = std::mem::replace(&mut seen.look, look);
                    all_drawn(&super::set(&seen, one.id, scene), &what, &palette);
                    seen.look = own;
                }
            }
        }
    }
    airs.dedup();
    assert!(airs.len() > 1, "everyone is seen the same way: {airs:?}");
}

#[test]
fn the_stage_follows_the_page_and_shows_what_has_just_been_done() {
    let (mut world, id) = known();
    let mut stage = Stage::default();
    let mut library = Library::default();
    let mut view = View::new(Kind::Life, 0);
    let mut step = |stage: &mut Stage, world: &World, view: &View, over: Option<Action>| {
        let seen = Seen::of(world, id).unwrap();
        direct(stage, &seen, Some(view), over, 0.1, &mut library)
    };
    assert!(!step(&mut stage, &world, &view, None), "the page is shut");
    view.draft.people = true;
    let friend = world.people_known(id);
    let friend = friend
        .iter()
        .find(|one| one.acts.contains(&(Deed::Talk, None)))
        .unwrap()
        .id;
    view.draft.person = Some(friend);
    assert!(step(&mut stage, &world, &view, None));
    assert_eq!(stage.scene(), Some(Act::Company(Scene(None), friend)));
    // Nothing that the page says cannot be done now has a button.
    let page = world.people_known(id);
    let one = page.iter().find(|one| one.id == friend).unwrap();
    for act in stage.reel() {
        let Act::Company(Scene(deed), _) = act else {
            panic!("{act:?}")
        };
        assert!(deed.is_none_or(|deed| one.acts.contains(&(deed, None))));
    }
    // The cursor on a deed, and then the deed done.
    let talk = Command::Talk(id, friend, Deed::Talk);
    step(&mut stage, &world, &view, Some(Action::Run(talk)));
    let on = Some(Act::Company(Scene(Some(Deed::Talk)), friend));
    assert_eq!(stage.scene(), on);
    let before = stage.caption().to_owned();
    talk.run(&mut world).unwrap();
    step(&mut stage, &world, &view, Some(Action::Run(talk)));
    assert_eq!(stage.scene(), on);
    assert_ne!(stage.caption(), before);
    let told = world.campaign().unwrap().talk_outcome(friend).unwrap();
    assert_eq!(stage.caption(), told);
    // After a while, back to the two of them.
    for _ in 0..(TURN * 10.0) as usize + 5 {
        step(&mut stage, &world, &view, None);
    }
    assert_eq!(stage.scene(), Some(Act::Company(Scene(None), friend)));
}
