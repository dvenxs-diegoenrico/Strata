//! The closing page of a game that reached its last year: what became of the island, of the lives
//! the player followed and of their descendants, and the stories worth telling.
use strata_sim::demo_world::World;
use strata_sim::{reports, stories};

use crate::sheet::{Action, Item, Sheet, Tone};
use crate::stories::icon_for;
use crate::text::{shorten, wrap};
use crate::Kind;

/// The page names this many of the followed lives, the last ones, and counts the rest.
const LIVES: usize = 5;
/// The stories the page tells of.
pub const STORIES: usize = 4;
/// Characters that fit in a line of each column.
const LEFT: usize = 44;
const RIGHT: usize = 34;

fn paragraph(column: &mut Vec<Item>, text: &str, width: usize, tone: Tone) {
    column.extend(
        wrap(text, width)
            .into_iter()
            .map(|line| Item::Line(line, tone)),
    );
}

fn people(n: usize) -> String {
    match n {
        1 => "1 persona".into(),
        n => format!("{n} personas"),
    }
}

pub fn sheet(world: &World) -> Sheet {
    let years = world.month() / 12;
    let mut sheet = Sheet::new("Fin de la partida");
    let Some(campaign) = world.campaign() else {
        sheet.line("Esta partida no lleva años contados.", Tone::Muted);
        return sheet;
    };
    if !world.finished() {
        let last = world.end_month() / 12;
        sheet.line(
            format!("Esta partida termina al cumplir {last} años."),
            Tone::Muted,
        );
        return sheet;
    }
    sheet.subtitle = format!("Pasaron {years} años. La isla sigue; tu historia con ella, no.");
    island(&mut sheet.left, world, years);
    followed(&mut sheet.right, world, &campaign.followed_lives());
    tales(&mut sheet.right, world);
    sheet.buttons = vec![
        ("Crónica".into(), Action::Show(Kind::Chronicle)),
        ("Historias".into(), Action::Show(Kind::Stories)),
        ("Linaje".into(), Action::Show(Kind::Lineage)),
        ("Otra isla".into(), Action::Menu),
    ];
    sheet
}

fn island(column: &mut Vec<Item>, world: &World, years: u32) {
    // Ten bars or so, whatever the length of the game.
    let stats = reports::stats(world, (years / 10).max(1));
    let founders = stats.history.first().map_or(0, |(_, alive)| *alive) as usize;
    let born = world.people().len() - founders;
    column.push(Item::Heading("La isla".into()));
    let text = format!(
        "La fundaron {}. Hoy viven {} en {} pueblos.",
        people(founders),
        world.population(),
        world.town_count()
    );
    paragraph(column, &text, LEFT, Tone::Plain);
    let text = format!("En este tiempo nacieron {}.", people(born));
    paragraph(column, &text, LEFT, Tone::Muted);
    if let Some((_, era)) = world.campaign().and_then(|c| c.current_era()) {
        paragraph(column, &format!("Llegó a: {era}."), LEFT, Tone::Muted);
    }
    column.push(Item::Gap);
    column.push(Item::Heading("Población".into()));
    column.push(Item::Bars(
        stats
            .history
            .iter()
            .map(|(year, alive)| (year.to_string(), *alive))
            .collect(),
    ));
}

fn followed(column: &mut Vec<Item>, world: &World, lives: &[usize]) {
    column.push(Item::Heading("Tu gente".into()));
    let Some(&first) = lives.first() else {
        paragraph(column, "No seguiste ninguna vida.", RIGHT, Tone::Muted);
        column.push(Item::Gap);
        return;
    };
    let earlier = lives.len().saturating_sub(LIVES);
    if earlier > 0 {
        let text = match earlier {
            1 => "Una vida antes de estas:".to_owned(),
            n => format!("{n} vidas antes de estas:"),
        };
        column.push(Item::Line(text, Tone::Muted));
    }
    for &id in &lives[earlier..] {
        let person = world.person(id);
        // Founders were born before the game: their age says more than a year below zero.
        let text = match person.died {
            Some(month) => format!(
                "{} · {} años, hasta el {}",
                person.name(id),
                person.age(month),
                month / 12 + 1
            ),
            None => format!(
                "{} · vive, {} años",
                person.name(id),
                person.age(world.month())
            ),
        };
        column.push(Item::Line(shorten(&text, RIGHT + 10), Tone::Plain));
    }
    let (all, living) = descent(world, first);
    let text = match (all, living) {
        (0, _) => format!("{} no dejó descendencia.", world.person(first).name(first)),
        (all, 0) => format!(
            "De {} descendieron {}. No queda ninguna.",
            world.person(first).name(first),
            people(all)
        ),
        (all, living) => format!(
            "De {} descienden {}; {living} viven hoy.",
            world.person(first).name(first),
            people(all)
        ),
    };
    paragraph(column, &text, RIGHT + 6, Tone::Accent);
    column.push(Item::Gap);
}

/// Everyone born of `root`, and how many of them live. Parents always come before their children
/// in the list of people, so one pass is enough.
pub fn descent(world: &World, root: usize) -> (usize, usize) {
    let mut blood = vec![false; world.people().len()];
    blood[root] = true;
    let (mut all, mut living) = (0, 0);
    for (id, person) in world.people().skip(root + 1) {
        if person
            .parents
            .is_some_and(|pair| pair.iter().any(|&p| blood[p]))
        {
            blood[id] = true;
            all += 1;
            living += usize::from(person.died.is_none());
        }
    }
    (all, living)
}

fn tales(column: &mut Vec<Item>, world: &World) {
    let found = stories::sift(world, STORIES);
    if found.is_empty() {
        return;
    }
    column.push(Item::Heading("Lo que se contará".into()));
    for story in found {
        column.push(Item::Badge {
            icon: icon_for(story.pattern),
            text: shorten(&story.title, RIGHT + 6),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::View;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    /// A whole classic game, the followed life handed on at each death as a player would.
    fn finished() -> World {
        let options = CampaignOptions::GAME;
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        let first = world.villager(0, None).unwrap();
        world.follow(first).unwrap();
        while !world.finished() {
            world.advance_day();
            let id = world.campaign().unwrap().followed().unwrap();
            if world.person(id).died.is_some() && !world.finished() {
                let heir = world.lineage_candidates(id)[0].id;
                world.follow(heir).unwrap();
            }
        }
        world
    }

    #[test]
    fn a_finished_game_tells_what_became_of_everyone() {
        let world = finished();
        let campaign = world.campaign().unwrap();
        let sheet = View::new(Kind::Ending, 0).sheet(&world);
        let words = sheet.words().join(" ");
        assert!(words.contains("Pasaron 100 años"), "{words}");
        assert!(
            words.contains(&format!("Hoy viven {}", world.population())),
            "{words}"
        );
        let lives = campaign.followed_lives();
        assert!(lives.len() > 1, "nobody was followed after the first life");
        assert_eq!(lives.last().copied(), campaign.followed());
        for &id in lives.iter().rev().take(LIVES) {
            assert!(words.contains(&world.person(id).name(id)), "{words}");
        }
        assert!(words.contains("Lo que se contará"), "{words}");
        let (all, living) = descent(&world, lives[0]);
        assert_eq!(all, reports::descendants(&world, lives[0]));
        assert!(living <= all);
        // The ways out: what the island remembers, and another island.
        assert!(sheet
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Menu));
        for item in &sheet.left {
            if let Item::Line(text, _) = item {
                assert!(text.chars().count() <= LEFT, "{text}");
            }
        }
    }

    #[test]
    fn before_the_last_year_it_only_says_when_that_is() {
        let options = CampaignOptions::GAME;
        let world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        let words = View::new(Kind::Ending, 0).sheet(&world).words().join(" ");
        assert!(words.contains("termina al cumplir 100 años"), "{words}");
    }
}
