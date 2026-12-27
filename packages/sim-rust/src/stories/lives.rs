//! Stories of one life: from hunger to the top, from the top to misery, and starting again.
use super::*;

/// Days of hunger before twenty that make a hungry youth.
const HUNGRY_YOUTH: u32 = 30;
/// Promotions that lead to the highest place a trade has today.
const TOP: u32 = 5;
/// Promotions that make a fall a fall.
const HIGH: u32 = 4;
const ILLNESSES: usize = 6;
const OLD: u32 = 75;

pub(super) fn sift(world: &World, campaign: &Campaign, out: &mut Vec<Story>) {
    for (id, _) in world.people() {
        one(world, campaign, id, out);
    }
}

/// The place a promotion or a throne gives, as its event names it.
fn place(event: &Event) -> String {
    if event.kind == EventKind::Politics {
        let town = event.town.map_or("la isla", |town| TOWN_NAMES[town]);
        return format!("el gobierno de {town}");
    }
    let title = event.text.rsplit_once(" a ").map_or("", |(_, title)| title);
    let title = title.split_once(" (").map_or(title, |(title, _)| title);
    title.to_lowercase()
}

fn one(world: &World, campaign: &Campaign, id: usize, out: &mut Vec<Story>) {
    let mut climbs = 0;
    let (mut hungry, mut first_hunger) = (0, None);
    let mut ill = Vec::new();
    // The highest place so far, the first top place, the move and what broke the career.
    let (mut high, mut summit, mut moved, mut misery) = (None, None, None, None);
    let mut after_misery = 0;
    for event in history(campaign, id) {
        match event.kind {
            EventKind::Hunger => {
                if age(campaign, id, event.day) < 20 {
                    hungry += 1;
                    first_hunger.get_or_insert(event);
                }
                after_misery += u32::from(misery.is_some());
            }
            EventKind::Illness => ill.push(event.id),
            EventKind::Relocation => moved = moved.or(Some(event)),
            EventKind::Career if event.text.contains(" ascendió de ") => {
                climbs += 1;
                if climbs >= HIGH && misery.is_none() {
                    high = Some(event);
                }
                if climbs >= TOP {
                    summit.get_or_insert(event);
                }
            }
            EventKind::Career if event.text.contains("cayó en la miseria") && high.is_some() => {
                misery.get_or_insert(event);
            }
            EventKind::Politics if takes_office(event) => {
                summit.get_or_insert(event);
            }
            _ => {}
        }
    }
    let who = name(world, id);
    if let (Some(first), Some(top)) = (first_hunger, summit) {
        if hungry >= HUNGRY_YOUTH && top.day > first.day {
            out.push(Story {
                pattern: "Del hambre a la cumbre",
                title: format!("{who}, del hambre a la cumbre"),
                cast: vec![id],
                events: vec![first.id, top.id],
                day: top.day,
                drama: 52 + (hungry / 20).min(20) + 14 * u32::from(top.kind == EventKind::Politics),
                summary: format!(
                    "Antes de cumplir veinte pasó hambre {hungry} días. A los {} alcanzó {}.",
                    age(campaign, id, top.day),
                    with_article(&place(top))
                ),
            });
        }
    }
    if let (Some(top), Some(fall)) = (high, misery) {
        let starved = campaign.life(id).and_then(|life| life.death) == Some(DeathCause::Hunger);
        out.push(Story {
            pattern: "Caída en desgracia",
            title: format!("{who} lo perdió todo"),
            cast: vec![id],
            events: vec![top.id, fall.id],
            day: fall.day,
            drama: 50 + (after_misery / 20).min(20) + 18 * u32::from(starved),
            summary: format!(
                "Había llegado a {}. Cayó en la miseria a los {}{}.",
                place(top),
                age(campaign, id, fall.day),
                if starved { " y murió de hambre" } else { "" }
            ),
        });
    }
    let life = campaign.life(id);
    let died = life.and_then(|life| {
        life.died_day
            .filter(|_| life.death == Some(DeathCause::OldAge))
    });
    if let Some(day) = died.filter(|&day| ill.len() >= ILLNESSES && age(campaign, id, day) >= OLD) {
        let count = ill.len();
        out.push(Story {
            pattern: "Contra todo pronóstico",
            title: format!("{who} no se dejó vencer"),
            cast: vec![id],
            events: ill,
            day,
            drama: 32 + 3 * (count.min(16) as u32),
            summary: format!(
                "Pasó por {count} enfermedades y heridas, y murió de vejez a los {}.",
                age(campaign, id, day)
            ),
        });
    }
    if let (Some(flight), Some(top)) = (moved, summit) {
        if top.day > flight.day {
            out.push(Story {
                pattern: "Empezar de nuevo",
                title: format!("{who} empezó de nuevo"),
                cast: vec![id],
                events: vec![flight.id, top.id],
                day: top.day,
                drama: 58 + 14 * u32::from(top.kind == EventKind::Politics),
                summary: format!(
                    "Dejó su pueblo con los suyos a los {} por la crisis. {} después alcanzó {}.",
                    age(campaign, id, flight.day),
                    capital(&years(top.day - flight.day)),
                    with_article(&place(top))
                ),
            });
        }
    }
}

fn with_article(place: &str) -> String {
    if place.starts_with("el ") {
        place.to_owned()
    } else {
        format!("el puesto de {place}")
    }
}

pub(super) fn capital(text: &str) -> String {
    let mut letters = text.chars();
    let first = letters.next().map(|c| c.to_uppercase().collect::<String>());
    first.unwrap_or_default() + letters.as_str()
}
