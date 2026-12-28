//! Nacer: las casas que esperan un hijo, la espera, y cómo seguir cuando muere alguien pequeño.
use strata_sim::demo_world::{World, TOWN_NAMES};

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::{date, wrap};

/// Homes listed on the page, shared among the towns, soonest birth first.
const HOMES: usize = 15;

/// The button that opens the list of homes, in games where a life can begin at birth.
pub fn button(world: &World) -> Option<(String, Action)> {
    world
        .campaign()
        .filter(|campaign| campaign.childhood_enabled())
        .map(|_| ("Nacer en otra casa".into(), Action::Cradles))
}

/// The homes that expect a child: pressing one leaves the life followed and waits to be born there.
pub fn sheet(world: &World) -> Sheet {
    let mut sheet = Sheet::new("Nacer");
    sheet.subtitle = "Elige la casa donde empezará tu vida".into();
    let today = world.campaign().map_or(0, |campaign| campaign.day());
    for (town, place) in TOWN_NAMES.iter().enumerate().take(world.towns().len()) {
        let cradles = world.cradles(town);
        if world.residents(town).next().is_none() {
            continue;
        }
        sheet.left.push(Item::Heading((*place).into()));
        if cradles.is_empty() {
            sheet.left.push(Item::Row {
                lead: "La próxima vida que nazca".into(),
                text: "ninguna casa espera un hijo todavía".into(),
                action: Action::Run(Command::ExpectNext(town)),
                selected: false,
            });
        }
        for cradle in cradles.iter().take((HOMES / world.towns().len()).max(1)) {
            let name = |id: usize| world.person(id).name(id);
            let siblings = match cradle.siblings {
                0 => "primer hijo".into(),
                1 => "1 hermano".into(),
                n => format!("{n} hermanos"),
            };
            sheet.left.push(Item::Row {
                lead: format!("{} y {}", name(cradle.mother), name(cradle.father)),
                text: format!(
                    "{siblings} · {} monedas · {}",
                    cradle.coins,
                    days(cradle.due.saturating_sub(today))
                ),
                action: Action::Run(Command::Expect(cradle.mother)),
                selected: false,
            });
        }
    }
    sheet.buttons.push(("Volver".into(), Action::Cradles));
    sheet
}

fn days(left: u32) -> String {
    match left {
        0 | 1 => "nace mañana".into(),
        n => format!("nace en {n} días"),
    }
}

/// While the seat waits: whose child it will be.
pub fn waiting(world: &World) -> Option<Sheet> {
    let expecting = world.expecting()?;
    let mut sheet = Sheet::new("Esperando a nacer");
    sheet.subtitle = TOWN_NAMES[expecting.town].into();
    let due = expecting.mother.and_then(|mother| {
        let life = world.campaign()?.life(mother)?;
        life.due()
    });
    let text = match (expecting.mother, due) {
        (Some(mother), Some(due)) => format!(
            "{} espera un hijo para el {}. Esa vida será la tuya.",
            world.person(mother).name(mother),
            date(due)
        ),
        (Some(mother), None) => format!(
            "Serás el próximo hijo de {}, si llega antes del {}. Si no, seguirás con quien quede de la familia.",
            world.person(mother).name(mother),
            date(expecting.until)
        ),
        (None, _) => "Serás la próxima vida que nazca en el pueblo.".into(),
    };
    for line in wrap(&text, 44) {
        sheet.left.push(Item::Line(line, Tone::Plain));
    }
    sheet.line("Deja correr los días.", Tone::Muted);
    sheet.buttons.extend(button(world));
    Some(sheet)
}

/// Until this age the page of a life says who looks after them.
const CARED_UNTIL: u32 = 5;

/// Who looks after someone small: their living parents, or else the grown people of their home.
pub fn cared_by(world: &World, id: usize) -> Option<String> {
    let campaign = world.campaign()?;
    let person = world.person(id);
    if !campaign.childhood_enabled() || person.age(world.month()) >= CARED_UNTIL {
        return None;
    }
    let home = |id: usize| campaign.life(id).map(|life| life.household);
    let near = |peer: usize| world.alive(peer) && home(peer) == home(id);
    let named = |peer: usize, who: &str| format!("{who}, {}", world.person(peer).name(peer));
    let mut carers: Vec<String> = person
        .parents
        .into_iter()
        .flat_map(|[mother, father]| [(mother, "su madre"), (father, "su padre")])
        .filter(|&(peer, _)| near(peer))
        .map(|(peer, who)| named(peer, who))
        .collect();
    if carers.is_empty() {
        let grown = |&peer: &usize| near(peer) && world.person(peer).age(world.month()) >= 16;
        carers = world
            .residents(person.town)
            .find(grown)
            .map(|peer| format!("{}, de su casa", world.person(peer).name(peer)))
            .into_iter()
            .collect();
    }
    Some(match carers.as_slice() {
        [] => "Nadie mayor vive en su casa".into(),
        all => format!("A su lado: {}", all.join(" y ")),
    })
}

/// The way on after someone small died, for their farewell.
pub fn carry_on(world: &World, dead: usize) -> Option<(String, Action)> {
    let on = world.campaign()?.childhood_enabled() && world.died_small(dead);
    on.then(|| {
        (
            "Seguir con la familia".into(),
            Action::Run(Command::CarryOn),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, View};
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn island(childhood: bool) -> World {
        let options = CampaignOptions {
            choices: true,
            childhood,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        for _ in 0..200 {
            world.advance_day();
        }
        world
    }

    #[test]
    fn a_player_picks_a_home_and_waits_to_be_born_there() {
        let mut world = island(true);
        let mut view = View::new(Kind::Life, 0);
        let empty = view.sheet(&world);
        let (_, open) = button(&world).unwrap();
        assert!(empty.buttons.iter().any(|(_, action)| *action == open));
        // A mother can die before the birth: the panel then offers the homes again.
        let mut picks = 0;
        while world.campaign().unwrap().followed().is_none() {
            if world.expecting().is_none() {
                picks += 1;
                assert!(picks <= 5, "nobody is ever born");
                while world.cradles(0).is_empty() {
                    world.advance_day();
                }
                let life = view.sheet(&world);
                view.press(button(&world).unwrap().1, &life);
                let homes = view.sheet(&world);
                assert_eq!(homes.title, "Nacer");
                let pick = homes.left.iter().find_map(|item| match item {
                    Item::Row {
                        action: Action::Run(command),
                        ..
                    } => Some(*command),
                    _ => None,
                });
                assert!(view.run(&mut world, pick.expect("a home expects a child")));
                assert_eq!(view.sheet(&world).title, "Esperando a nacer");
            }
            world.advance_day();
        }
        let baby = world.campaign().unwrap().followed().unwrap();
        assert_eq!(view.sheet(&world).title, world.person(baby).name(baby));
    }

    #[test]
    fn a_town_that_expects_nobody_offers_its_next_birth() {
        let options = CampaignOptions {
            choices: true,
            childhood: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        let homes = sheet(&world);
        let next: Vec<_> = homes
            .left
            .iter()
            .filter_map(|item| match item {
                Item::Row {
                    action: Action::Run(command),
                    ..
                } => Some(*command),
                _ => None,
            })
            .collect();
        assert_eq!(next, [0, 1, 2, 3, 4].map(Command::ExpectNext));
        let mut view = View::new(Kind::Life, 0);
        view.draft.cradles = true;
        assert!(view.run(&mut world, Command::ExpectNext(1)));
        let waiting = view.sheet(&world);
        assert_eq!(waiting.title, "Esperando a nacer");
        assert_eq!(waiting.subtitle, TOWN_NAMES[1]);
    }

    #[test]
    fn the_page_of_someone_small_says_who_looks_after_them() {
        let mut world = island(true);
        let born = |world: &World| {
            let mut lives = world.people().map(|(id, _)| id);
            lives.find(|&id| world.alive(id) && world.person(id).parents.is_some())
        };
        while born(&world).is_none() {
            world.advance_day();
        }
        let small = born(&world).unwrap();
        let [mother, _] = world.person(small).parents.unwrap();
        let told = cared_by(&world, small).unwrap();
        assert!(told.contains(&world.person(mother).name(mother)), "{told}");
        assert_eq!(cared_by(&world, mother), None, "a grown woman");
    }

    #[test]
    fn the_farewell_of_someone_small_offers_the_family() {
        let mut world = island(true);
        let small = |world: &World| {
            let living = (0..5).flat_map(|town| world.residents(town).collect::<Vec<_>>());
            living
                .filter(|&id| world.person(id).age(world.month()) < 3)
                .collect::<Vec<_>>()
        };
        let mut dead = None;
        while dead.is_none() {
            let before = small(&world);
            let copy = world.clone();
            world.advance_day();
            let lost = before.into_iter().find(|&id| !world.alive(id));
            if let Some(id) = lost {
                world = copy;
                world.follow(id).unwrap();
                world.advance_day();
                dead = Some(id);
            }
        }
        let mut view = View::new(Kind::Life, 0);
        let farewell = view.sheet(&world);
        assert!(farewell.subtitle.starts_with("Despedida"));
        let way = carry_on(&world, dead.unwrap()).unwrap();
        assert_eq!(farewell.buttons[0], way);
        assert!(view.run(&mut world, Command::CarryOn));
        assert!(!view.sheet(&world).subtitle.starts_with("Despedida"));
    }

    #[test]
    fn without_the_layer_nothing_is_offered() {
        let world = island(false);
        assert_eq!(button(&world), None);
        assert_eq!(waiting(&world), None);
    }
}
