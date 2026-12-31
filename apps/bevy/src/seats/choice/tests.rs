use std::collections::BTreeSet;

use strata_panels::{Action, Command, Kind, View};
use strata_sim::demo_world::World;

use super::*;
use crate::asked::{live_until, Ask};
use crate::library::Library;
use crate::palette::Palette;
use crate::seats::life;
use crate::seats::tests::{all_drawn, all_in_sight};
use crate::seats::{Act, Stage, TURN};
use crate::sim::Sim;
use crate::SEED;

/// How a capture asks for each matter.
const KEYS: [&str; 31] = [
    "hambre",
    "dolencia",
    "puesto-perdido",
    "tentacion",
    "pedida",
    "plaza",
    "ascenso",
    "oficio",
    "acusacion",
    "gravamen",
    "vecino",
    "marcharse",
    "alzamiento",
    "enfermo",
    "culpa",
    "reto",
    "burla",
    "despedida",
    "consuelo",
    "rival",
    "inquilinos",
    "alquiler",
    "comprador",
    "en-venta",
    "taller-manera",
    "taller-falta",
    "taller-mal-mes",
    "taller-puesto",
    "mesa",
    "mesa-ajena",
    "mesa-heredada",
];

/// An island whose followed life has this to decide.
fn asked(key: &str, seed: u32) -> (World, usize) {
    let mut sim = Sim::new(seed);
    assert!(live_until(&mut sim, Ask::from_key(key).unwrap()), "{key}");
    let world = sim.world().clone();
    let id = world.campaign().unwrap().followed().unwrap();
    (world, id)
}

/// Every scene of a card: nobody twice or dead, everyone in sight, drawn in every era, and the
/// person the card asks always there.
fn checked(world: &World, id: usize, concern: &Concern, wrong: &mut BTreeSet<Scene>) {
    let palette = Palette::load().unwrap();
    let mut seen = Seen::of(world, id).unwrap();
    for scene in Scene::all(Matter::of(concern)) {
        let what = format!("{scene:?} of {id}");
        let staged = set(&seen, concern, scene.option);
        let ids: Vec<usize> = staged.actors.iter().map(|actor| actor.id).collect();
        let once: BTreeSet<usize> = ids.iter().copied().collect();
        assert_eq!(ids.len(), once.len(), "{what} has someone twice");
        assert!(
            ids.iter().all(|&id| seen.alive(id)),
            "{what} shows the dead"
        );
        assert!(ids.contains(&id), "{what}: they are not there");
        if std::panic::catch_unwind(|| all_in_sight(&staged, &what)).is_err() {
            wrong.insert(scene);
        }
        for look in 0..7 {
            seen.look = look;
            all_drawn(&set(&seen, concern, scene.option), &what, &palette);
        }
        seen.look = Seen::of(world, id).unwrap().look;
    }
}

#[test]
fn every_scene_has_a_name_of_its_own() {
    let mut keys = BTreeSet::new();
    for matter in Matter::ALL {
        for scene in Scene::all(matter) {
            let key = match scene.option {
                None => matter.key().to_owned(),
                Some(option) => format!("{}:{}", matter.key(), option + 1),
            };
            assert_eq!(Act::from_key(&key), Some(Act::Choice(scene)), "{key}");
            assert!(keys.insert(key));
        }
        assert_eq!(Scene::from_key(&format!("{}:9", matter.key())), None);
        assert_eq!(Scene::from_key(&format!("{}:0", matter.key())), None);
    }
}

/// The islands take a while to live, so one test looks at all there is on them.
#[test]
fn whatever_is_asked_is_seen_with_each_thing_that_can_be_done() {
    let lives = KEYS.map(|key| {
        std::thread::spawn(move || {
            let (world, id) = asked(key, SEED);
            let card = card(&world, id).unwrap();
            let concern = world.concern(id).unwrap();
            let matter = Matter::of(&concern);
            // The buttons say what the card says.
            let titles: Vec<&str> = Scene::all(matter).skip(1).map(Scene::title).collect();
            let labels: Vec<&str> = card.options.iter().map(|option| option.label).collect();
            assert_eq!(titles, labels, "{key}");
            for scene in reel(&card, &concern) {
                let text = caption(&card, scene.option);
                assert!(!text.is_empty() && !text.contains('{'), "{key}: {text}");
            }
            let mut wrong = BTreeSet::new();
            checked(&world, id, &concern, &mut wrong);
            (matter, wrong)
        })
    });
    let mut shown = BTreeSet::new();
    let mut wrong = BTreeSet::new();
    for life in lives {
        let (matter, bad) = life.join().unwrap();
        shown.insert(matter);
        wrong.extend(bad);
    }
    assert!(wrong.is_empty(), "not in sight: {wrong:?}");
    assert_eq!(shown.len(), Matter::ALL.len(), "only {shown:?}");
}

/// Two islands that differ only in what no card tells must look the same.
#[test]
fn a_scene_knows_no_more_than_the_card() {
    let (world, id) = asked("tentacion", SEED);
    let told = format!("{:?}", world.concern(id).unwrap());
    for word in ["noticed", "believed", "usual", "passed"] {
        assert!(!told.contains(word), "{told}");
    }
    let me = |option| {
        let seen = Seen::of(&world, id).unwrap();
        let set = set(&seen, &world.concern(id).unwrap(), option);
        *set.actors.iter().find(|actor| actor.id == id).unwrap()
    };
    // They set out from the chest and end away from it, doing something else.
    let taking = me(Some(0));
    assert!(taking.place(0.0).0[0] > taking.place(60.0).0[0]);
    assert_ne!(me(Some(0)).gesture, me(Some(1)).gesture);
    assert_eq!(me(None).place(0.0), me(None).place(60.0));
}

#[test]
fn an_open_card_takes_the_stage_and_its_answer_stays_a_while() {
    let (mut world, id) = asked("pedida", SEED);
    let mut stage = Stage::default();
    let mut library = Library::default();
    let mut view = View::new(Kind::Life, 0);
    let mut show = |stage: &mut Stage, world: &World, view: &View, over, passed| {
        ask::direct(stage, world, Some(view), over, id, passed, &mut library)
    };
    let act = |option| {
        Some(Act::Choice(Scene {
            matter: Matter::Match,
            option,
        }))
    };
    assert!(!show(&mut stage, &world, &view, None, 0.1), "it is shut");
    view.draft.card = true;
    assert!(show(&mut stage, &world, &view, None, 0.1));
    assert_eq!(stage.scene(), act(None));
    assert_eq!(stage.reel().len(), 4);
    assert_eq!(stage.caption(), world.moment(id).unwrap().situation);
    // The option under the cursor goes first, and the rest follow.
    let over = Action::Run(Command::Answer(id, Some(2)));
    assert!(show(&mut stage, &world, &view, Some(over), 0.1));
    assert_eq!(stage.scene(), act(Some(2)));
    assert!(stage.caption().starts_with("Rechazar: "));
    assert!(show(&mut stage, &world, &view, None, TURN));
    assert_eq!(stage.scene(), act(None));
    // Answered, it is what was chosen that is seen, with what came of it.
    assert!(view.run(&mut world, Command::Answer(id, Some(1))));
    assert!(show(&mut stage, &world, &view, None, 0.1));
    assert_eq!(stage.scene(), act(Some(1)));
    assert_eq!(stage.caption(), view.notice.as_ref().unwrap().0);
    assert!(show(&mut stage, &world, &view, None, 1.0));
    assert!(!show(&mut stage, &world, &view, None, TURN), "it is over");
    assert!(!show(&mut stage, &world, &view, None, 0.1));
}

#[test]
fn what_is_left_to_character_is_not_shown_as_chosen() {
    let (mut world, id) = asked("pedida", SEED);
    let mut stage = Stage::default();
    let mut library = Library::default();
    let mut view = View::new(Kind::Life, 0);
    view.draft.card = true;
    assert!(ask::direct(
        &mut stage,
        &world,
        Some(&view),
        None,
        id,
        0.1,
        &mut library
    ));
    assert!(view.run(&mut world, Command::Answer(id, None)));
    assert!(!ask::direct(
        &mut stage,
        &world,
        Some(&view),
        None,
        id,
        0.1,
        &mut library
    ));
}

#[test]
fn the_page_of_the_year_shows_what_is_marked_on_it() {
    let (world, id) = asked("anio", SEED);
    let seen = Seen::of(&world, id).unwrap();
    let page = world.year_page(id).unwrap();
    let mut stage = Stage::default();
    let mut library = Library::default();
    let mut view = View::new(Kind::Life, 0);
    view.draft.year = true;
    view.draft.leanings = Some(0);
    let mut show = |stage: &mut Stage, view: &View, over| {
        ask::direct_year(stage, &seen, Some(view), over, 0.1, &mut library)
    };
    assert!(!show(&mut stage, &view, None), "nothing is marked");
    let labels = |word: &str| page.options.iter().find(|o| o.label == word).unwrap();
    let (rest, faith) = (labels("Descansar"), labels("Rezar"));
    view.draft.leanings = Some(1 << rest.index);
    assert!(show(&mut stage, &view, None));
    assert_eq!(stage.scene(), Some(Act::Life(life::Scene::Rest)));
    assert!(stage.caption().starts_with("Descansar: "));
    // Marking another shows it at once; so does the cursor, before it is marked.
    view.draft.leanings = Some(1 << rest.index | 1 << faith.index);
    assert!(show(&mut stage, &view, None));
    assert_eq!(stage.scene(), Some(Act::Life(life::Scene::Prayer)));
    let play = labels("Estar con la gente");
    assert!(show(&mut stage, &view, Some(Action::Lean(play.index))));
    assert_eq!(stage.scene(), Some(Act::Life(life::Scene::Visit)));
}

/// Whoever goes on working in a workshop leaves room for whoever the card is about, and for their name.
#[test]
fn nobody_stands_over_whoever_goes_on_working() {
    let (world, id) = asked("taller-puesto", SEED);
    let Some(Concern::Shop { kind, picks, .. }) = world.concern(id) else {
        panic!("a place in a workshop");
    };
    let seen = Seen::of(&world, id).unwrap();
    let picks = picks.unwrap();
    let mut sets = Vec::new();
    for option in [None, Some(0), Some(1), Some(2)] {
        sets.push(shop::manner(&seen, kind, option));
        sets.push(shop::absence(&seen, kind, picks[0], option));
        sets.push(shop::lean(&seen, kind, Some(picks[0]), option));
        sets.push(shop::hire(&seen, kind, picks, option));
    }
    let working = crate::seats::pantry::workers(&seen, kind, None);
    let at_work = |set: &&Set| {
        let mut others = set.actors.iter().filter(|actor| actor.id != id);
        others.any(|actor| working.contains(&actor.id))
    };
    let shown = sets.iter().filter(at_work);
    // All but the two scenes at the home of whoever is away.
    assert!(shown.count() >= sets.len() - 2);
    for (n, set) in sets.iter().enumerate() {
        all_in_sight(set, &format!("scene {n}"));
    }
}
