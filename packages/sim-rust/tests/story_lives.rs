//! The stories about people (`stories/{lives,families,grudges,power,town}.rs`): each one must be true.
//! What a story says is checked here again from the events and the people, never from its text.
use std::collections::BTreeMap;
use std::sync::OnceLock;

use strata_sim::campaign::{Campaign, CampaignOptions, DeathCause, Difficulty, Event, EventKind};
use strata_sim::demo_world::World;
use strata_sim::stories::{sift, Story};

const YEARS: u32 = 100;
const DAYS: u32 = 336;

/// Four islands of the game, lived once for all the tests of this file. They are the islands the
/// stories were found on, before necessity, credit, drive, hands, goods, ties, the inner life, the land and office
/// careers and daily bread joined the game: rulers fall
/// less often with them, and none of these four puts one blood on several thrones.
fn islands() -> &'static [World] {
    static ISLANDS: OnceLock<Vec<World>> = OnceLock::new();
    ISLANDS.get_or_init(|| {
        let live = |seed| {
            let game = CampaignOptions {
                necessity: false,
                credit: false,
                temper: false,
                provision: false,
                drive: false,
                goods: false,
                hands: false,
                posts: false,
                holdings: false,
                ties: false,
                survival: false,
                refuge: false,
                psyche: false,
                land: false,
                offices: false,
                lore: false,
                daily_bread: false,
                // Nor customs: of these four, none has the story of one blood on several thrones with them.
                customs: false,
                fame: false,
                ..CampaignOptions::GAME
            };
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, game);
            for _ in 0..YEARS * DAYS {
                world.advance_day();
            }
            world
        };
        std::thread::scope(|scope| {
            let runs: Vec<_> = (1..=4)
                .map(|seed| scope.spawn(move || live(seed)))
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        })
    })
}

/// Every story of that pattern in the four islands; there must be some.
fn told(pattern: &str) -> Vec<(&'static World, &'static Campaign, Story)> {
    let mut found = Vec::new();
    for world in islands() {
        let campaign = world.campaign().unwrap();
        for story in sift(world, usize::MAX) {
            if story.pattern == pattern {
                found.push((world, campaign, story));
            }
        }
    }
    assert!(!found.is_empty(), "no «{pattern}» in four islands");
    found
}

fn events<'a>(campaign: &'a Campaign, story: &Story) -> Vec<&'a Event> {
    let ids = story.events.iter();
    ids.map(|&id| campaign.event(id).unwrap()).collect()
}

fn parents(world: &World, id: usize) -> Vec<usize> {
    world.person(id).parents.into_iter().flatten().collect()
}

fn close(world: &World, a: usize, b: usize) -> bool {
    let (of_a, of_b) = (parents(world, a), parents(world, b));
    a == b
        || world.person(a).partner == Some(b)
        || of_a.contains(&b)
        || of_b.contains(&a)
        || of_a.iter().any(|p| of_b.contains(p))
}

/// Times a career went up or down before `until`, as the events tell it.
fn climbs(campaign: &Campaign, id: usize, until: usize) -> usize {
    let history = &campaign.life(id).unwrap().history;
    let up = |e: &&Event| e.kind == EventKind::Career && e.text.contains(" ascendió de ");
    let seen = history.iter().filter(|&&event| event <= until);
    seen.map(|&event| campaign.event(event).unwrap())
        .filter(up)
        .count()
}

#[test]
fn hunger_to_the_top_went_hungry_young_and_then_rose() {
    for (_, campaign, story) in told("Del hambre a la cumbre") {
        let (who, steps) = (story.cast[0], events(campaign, &story));
        assert_eq!(steps[0].kind, EventKind::Hunger);
        let born = campaign.life(who).unwrap().born_day;
        assert!((steps[0].day as i32 - born) < 20 * DAYS as i32);
        let summit = steps.last().unwrap();
        assert!(summit.actors.contains(&who) && summit.day > steps[0].day);
        match summit.kind {
            EventKind::Politics => assert!(summit.text.contains(" gobierna ")),
            kind => {
                assert_eq!(kind, EventKind::Career);
                assert!(climbs(campaign, who, summit.id) >= 5);
            }
        }
    }
}

#[test]
fn a_fall_from_grace_starts_high_and_ends_in_misery() {
    for (_, campaign, story) in told("Caída en desgracia") {
        let steps = events(campaign, &story);
        assert!(climbs(campaign, story.cast[0], steps[0].id) >= 4);
        assert!(steps.iter().any(|e| e.text.contains("cayó en la miseria")));
        assert!(steps.iter().all(|e| e.actors.contains(&story.cast[0])));
    }
}

#[test]
fn who_beat_every_illness_died_old() {
    for (_, campaign, story) in told("Contra todo pronóstico") {
        let life = campaign.life(story.cast[0]).unwrap();
        assert_eq!(life.death, Some(DeathCause::OldAge));
        let ill = events(campaign, &story);
        let ill = ill.iter().filter(|e| e.kind == EventKind::Illness).count();
        assert!(ill >= 6, "{ill}");
    }
}

#[test]
fn a_new_start_follows_a_flight() {
    for (_, campaign, story) in told("Empezar de nuevo") {
        let steps = events(campaign, &story);
        assert_eq!(steps[0].kind, EventKind::Relocation);
        assert!(steps.iter().all(|e| e.actors.contains(&story.cast[0])));
        assert!(steps.last().unwrap().day > steps[0].day);
    }
}

#[test]
fn couples_who_left_together_had_lived_together() {
    for (world, campaign, story) in told("Hasta el final") {
        let (a, b) = (story.cast[0], story.cast[1]);
        assert_eq!(world.person(a).partner, Some(b));
        let gone = |id| campaign.life(id).unwrap().died_day.unwrap();
        assert!(gone(a).abs_diff(gone(b)) <= 28);
        let wedding = events(campaign, &story)[0];
        assert_eq!(wedding.kind, EventKind::Marriage);
        assert!(gone(a).min(gone(b)) - wedding.day >= 30 * DAYS);
    }
}

#[test]
fn enemies_in_love_had_a_theft_between_their_homes() {
    for (world, campaign, story) in told("Amor entre enemigos") {
        let steps = events(campaign, &story);
        let (suspicion, wedding) = (steps[steps.len() - 2], steps[steps.len() - 1]);
        assert_eq!(suspicion.kind, EventKind::Rumor);
        assert_eq!(wedding.kind, EventKind::Marriage);
        let (a, b) = (wedding.actors[0], wedding.actors[1]);
        let side = |of: usize, who: usize| who == of || parents(world, of).contains(&who);
        let (x, y) = (suspicion.actors[0], suspicion.actors[1]);
        assert!(side(a, x) && side(b, y) || side(b, x) && side(a, y));
    }
}

#[test]
fn a_family_that_went_dark_lost_four_in_half_a_year() {
    for (world, campaign, story) in told("La familia que se apagó") {
        assert!(story.cast.len() >= 4);
        let mut days: Vec<u32> = (story.cast.iter())
            .map(|&id| campaign.life(id).unwrap().died_day.unwrap())
            .collect();
        days.sort_unstable();
        assert!(days[days.len() - 1] - days[0] <= 168);
        // All of one family: a couple and their children.
        let first = story.cast[0];
        assert!(story.cast.iter().all(|&id| close(world, first, id)));
    }
}

#[test]
fn who_buried_their_children_outlived_them() {
    for (world, campaign, story) in told("Enterró a sus hijos") {
        let who = story.cast[0];
        let gone = campaign.life(who).unwrap().died_day.unwrap_or(u32::MAX);
        assert!(story.cast.len() > 3);
        for &child in &story.cast[1..] {
            let life = campaign.life(child).unwrap();
            assert!(parents(world, child).contains(&who));
            assert!(life.died_day.unwrap() <= gone);
            assert!(life.died_day.unwrap() as i32 - life.born_day >= 13 * DAYS as i32);
        }
    }
}

#[test]
fn the_great_trunk_counts_living_descendants() {
    for (world, _, story) in told("Un solo tronco") {
        let root = story.cast[0];
        let mut of_root: BTreeMap<usize, bool> = BTreeMap::new();
        let mut living = 0;
        // Parents always have a lower id than their children.
        for (id, person) in world.people() {
            let from = parents(world, id).iter().any(|p| *p == root || of_root[p]);
            of_root.insert(id, from);
            living += u32::from(from && person.died.is_none());
        }
        assert!(
            story.summary.contains(&format!(" {living} ")),
            "{living}: {}",
            story.summary
        );
    }
}

#[test]
fn a_betrayal_is_a_friend_who_steals() {
    for (_, campaign, story) in told("Traición") {
        let steps = events(campaign, &story);
        let (bond, crime, found_out) = (steps[0], steps[1], steps[2]);
        assert_eq!(bond.kind, EventKind::Bond);
        assert_eq!(crime.kind, EventKind::Crime);
        let (thief, victim) = (crime.actors[0], crime.actors[1]);
        assert!(bond.actors.contains(&thief) && bond.actors.contains(&victim));
        assert_eq!(found_out.cause, Some(crime.id));
        assert_eq!(
            found_out.actors,
            [victim, thief],
            "the victim knew who it was"
        );
    }
}

#[test]
fn thefts_both_ways_are_between_the_same_two() {
    for (_, campaign, story) in told("Robo de ida y vuelta") {
        let steps = events(campaign, &story);
        let (crime, suspicion, answer) = (steps[0], steps[1], steps[2]);
        assert_eq!(suspicion.cause, Some(crime.id));
        assert_eq!(
            (crime.kind, answer.kind),
            (EventKind::Crime, EventKind::Crime)
        );
        assert_eq!(suspicion.actors, [crime.actors[1], crime.actors[0]]);
        assert_eq!(answer.actors, suspicion.actors);
        assert!(answer.id > suspicion.id);
    }
}

#[test]
fn the_blamed_innocent_did_not_do_it() {
    for (world, campaign, story) in told("El inocente señalado") {
        let mut steps = events(campaign, &story);
        let first = steps[0];
        // The theft opens the story unless a child did it: then only the suspicion points at it.
        let crime = match first.kind {
            EventKind::Crime => steps.remove(0),
            _ => campaign.event(first.cause.unwrap()).unwrap(),
        };
        assert_eq!(crime.kind, EventKind::Crime);
        let (innocent, thief, victim) = (story.cast[0], crime.actors[0], crime.actors[1]);
        assert_ne!(innocent, thief);
        if campaign.is_young_case(crime) {
            assert_eq!(first.kind, EventKind::Rumor);
            assert_eq!(story.cast, [innocent, victim]);
            let name = world.person(thief).name(thief);
            let words = format!("{} {}", story.title, story.summary);
            assert!(!words.contains(&name), "{words}");
            assert!(steps.iter().all(|e| !e.actors.contains(&thief)));
        } else {
            assert_eq!(first.id, crime.id);
            assert_eq!(story.cast, [innocent, thief, victim]);
        }
        assert_eq!(steps[0].cause, Some(crime.id));
        assert!(steps.iter().all(|e| e.actors.contains(&innocent)));
        assert!(steps
            .last()
            .unwrap()
            .text
            .contains("perdió la confianza del pueblo"));
    }
}

#[test]
fn a_thief_on_the_throne_was_fined_first() {
    for (_, campaign, story) in told("Ladrón en el trono") {
        let steps = events(campaign, &story);
        let (fine, throne) = (steps[steps.len() - 2], steps[steps.len() - 1]);
        assert_eq!(fine.kind, EventKind::Justice);
        assert_eq!(fine.actors[0], story.cast[0]);
        assert!(throne.text.contains(" gobierna ") && throne.actors[0] == story.cast[0]);
    }
}

#[test]
fn one_blood_on_several_thrones_is_one_family() {
    for (world, campaign, story) in told("Una sangre, varios tronos") {
        let steps = events(campaign, &story);
        assert!(steps.iter().all(|e| e.text.contains(" gobierna ")));
        let (older, newer) = (steps[0], steps[steps.len() - 1]);
        assert_ne!(older.town, newer.town);
        assert!(close(world, older.actors[0], newer.actors[0]));
    }
}

#[test]
fn burnt_books_burned_before_the_town_forgot() {
    for (_, campaign, story) in told("Libros en llamas") {
        let steps = events(campaign, &story);
        let burnt = |e: &&&Event| e.text.starts_with("Arden los libros");
        let fire = steps.iter().find(burnt).expect("the archive burned");
        let lost: Vec<_> = steps
            .iter()
            .filter(|e| e.text.contains(" pierde "))
            .collect();
        assert!(!lost.is_empty());
        for loss in lost {
            assert!(loss.town == fire.town && loss.day >= fire.day);
            assert!(loss.day - fire.day <= 5 * DAYS);
        }
    }
}

/// A list of forty is not forty times the same person or the same kind of story.
#[test]
fn the_list_is_varied() {
    for world in islands() {
        let list = sift(world, 40);
        assert_eq!(list.len(), 40);
        let (mut leads, mut patterns) = (BTreeMap::new(), BTreeMap::new());
        for story in &list {
            *patterns.entry(story.pattern).or_insert(0) += 1;
            if let Some(&lead) = story.cast.first() {
                *leads.entry(lead).or_insert(0) += 1;
            }
        }
        // Forty places, three for each kind at most.
        assert!(patterns.len() >= 14, "{patterns:?}");
        assert!(patterns.values().all(|&n: &i32| n <= 3), "{patterns:?}");
        assert!(leads.values().all(|&n: &i32| n <= 2), "{leads:?}");
    }
}
