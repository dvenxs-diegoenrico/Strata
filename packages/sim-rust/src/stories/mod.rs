//! Story sifter (DESIGN §12.2). Patterns are written as queries over the causal event graph and
//! the people it names; every match becomes a **Story** with a title, cast, timeline of event ids,
//! a one-paragraph summary and a drama score. Read-only: it takes `&World` and never changes the
//! simulation, so nothing here touches replays or hashes.
//!
//! A game of 200 years holds more than 300 000 events and the panel sifts again every day it is
//! open, so a pattern about people reads each life's own `history`, never the whole list, and
//! `events` below keeps only the few kinds that the patterns about towns ask for.
//!
//! Output order is by drama (descending), then by day, then by title, so it is deterministic.
use std::collections::BTreeMap;

use crate::calendar::DAYS_PER_MONTH;
use crate::campaign::{Campaign, DeathCause, Event, EventKind};
use crate::demo_world::{World, TOWN_NAMES};

const DAYS_PER_YEAR: u32 = 12 * DAYS_PER_MONTH;

mod families;
mod grudges;
mod lives;
mod power;
mod town;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    pub pattern: &'static str,
    pub title: String,
    pub cast: Vec<usize>,
    /// Event ids, oldest first, ending with the event that completes the pattern.
    pub events: Vec<usize>,
    pub day: u32,
    pub drama: u32,
    pub summary: String,
}

pub const PATTERNS: [&str; 26] = [
    "Dinastía",
    "Del pueblo al trono",
    "Caída del gobernante",
    "Huérfano en el trono",
    "Rivalidad",
    "Magnate del mar",
    "Ruina en el mar",
    "Funeral multitudinario",
    "Guerra decisiva",
    "Diques salvadores",
    "Cadena del desastre",
    "Del hambre a la cumbre",
    "Caída en desgracia",
    "Contra todo pronóstico",
    "Empezar de nuevo",
    "Hasta el final",
    "Amor entre enemigos",
    "La familia que se apagó",
    "Enterró a sus hijos",
    "Un solo tronco",
    "Traición",
    "Robo de ida y vuelta",
    "El inocente señalado",
    "Ladrón en el trono",
    "Una sangre, varios tronos",
    "Libros en llamas",
];

/// The most stories one person may lead in a list.
const PER_LEAD: usize = 2;

/// All stories in the world, best first, at most `limit`.
pub fn sift(world: &World, limit: usize) -> Vec<Story> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let events: Vec<_> = campaign.events().filter(|e| of_towns(e.kind)).collect();
    let mut stories = Vec::new();
    power::rulers(world, campaign, &events, &mut stories);
    power::families(world, campaign, &events, &mut stories);
    grudges::rivalries(world, campaign, &mut stories);
    grudges::thefts(world, campaign, &mut stories);
    lives::sift(world, campaign, &mut stories);
    families::sift(world, campaign, &mut stories);
    town::merchants(world, campaign, &mut stories);
    town::by_event(campaign, &events, &mut stories);
    town::disaster_chains(campaign, &events, &mut stories);
    town::burnt_books(campaign, &events, &mut stories);
    stories.sort_by(|a, b| {
        b.drama
            .cmp(&a.drama)
            .then(a.day.cmp(&b.day))
            .then_with(|| a.title.cmp(&b.title))
    });
    // Keep the list varied: no pattern may take more than a thirteenth of the places (at least
    // two), and nobody leads more than two stories. A caller that asks for everything gets everything.
    if limit < stories.len() {
        let cap = (limit / 13).max(2);
        let mut taken = BTreeMap::<&str, usize>::new();
        let mut leads = BTreeMap::<usize, usize>::new();
        stories.retain(|story| {
            let count = taken.entry(story.pattern).or_insert(0);
            let led = story
                .cast
                .first()
                .map(|&lead| leads.entry(lead).or_insert(0));
            if *count >= cap || led.as_ref().is_some_and(|led| **led >= PER_LEAD) {
                return false;
            }
            *count += 1;
            if let Some(led) = led {
                *led += 1;
            }
            true
        });
    }
    stories.truncate(limit);
    stories
}

/// The kinds of event the patterns about towns and rulers read.
fn of_towns(kind: EventKind) -> bool {
    matches!(
        kind,
        EventKind::Politics
            | EventKind::Funeral
            | EventKind::Diplomacy
            | EventKind::Flood
            | EventKind::Relief
            | EventKind::Unrest
            | EventKind::Relocation
            | EventKind::Rebuild
            | EventKind::Discovery
    )
}

fn name(world: &World, id: usize) -> String {
    world.person(id).name(id)
}

/// The chain of causes of an event, oldest first, at most `depth` links.
fn chain(campaign: &Campaign, id: usize, depth: usize) -> Vec<usize> {
    let mut out = vec![id];
    let mut at = id;
    while out.len() <= depth {
        match campaign.event(at).and_then(|e| e.cause) {
            Some(cause) => {
                out.push(cause);
                at = cause;
            }
            None => break,
        }
    }
    out.reverse();
    out
}

/// What happened to a person, oldest first.
fn history(campaign: &Campaign, id: usize) -> impl Iterator<Item = &Event> {
    let life = campaign.life(id).into_iter();
    life.flat_map(|life| &life.history)
        .filter_map(|&event| campaign.event(event))
}

/// Ids in the order they happened, each once.
fn timeline(mut ids: Vec<usize>) -> Vec<usize> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

fn parents(world: &World, id: usize) -> impl Iterator<Item = usize> {
    world.person(id).parents.into_iter().flatten()
}

/// How `a` stands to `b` when they are close family.
fn kinship(world: &World, a: usize, b: usize) -> Option<&'static str> {
    if parents(world, b).any(|p| p == a) {
        Some("quien le dio la vida")
    } else if parents(world, a).any(|p| p == b) {
        Some("de su propia descendencia")
    } else if world.person(a).partner == Some(b) {
        Some("su pareja")
    } else if parents(world, a).any(|p| parents(world, b).any(|q| p == q)) {
        Some("de sus mismos padres")
    } else {
        None
    }
}

fn takes_office(event: &Event) -> bool {
    event.kind == EventKind::Politics && event.text.contains(" gobierna ")
}

fn years(days: u32) -> String {
    match days / DAYS_PER_YEAR {
        0 => "menos de un año".to_owned(),
        1 => "un año".to_owned(),
        n => format!("{n} años"),
    }
}

/// A person's age on a day.
fn age(campaign: &Campaign, id: usize, day: u32) -> u32 {
    let born = campaign.life(id).map_or(0, |life| life.born_day);
    (day as i32 - born).max(0) as u32 / DAYS_PER_YEAR
}
