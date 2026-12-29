//! The page of a mind (`campaign/psyche/view.rs`) and the summary of an island's, as the panels and
//! the report read them: from outside, with nothing but the world and a person.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::minds;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

fn new_game(options: CampaignOptions) -> World {
    World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, options)
}

/// A century and a half in, the page of everyone who ever lived can be read: founders long dead,
/// and people who remember them.
#[test]
fn the_view_survives_the_dead_and_the_old() {
    let mut world = new_game(ON);
    world.use_end_month(LONG_END_MONTH).unwrap();
    for _ in 0..150 * DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let today = campaign.day() / DAYS + 1;
    let (mut living, mut of_the_dead, mut hidden, mut named) = (0, 0, 0, 0);
    for (id, person) in world.people() {
        let page = campaign.mind_view(&world, id).expect("a page");
        let lines = campaign.mind_lines(&world, id).expect("its lines");
        assert!(lines.len() >= 3 + page.memories.len());
        for line in &lines {
            let whole = !line.contains(['{', '}']) && !line.contains("  ");
            assert!(whole && !line.contains("«»"), "{line}");
        }
        assert!(page.feelings.len() <= 4);
        assert!(page
            .memories
            .iter()
            .all(|memory| !memory.text.is_empty() && memory.year <= today));
        let changes = page.changes.iter().map(|&(_, _, event)| event);
        let felt = page.feelings.iter().map(|line| line.event);
        let events = page.memories.iter().map(|memory| memory.event);
        hidden += events.clone().filter(Option::is_none).count();
        for event in events.chain(changes).chain(felt).flatten() {
            let event = campaign.event(event).expect("an event of the chronicle");
            // A thief is known to themselves, and to all once the guards name them.
            let next = campaign.event(event.id + 1);
            let caught = next.is_some_and(|next| {
                next.kind == EventKind::Justice && next.cause == Some(event.id)
            });
            let known = caught || event.actors.first() == Some(&id);
            assert!(event.kind != EventKind::Crime || known, "{}", event.text);
            named += usize::from(event.kind == EventKind::Crime && caught);
        }
        for line in &page.feelings {
            assert!(!line.about.is_empty() || line.event.is_none(), "{line:?}");
        }
        if !world.alive(id) {
            continue;
        }
        living += usize::from(person.age(world.month()) >= 18);
        for &(peer, _) in &campaign.life(id).unwrap().opinions {
            let reason = campaign.opinion_reason(id, peer);
            if let Some(event) = reason {
                assert!(campaign.event(event).is_some());
                of_the_dead += usize::from(!world.alive(peer));
            }
        }
    }
    assert!(living > 0 && of_the_dead > 0, "{living} {of_the_dead}");
    assert!(hidden > 0 && named > 0, "{hidden} {named} robbed");
}

/// What is told of a life and is no crisis: a change, what a long mourning comes to and its end, and
/// who stayed with somebody.
const NO_CRISIS: [&str; 8] = [
    " se ha vuelto ",
    " se encerró en su duelo por ",
    " no ha vuelto a parar desde que murió ",
    " no perdona a quien gobierna la muerte de ",
    " ha vuelto a descansar, por primera vez desde que murió ",
    " ha dejado de vivir para la rabia por la muerte de ",
    " ha vuelto a salir, después de encerrarse en su duelo por ",
    " no se apartó de ",
];

#[test]
fn the_summary_counts_every_crisis_and_shows_five_people() {
    let mut world = new_game(ON);
    for _ in 0..40 * DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let inner: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::Feeling)
        .collect();
    let crises = inner
        .iter()
        .filter(|event| !NO_CRISIS.iter().any(|words| event.text.contains(words)))
        .count();
    assert!(crises > 0);

    let summary = minds::summary(&world).unwrap();
    assert_eq!(summary.towns.len(), world.town_count());
    for town in &summary.towns {
        assert!(town.strongest.iter().sum::<usize>() <= town.adults);
        assert!(town.character.iter().all(|&mean| (60..200).contains(&mean)));
    }
    assert_eq!(summary.crises.iter().sum::<usize>(), crises);
    assert_eq!(summary.shown.len(), 5);
    let times = |id: usize| inner.iter().filter(|event| event.actors[0] == id).count();
    let shown: Vec<usize> = summary.shown.iter().map(|&id| times(id)).collect();
    assert!(shown.is_sorted_by(|a, b| a >= b), "{shown:?}");
    let text = minds::told(&world).unwrap();
    for &id in &summary.shown {
        for line in campaign.mind_lines(&world, id).unwrap() {
            assert!(text.contains(&line), "{line}");
        }
    }
}

#[test]
fn without_the_layer_there_is_nothing_to_show() {
    let world = new_game(CampaignOptions::GAME);
    assert_eq!(world.campaign().unwrap().mind_view(&world, 0), None);
    assert!(minds::summary(&world).is_none() && minds::told(&world).is_none());
}
