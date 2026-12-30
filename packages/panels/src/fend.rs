//! «Salir adelante»: qué sabe esta persona de buscarse la vida, qué probabilidad tiene cada día de
//! encontrar comida y por qué, y lo que el jugador decide si le falta el pan o se queda sin nadie.
//! Los números son los mismos con los que tira la simulación (`Campaign::odds`).
use strata_sim::campaign::{way_name, Fend, Odds, Reason};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Item, Sheet, Tone};
use crate::text::wrap;

/// The button that opens the page, when the game has these rules.
pub fn button(world: &World, person: usize) -> Option<(String, Action)> {
    let campaign = world.campaign()?;
    let on = campaign.survival_enabled() && world.person(person).died.is_none();
    on.then(|| ("Salir adelante".into(), Action::Fend))
}

/// What a life's page says first when there is no bread at home: they go out for food, how, with what
/// chance, and that the player can choose the way.
pub fn notice(world: &World, person: usize) -> Option<[String; 2]> {
    let campaign = world.campaign()?;
    if !campaign.must_fend(world, person) {
        return None;
    }
    let odds = campaign.survival_way(world, person);
    let (way, chance) = (way_name(odds.way), odds.permille / 10);
    let choose = match campaign.chosen_way(person) {
        Some(_) => "Lo elegiste tú: se cambia en «Salir adelante».",
        None => "Puedes elegir tú cómo en «Salir adelante».",
    };
    Some([
        format!("Sin pan en casa, sale a {way}: {chance} % cada día."),
        choose.into(),
    ])
}

pub fn sheet(world: &World, person: usize) -> Sheet {
    let who = world.person(person);
    let name = who.name(person);
    let mut sheet = Sheet::new(format!("{name} · salir adelante"));
    let back = (format!("Volver a {name}"), Action::Fend);
    let Some(campaign) = world.campaign() else {
        return sheet;
    };
    let hard = campaign.hard_months(person);
    sheet.subtitle = match hard {
        0 => "nunca ha pasado necesidad".into(),
        1 => "ha vivido 1 mes de necesidad".into(),
        n => format!("ha vivido {n} meses de necesidad"),
    };
    let skill = campaign.survival_skill(person);
    let gift = campaign.survival_gift(person);
    let chosen = campaign.chosen_way(person);
    let taken = campaign.survival_way(world, person);
    sheet.line("Si falta el pan, cada día encuentra comida:", Tone::Plain);
    for (way, known) in skill.into_iter().enumerate() {
        let odds = campaign.odds(world, person, way);
        let star = if gift == Some(way) { " (don)" } else { "" };
        sheet.left.push(Item::Row {
            lead: format!("{}{star}", way_name(way)),
            text: format!("{} % · sabe {}", odds.permille / 10, known / 10),
            action: Action::Run(Command::Fend(person, Fend::Way(way as u8))),
            selected: taken.way == way,
        });
    }
    let who_says = match chosen {
        Some(_) => "Lo has decidido tú.",
        None => "Lo decide su carácter: lo que mejor le sale.",
    };
    sheet.line(who_says, Tone::Muted);
    if gift.is_some() {
        sheet.line("Nació con un don para una de ellas.", Tone::Accent);
    }
    reasons(&mut sheet, &taken);
    if chosen.is_some() {
        let own = Action::Run(Command::Fend(person, Fend::BestWay));
        sheet.buttons.push(("Que decida su carácter".into(), own));
    }
    if campaign.refuge_enabled() {
        shelter(&mut sheet, world, person);
    }
    sheet.buttons.push(back);
    sheet
}

/// Why the chance of the way being taken is what it is.
fn reasons(sheet: &mut Sheet, odds: &Odds) {
    let mut say = |text: String, tone| sheet.right.push(Item::Line(text, tone));
    say(format!("Por qué, al {}:", way_name(odds.way)), Tone::Accent);
    let points = |permille: i32| {
        let sign = if permille < 0 { "−" } else { "+" };
        format!("{sign}{}", (permille.abs() + 5) / 10)
    };
    say(format!("De partida: {}", odds.base / 10), Tone::Plain);
    for (reason, &change) in Reason::ALL.iter().zip(&odds.reasons) {
        if change.abs() >= 5 {
            let mut name = reason.name().chars();
            let first = name.next().into_iter().flat_map(char::to_uppercase);
            let name: String = first.chain(name).collect();
            say(format!("{name}: {}", points(change)), Tone::Plain);
        }
    }
    if odds.busy {
        for line in wrap("Además trabaja: solo le queda parte del día.", 44) {
            say(line, Tone::Muted);
        }
    }
    say("Cómo se aprende:".into(), Tone::Accent);
    for lesson in [
        "Jugar enseña a recolectar y a pescar; las tareas y el trabajo, a hacer recados; ayudar y convivir, a pedir.",
        "También se aprende de quien sabe en casa y, sobre todo, saliendo a buscar. Lo que no se usa se olvida.",
    ] {
        for line in wrap(lesson, 44) {
            say(line, Tone::Plain);
        }
    }
    for line in wrap(
        "Quien come menos de 4 días de cada 10 acaba muriendo de hambre.",
        44,
    ) {
        say(line, Tone::Muted);
    }
}

/// What to do if left with nobody grown at home. Only matters while young.
fn shelter(sheet: &mut Sheet, world: &World, person: usize) {
    let campaign = world.campaign().expect("checked by the caller");
    if world.person(person).age(world.month()) >= 16 {
        return;
    }
    let chosen = campaign.would_live_alone(person);
    sheet
        .left
        .push(Item::Heading("Si se queda sin nadie".into()));
    for (choice, picked, lead, text) in [
        (Fend::AsTheyAre, None, "Según su carácter", "como los demás"),
        (
            Fend::TakenIn,
            Some(false),
            "Dejar que le acojan",
            "familia, vecinos o el pueblo",
        ),
        (
            Fend::Alone,
            Some(true),
            "Vivir por su cuenta",
            "desde los 10; más hambre",
        ),
    ] {
        sheet.left.push(Item::Row {
            lead: lead.into(),
            text: text.into(),
            action: Action::Run(Command::Fend(person, choice)),
            selected: chosen == picked,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, View};
    use strata_sim::campaign::{CampaignOptions, Difficulty, WAYS};

    fn open(age: u32) -> (World, usize, View) {
        let options = CampaignOptions {
            survival: true,
            refuge: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        world.advance_day();
        let month = world.month();
        let mut people = world.residents(0);
        let id = people
            .find(|&id| world.person(id).age(month) == age)
            .unwrap();
        drop(people);
        world.follow(id).unwrap();
        let mut view = View::new(Kind::Life, 0);
        view.press(Action::Fend, &Sheet::default());
        (world, id, view)
    }

    fn rows(sheet: &Sheet) -> Vec<(String, Action, bool)> {
        let rows = sheet.left.iter().filter_map(|item| match item {
            Item::Row {
                lead,
                action,
                selected,
                ..
            } => Some((lead.clone(), *action, *selected)),
            _ => None,
        });
        rows.collect()
    }

    #[test]
    fn the_page_shows_the_four_ways_and_the_choice_of_a_child() {
        let (mut world, id, mut view) = open(11);
        assert_eq!(rows(&view.sheet(&world)).len(), WAYS + 3);
        let command = Command::Fend(id, Fend::Way(1));
        assert!(rows(&view.sheet(&world))
            .iter()
            .any(|row| row.1 == Action::Run(command)));
        assert!(view.run(&mut world, command));
        assert!(view.run(&mut world, Command::Fend(id, Fend::Alone)));
        let picked: Vec<_> = rows(&view.sheet(&world))
            .into_iter()
            .filter(|row| row.2)
            .collect();
        assert_eq!(picked.len(), 2);
        assert!(picked[0].0.starts_with("pescar") && picked[1].0 == "Vivir por su cuenta");
    }

    #[test]
    fn the_reasons_shown_add_up_to_the_days_shown() {
        let (world, id, view) = open(30);
        let sheet = view.sheet(&world);
        assert_eq!(rows(&sheet).len(), WAYS);
        let odds = world.campaign().unwrap().survival_way(&world, id);
        let shown = format!("{} % · sabe", odds.permille / 10);
        assert!(sheet.words().iter().any(|word| word.contains(&shown)));
        assert!(sheet.words().iter().any(|word| word.contains("De partida")));
        // What the player can do beforehand is on the page too.
        let learning = |word: &String| word.contains("Cómo se aprende");
        assert!(sheet.words().iter().any(learning));
    }

    #[test]
    fn a_child_with_no_bread_is_told_what_can_be_done() {
        // Nobody is followed until then, so nothing waits for an answer.
        let options = CampaignOptions::GAME;
        let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
        world.advance_day();
        let hungry = |world: &World| {
            let campaign = world.campaign().unwrap();
            let child = |id: &usize| (5..16).contains(&world.person(*id).age(world.month()));
            let all = (0..5).flat_map(|town| world.residents(town).collect::<Vec<_>>());
            all.filter(child).find(|&id| campaign.must_fend(world, id))
        };
        let id = loop {
            assert!(
                world.month() < 20 * 12,
                "no child went without in twenty years"
            );
            if let Some(id) = hungry(&world) {
                break id;
            }
            world.advance_day();
        };
        world.follow(id).unwrap();
        let mut view = View::new(Kind::Life, 0);
        let words = |view: &View, world: &World| view.sheet(world).words().join("|");
        let page = words(&view, &world);
        assert!(page.contains("Sin pan en casa, sale a "), "{page}");
        assert!(page.contains("Puedes elegir tú cómo"), "{page}");

        assert!(view.run(&mut world, Command::Fend(id, Fend::Way(2))));
        let page = words(&view, &world);
        assert!(page.contains("sale a hacer recados: "), "{page}");
        assert!(page.contains("Lo elegiste tú"), "{page}");

        // Somebody with bread at home is told nothing.
        let campaign = world.campaign().unwrap();
        let mut others = (0..5).flat_map(|town| world.residents(town).collect::<Vec<_>>());
        let fed = others.find(|&id| !campaign.must_fend(&world, id)).unwrap();
        assert_eq!(notice(&world, fed), None);
    }

    #[test]
    fn a_game_without_these_rules_has_no_page() {
        let world = World::new_seeded_campaign(
            3,
            1_100,
            Difficulty::Gentle,
            CampaignOptions {
                survival: false,
                refuge: false,
                ..CampaignOptions::GAME
            },
        );
        assert!(button(&world, 0).is_none());
    }
}
