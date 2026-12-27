//! La página del año: cada cumpleaños de la vida seguida, lo que dejó el año que termina y a qué se
//! dedican los días libres del que empieza. Lo elegido es un borrador hasta que se vive el año.
use strata_sim::campaign::{YearPage, NO_DAYS};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};

/// The leanings the world has picked, a bit each.
pub fn chosen(page: &YearPage) -> u32 {
    let picked = page.options.iter().filter(|option| option.chosen);
    picked.fold(0, |bits, option| bits | 1 << option.index)
}

/// Days still free with these picks; `None` when they do not fit.
fn days_left(page: &YearPage, picks: u32) -> Option<u32> {
    let mut left = i64::from(page.left_days);
    for option in &page.options {
        match (option.chosen, picks >> option.index & 1 == 1) {
            (true, false) => left += i64::from(option.ahead),
            (false, true) => left -= i64::from(option.days),
            _ => {}
        }
    }
    u32::try_from(left).ok()
}

/// Turns the year of `person` into `picks` and begins it. Only the differences are ordered, and
/// nothing is when one of them cannot be.
pub fn live(world: &mut World, person: usize, picks: u32) -> Result<String, &'static str> {
    let page = world
        .year_page(person)
        .ok_or("No llevas la vida de esta persona.")?;
    let known = page
        .options
        .iter()
        .fold(0, |bits, option| bits | 1 << option.index);
    if picks & !known != 0 {
        return Err("A esta edad no puede hacer eso.");
    }
    days_left(&page, picks).ok_or(NO_DAYS)?;
    let wanted = |index: usize| picks >> index & 1 == 1;
    let refused = page
        .options
        .iter()
        .filter(|option| wanted(option.index) && !option.chosen)
        .find_map(|option| option.blocked.filter(|&reason| reason != NO_DAYS));
    if let Some(reason) = refused {
        return Err(reason);
    }
    // What is dropped goes first: its days may be what the rest needs.
    for on in [false, true] {
        for option in &page.options {
            if option.chosen != on && wanted(option.index) == on {
                world.lean(person, option.index, on)?;
            }
        }
    }
    let name = world.person(person).name(person);
    if world.year_due(person) {
        world.begin_year(person)?;
        return Ok(format!("Empieza el año de {name}."));
    }
    Ok(format!("El año de {name} cambia desde hoy."))
}

pub fn sheet(world: &World, page: &YearPage, picks: u32) -> Sheet {
    let person = world.person(page.person);
    let name = person.name(page.person);
    let birthday = !page.begun
        && world.tick() == world.month() * 28 * 24
        && (world.month() as i32 - person.born) % 12 == 0;
    let mut sheet = Sheet::new(if birthday {
        format!("{name} cumple {}", page.age)
    } else {
        format!("El año de {name} · {} años", page.age)
    });
    sheet.subtitle = if page.begun {
        "El año está en marcha: lo que cambies cuenta desde hoy".into()
    } else {
        "La partida espera a que empiece el año".into()
    };
    let left = days_left(page, picks).unwrap_or(0);
    sheet
        .left
        .push(Item::Heading("¿A qué dedica este año?".into()));
    sheet.line(
        format!("días libres: {} · quedan {left}", page.free_days),
        Tone::Accent,
    );
    // Short enough for a line each: all of them and the buttons have to fit on the screen.
    for option in &page.options {
        let picked = picks >> option.index & 1 == 1;
        let blocked = option
            .blocked
            .filter(|&reason| reason != NO_DAYS)
            .or((!option.chosen && option.days > left).then_some(NO_DAYS))
            .filter(|_| !picked);
        if let Some(reason) = blocked {
            let text = format!("{} · {} días · {reason}", option.label, option.days);
            sheet.line(text, Tone::Muted);
            continue;
        }
        sheet.left.push(Item::Row {
            lead: option.label.into(),
            text: format!("{} días · {}", option.days, option.gives),
            action: Action::Lean(option.index),
            selected: picked,
        });
    }
    if page.last_year.is_empty() {
        let text = "Lo que marques llenará sus semanas libres. El resto, y las que se lleven el \
                    hambre o la enfermedad, lo decide su carácter.";
        sheet.right.push(Item::Line(text.into(), Tone::Plain));
    } else {
        let since = if page.whole_year {
            "El año pasado"
        } else {
            "Desde que tomaste su vida"
        };
        sheet.right.push(Item::Heading(since.into()));
        for told in &page.last_year {
            sheet.right.push(Item::Line(told.clone(), Tone::Plain));
        }
    }
    sheet.right.push(Item::Gap);
    sheet.right.push(Item::Heading("Lo que cuesta".into()));
    let mut costs: Vec<(&str, Vec<&str>)> = Vec::new();
    for option in page.options.iter().filter(|o| !o.costs.is_empty()) {
        match costs.iter_mut().find(|(cost, _)| *cost == option.costs) {
            Some((_, labels)) => labels.push(option.label),
            None => costs.push((&option.costs, vec![option.label])),
        }
    }
    for (cost, labels) in costs {
        let text = format!("{}: {cost}.", labels.join(", "));
        sheet.right.push(Item::Line(text, Tone::Muted));
    }
    let go = if page.begun {
        "Seguir con este año"
    } else {
        "Vivir este año"
    };
    sheet
        .buttons
        .push((go.into(), Action::Run(Command::Year(page.person, picks))));
    sheet.buttons.push((
        format!("Que decida {name}"),
        Action::Run(Command::Year(page.person, 0)),
    ));
    sheet
}

/// The picks a sheet shows, with one of them flipped.
pub fn flipped(sheet: &Sheet, leaning: usize) -> u32 {
    let shown = sheet.left.iter().fold(0, |bits, item| match item {
        Item::Row {
            action: Action::Lean(index),
            selected: true,
            ..
        } => bits | 1 << index,
        _ => bits,
    });
    shown ^ 1 << leaning
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, View};
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    /// A prime adult followed from their birthday, with the page of the year open.
    fn open() -> (World, usize, View) {
        let options = CampaignOptions {
            choices: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        let id = world
            .residents(0)
            .find(|&id| {
                world.person(id).born % 12 == 0 && (30..45).contains(&world.person(id).age(0))
            })
            .unwrap();
        world.follow(id).unwrap();
        let mut view = View::new(Kind::Life, 0);
        view.press(Action::Year, &Sheet::default());
        (world, id, view)
    }

    fn row(sheet: &Sheet, label: &str) -> Option<(Action, bool)> {
        sheet.left.iter().find_map(|item| match item {
            Item::Row {
                lead,
                action,
                selected,
                ..
            } if lead == label => Some((*action, *selected)),
            _ => None,
        })
    }

    fn button(sheet: &Sheet, label: &str) -> Action {
        let found = sheet.buttons.iter().find(|(text, _)| text == label);
        found
            .unwrap_or_else(|| panic!("{label}: {:?}", sheet.buttons))
            .1
    }

    fn says(sheet: &Sheet, text: &str) -> bool {
        sheet.words().iter().any(|word| word.contains(text))
    }

    #[test]
    fn picks_count_down_the_days() {
        let (world, id, mut view) = open();
        let page = world.year_page(id).unwrap();
        let sheet = view.sheet(&world);
        let free = page.free_days;
        assert!(says(
            &sheet,
            &format!("días libres: {free} · quedan {free}")
        ));
        let (study, picked) = row(&sheet, "Estudiar").unwrap();
        assert!(!picked);
        view.press(study, &sheet);
        let sheet = view.sheet(&world);
        assert!(row(&sheet, "Estudiar").unwrap().1);
        assert!(says(&sheet, &format!("quedan {}", free - 70)));
        view.press(study, &sheet);
        let sheet = view.sheet(&world);
        assert!(!row(&sheet, "Estudiar").unwrap().1);
        assert!(says(&sheet, &format!("quedan {free}")));
        assert_eq!(world.year_page(id).unwrap(), page, "a pick is only a draft");
    }

    #[test]
    fn a_blocked_leaning_cannot_be_pressed() {
        let (world, id, mut view) = open();
        let sheet = view.sheet(&world);
        // Nobody has a rival on the first day.
        assert!(row(&sheet, "Plantar cara a un rival").is_none());
        assert!(says(&sheet, "No tienes rivales."));
        // The days run out as they are picked.
        for label in ["Estudiar", "Rezar"] {
            let sheet = view.sheet(&world);
            view.press(row(&sheet, label).unwrap().0, &sheet);
        }
        let sheet = view.sheet(&world);
        let left = world.year_page(id).unwrap().free_days - 70 - 42;
        assert!(says(&sheet, &format!("quedan {left}")));
        assert!(row(&sheet, "Trabajar más").is_none() && says(&sheet, "No te quedan días."));
        assert!(
            row(&sheet, "Estudiar").is_some(),
            "a picked one can be dropped"
        );
    }

    #[test]
    fn living_the_year_sends_only_changes() {
        let (mut world, id, mut view) = open();
        for label in ["Estudiar", "Rezar"] {
            let sheet = view.sheet(&world);
            view.press(row(&sheet, label).unwrap().0, &sheet);
        }
        let Action::Run(live) = button(&view.sheet(&world), "Vivir este año") else {
            panic!("not an order");
        };
        assert!(view.run(&mut world, live));
        assert!(!world.year_due(id));
        assert_eq!(view.draft, crate::life::Draft::default());
        let orders = |world: &World| strata_sim::replay::encode(world).len();
        let before = orders(&world);

        // Reopened in the year: drop one, add one, and only that is sent.
        for _ in 0..56 {
            world.advance_day();
        }
        view.press(Action::Year, &Sheet::default());
        for label in ["Rezar", "Descansar"] {
            let sheet = view.sheet(&world);
            view.press(row(&sheet, label).unwrap().0, &sheet);
        }
        let Action::Run(change) = button(&view.sheet(&world), "Seguir con este año") else {
            panic!("not an order");
        };
        assert!(view.run(&mut world, change));
        let chosen: Vec<_> = world
            .year_page(id)
            .unwrap()
            .options
            .into_iter()
            .filter(|option| option.chosen)
            .map(|option| option.label)
            .collect();
        assert_eq!(chosen, ["Estudiar", "Descansar"]);
        // An order takes nine bytes in a save.
        assert_eq!(orders(&world) - before, 2 * 9);
        assert!(
            !view.run(&mut world, Command::Year(id, u32::MAX)),
            "no room"
        );
        assert_eq!(orders(&world) - before, 2 * 9, "refused whole");
    }

    #[test]
    fn the_character_can_be_left_to_decide() {
        let (mut world, id, mut view) = open();
        let name = world.person(id).name(id);
        let sheet = view.sheet(&world);
        view.press(row(&sheet, "Estudiar").unwrap().0, &sheet);
        let Action::Run(leave) = button(&view.sheet(&world), &format!("Que decida {name}")) else {
            panic!("not an order");
        };
        assert!(view.run(&mut world, leave));
        let page = world.year_page(id).unwrap();
        assert!(page.begun && page.options.iter().all(|option| !option.chosen));
    }

    #[test]
    fn a_birthday_tells_the_year_before() {
        let (mut world, id, mut view) = open();
        world.begin_year(id).unwrap();
        while !world.year_due(id) {
            world.advance_day();
        }
        view.press(Action::Year, &Sheet::default());
        view.press(Action::Year, &Sheet::default());
        let sheet = view.sheet(&world);
        let age = world.person(id).age(world.month());
        assert_eq!(
            sheet.title,
            format!("{} cumple {age}", world.person(id).name(id))
        );
        let page = world.year_page(id).unwrap();
        assert!(!page.last_year.is_empty());
        let told = sheet.words().join(" ");
        for line in page.last_year {
            assert!(told.contains(&line), "{line}: {told}");
        }
    }

    #[test]
    fn the_life_panel_is_unchanged_without_the_layer() {
        let (with, id, _) = open();
        let mut without =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        without.follow(id).unwrap();
        let view = View::new(Kind::Life, 0);
        let (with, without) = (view.sheet(&with), view.sheet(&without));
        assert!(with.buttons.contains(&("Este año".into(), Action::Year)));
        assert!(!without
            .buttons
            .iter()
            .any(|(_, action)| *action == Action::Year));
        let kept: Vec<_> = with
            .buttons
            .iter()
            .filter(|(_, action)| *action != Action::Year)
            .collect();
        assert_eq!(kept, without.buttons.iter().collect::<Vec<_>>());
        assert_eq!((with.left, with.right), (without.left, without.right));
        // Even a view that asks for the page shows the life when there is none.
        let mut asking = View::new(Kind::Life, 0);
        asking.press(Action::Year, &Sheet::default());
        let mut plain =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        plain.follow(id).unwrap();
        assert_eq!(asking.sheet(&plain), view.sheet(&plain));
    }

    #[test]
    fn a_turn_does_not_run_past_the_birthday() {
        let options = CampaignOptions {
            choices: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        for _ in 0..335 {
            world.advance_day();
        }
        // Whoever turns a year older tomorrow and whose weekly turn comes later.
        let id = world
            .residents(0)
            .find(|&id| {
                let person = world.person(id);
                person.born % 12 == 0
                    && (20..60).contains(&person.age(world.month()))
                    && (336 + 3) % 7 == id as u32 % 7
            })
            .unwrap();
        world.follow(id).unwrap();
        // The one day before the birthday leaves nothing to plan.
        assert!(!world.year_due(id));
        world
            .decide(id, strata_sim::campaign::Activity::Rest)
            .unwrap();
        let (_, due) = world.campaign().unwrap().activity_due(id).unwrap();
        assert!(due > 336, "{due}");
        let day = |world: &World| world.campaign().unwrap().day();
        let answer = Command::Turn(id).run(&mut world);
        assert_eq!(answer, Err("Antes hay algo que decidir."));
        assert_eq!(day(&world), 336);
        assert!(world.year_due(id));
        assert!(Command::Turn(id).run(&mut world).is_err());
        assert_eq!(day(&world), 336);
        world.begin_year(id).unwrap();
        assert!(Command::Turn(id).run(&mut world).is_ok());
        assert_eq!(day(&world), due);
    }
}
