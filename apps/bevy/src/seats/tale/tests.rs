use std::collections::{BTreeMap, BTreeSet};

use strata_sim::campaign::{CampaignOptions, Difficulty};
use strata_sim::demo_world::World;
use strata_sim::stories::{sift, Story, PATTERNS};

use super::super::furniture::Thing;
use super::super::set::{self, Gesture, What};
use super::super::tests::{all_drawn, all_in_sight};
use super::super::Act;
use super::{caption, set as staged, Scene, Told};
use crate::palette::Palette;
use crate::seasons::Season;

/// The scenes where the same person is seen on two days of their life.
const TWO_DAYS: [Scene; 4] = [Scene::Summit, Scene::Disgrace, Scene::Anew, Scene::Thief];
/// How many stories of a kind are looked at on each island.
const EACH: usize = 4;

/// Islands a century old and all they have to tell.
fn islands() -> Vec<(World, Vec<Story>)> {
    let lives = [1, 3, 7, 9].map(|seed| {
        std::thread::spawn(move || {
            let options = CampaignOptions::GAME;
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            for _ in 0..336 * 100 - 1 {
                world.advance_day();
            }
            let mut told: BTreeMap<&str, usize> = BTreeMap::new();
            let mut stories = sift(&world, usize::MAX);
            stories.retain(|story| {
                let count = told.entry(story.pattern).or_default();
                *count += 1;
                *count <= EACH
            });
            (world, stories)
        })
    });
    lives.into_iter().map(|life| life.join().unwrap()).collect()
}

#[test]
fn every_kind_of_story_has_a_scene_with_a_name_of_its_own() {
    assert_eq!(Scene::ALL.len(), PATTERNS.len());
    let mut keys = BTreeSet::new();
    for pattern in PATTERNS {
        let scene = Scene::of(pattern).unwrap_or_else(|| panic!("{pattern} has no scene"));
        assert_eq!(scene.title(), pattern);
        assert!(keys.insert(scene.key()));
        // Nothing of a life, a family or a town answers to the same name.
        assert_eq!(Act::from_key(scene.key()), Some(Act::Tale(scene, 0)));
    }
}

/// One test for all of it: the islands take a while to live.
#[test]
fn stories_are_shown_as_they_happened() {
    let palette = Palette::load().unwrap();
    let mut shown = BTreeSet::new();
    let mut wrong = BTreeSet::new();
    for (world, stories) in islands() {
        for story in &stories {
            let scene = Scene::of(story.pattern).unwrap();
            let what = format!("{scene:?} ({} on day {})", story.title, story.day);
            shown.insert(scene);
            let mut told = Told::of(&world, story).unwrap_or_else(|| panic!("{what}: no stage"));
            let set = staged(&told, scene);
            assert!(!set.props.is_empty(), "{what}");
            // Nobody twice, but in the scenes of two days, and nobody who was not there.
            let ids: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
            let once: BTreeSet<usize> = ids.iter().copied().collect();
            if TWO_DAYS.contains(&scene) {
                assert!(ids.len() - once.len() <= 1, "{what}");
            } else {
                assert_eq!(ids.len(), once.len(), "{what} has someone twice");
            }
            let past = TWO_DAYS.contains(&scene)
                || [Scene::Dynasty, Scene::Swapped, Scene::Tough].contains(&scene);
            for &id in &once {
                let born = told.campaign.life(id).unwrap().born_day;
                assert!(born <= world.campaign().unwrap().day() as i32, "{what}");
                // Whom the story is about can die that very day: a ruler of the island 7 was seated
                // and fell in a war before the night. They were there; anyone else was not.
                let last = story.cast.contains(&id) && told.died(id) == Some(story.day);
                assert!(
                    past || told.lived(id) || last,
                    "{what} shows {id}, dead that day"
                );
            }
            if scene == Scene::Books && !story.summary.contains("nadie sabía ya") {
                let sign = set.names.iter().find_map(|(_, name)| {
                    let (lost, _) = name.split_once(" saberes olvidados")?;
                    lost.rsplit('\n').next()
                });
                let lost = format!("se olvidaron {} saberes", sign.unwrap_or("?"));
                assert!(story.summary.contains(&lost), "{what} says {lost}");
            }
            let text = caption(story);
            assert!(text.chars().count() < 240, "{what}: {text}");
            // How it looks: all that is wrong is told at once.
            let looks = std::panic::catch_unwind(|| all_in_sight(&set, &what));
            if looks.is_err() {
                wrong.insert(scene);
            }
            for look in 0..7 {
                told.host.look = look;
                all_drawn(&staged(&told, scene), &what, &palette);
            }
        }
    }
    assert!(wrong.is_empty(), "not in sight: {wrong:?}");
    let never: Vec<&Scene> = Scene::ALL.iter().filter(|s| !shown.contains(s)).collect();
    println!("not told by these islands: {never:?}");
    assert!(shown.len() >= 24, "only {shown:?}");
}

/// Two that hate each other this much are rare: no island of the test has them, so two
/// neighbours are put in their place.
#[test]
fn two_rivals_face_each_other_before_the_town() {
    let palette = Palette::load().unwrap();
    let world = super::super::tests::island(336 * 12);
    let mut grown = world.residents(0).filter(|&id| {
        let age = world.person(id).age(world.month());
        (20..60).contains(&age)
    });
    let cast = vec![grown.next().unwrap(), grown.next().unwrap()];
    let story = Story {
        pattern: Scene::Rivals.title(),
        title: "Dos rivales".into(),
        cast: cast.clone(),
        events: Vec::new(),
        day: world.campaign().unwrap().day(),
        drama: 0,
        summary: "No se soportan.".into(),
    };
    let mut told = Told::of(&world, &story).unwrap();
    let set = staged(&told, Scene::Rivals);
    all_in_sight(&set, "Rivals");
    let ids: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
    assert_eq!(&ids[..2], &cast[..]);
    assert!(ids.len() > 6, "nobody came to see");
    assert!(ids.iter().all(|&id| told.lived(id)));
    assert_eq!(ids.iter().collect::<BTreeSet<_>>().len(), ids.len());
    for look in 0..7 {
        told.host.look = look;
        all_drawn(&staged(&told, Scene::Rivals), "Rivals", &palette);
    }
}

#[test]
fn a_burnt_archive_shows_as_many_books_as_were_lost_in_every_era() {
    let palette = Palette::load().unwrap();
    for look in 0..7 {
        let mut before = 0;
        for count in [4, 10, 16, 24] {
            let what = What::Thing(Thing::Books(count), look);
            assert!(set::missing(&what, Season::Summer, &palette).is_empty());
            let mesh = set::shape(&what, Season::Summer, None, &palette);
            assert!(mesh.positions.iter().all(|p| p[1] > -0.002), "{look} sinks");
            assert!(mesh.positions.len() > before, "{count} in {look}");
            before = mesh.positions.len();
        }
    }
}

#[test]
fn a_life_of_two_days_has_the_age_of_each() {
    let gesture = Gesture::Idle;
    let options = CampaignOptions::GAME;
    let mut world = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, options);
    for _ in 0..336 * 30 {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let id = (0..world.people().len())
        .find(|&id| {
            let life = campaign.life(id).unwrap();
            life.died_day.is_none() && (336..336 * 5).contains(&life.born_day)
        })
        .expect("someone born in the first years is alive");
    let born = campaign.life(id).unwrap().born_day as u32;
    let story = Story {
        pattern: PATTERNS[0],
        title: String::new(),
        cast: vec![id],
        events: Vec::new(),
        day: campaign.day(),
        drama: 0,
        summary: String::new(),
    };
    let told = Told::of(&world, &story).unwrap();
    let child = told.person_on(id, born + 336 * 6, gesture, [0.0; 3], 0.0);
    let grown = told.person(id, gesture, [0.0; 3], 0.0);
    assert!(child.who.size < grown.who.size);
    assert_eq!(told.age_on(id, born + 336 * 6), 6);
}
