//! Un momento: la vida seguida está ante algo que el mundo decide solo por los demás. Es la carta de
//! decisión (`card.rs`) con otra salida: dejar que decida el carácter, esta vez o siempre.
use strata_sim::campaign::{Card, MomentKind};
use strata_sim::demo_world::World;

use crate::command::Command;
use crate::sheet::{Action, Sheet};

/// How the panels call a kind of moment.
pub fn name(kind: MomentKind) -> &'static str {
    match kind {
        MomentKind::Temptation => "tentaciones",
        MomentKind::Match => "bodas",
        MomentKind::Promotion => "ascensos",
        MomentKind::FirstTrade => "primer oficio",
        MomentKind::Accusation => "acusaciones",
        MomentKind::Levy => "gravamen",
        MomentKind::Plea => "vecinos",
        MomentKind::Leaving => "marcharse",
        MomentKind::Rising => "alzamientos",
        MomentKind::Visit => "visitas",
        MomentKind::Deal => "compras y ventas",
        MomentKind::Rent => "alquileres",
        MomentKind::Shop => "taller",
        MomentKind::Custom => "costumbres",
        MomentKind::SickParent => "enfermedad en casa",
        MomentKind::Blamed => "culpas ajenas",
        MomentKind::Dare => "retos",
        MomentKind::Bully => "burlas",
        MomentKind::Goodbye => "despedidas",
    }
}

pub fn sheet(world: &World, card: &Card) -> Sheet {
    let person = card.person;
    let mut sheet = crate::card::face(world, card, |option| Command::Answer(person, Some(option)));
    sheet.buttons.push((
        format!("Que decida {}", world.person(person).name(person)),
        Action::Run(Command::Answer(person, None)),
    ));
    // A first trade is chosen once: there is no «always» to leave to character.
    let kind = world
        .moment_kind(person)
        .filter(|&kind| kind != MomentKind::FirstTrade);
    if let Some(kind) = kind {
        sheet.buttons.push((
            "Que lo decida siempre".into(),
            Action::Run(Command::Delegate(person, kind, true)),
        ));
    }
    sheet
}

/// The buttons that take back the kinds left to character.
pub fn taken_back(world: &World, person: usize) -> Vec<(String, Action)> {
    MomentKind::ALL
        .into_iter()
        .chain(MomentKind::YOUNG)
        .filter(|&kind| {
            world
                .campaign()
                .is_some_and(|campaign| campaign.delegated(kind))
        })
        .map(|kind| {
            (
                format!("Volver a decidir · {}", name(kind)),
                Action::Run(Command::Delegate(person, kind, false)),
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Item, Kind, View};
    use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};

    /// A followed young adult with a match waiting.
    fn asked() -> (World, usize) {
        asked_about(MomentKind::Match)
    }

    /// A followed young adult with a moment of this kind waiting.
    fn asked_about(kind: MomentKind) -> (World, usize) {
        let options = CampaignOptions {
            choices: true,
            surprises: kind != MomentKind::Match,
            // (The islands as they were when these moments were looked for, before the catch
            // had owners: with it nobody is accused on the first eight.)
            fish_trade: false,
            ..CampaignOptions::GAME
        };
        for seed in 1..=8 {
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            let id = world
                .residents(0)
                .find(|&id| (18..25).contains(&world.person(id).age(0)))
                .unwrap();
            world.follow(id).unwrap();
            for _ in 0..40 * 336 {
                if world.moment_kind(id) == Some(kind) {
                    return (world, id);
                }
                if !world.alive(id) {
                    break;
                }
                world.advance_day();
            }
        }
        panic!("never asked");
    }

    fn order(sheet: &Sheet, label: &str) -> Command {
        let rows = sheet.left.iter().filter_map(|item| match item {
            Item::Row { lead, action, .. } => Some((lead, *action)),
            _ => None,
        });
        let buttons = sheet.buttons.iter().map(|(text, action)| (text, *action));
        let found = rows.chain(buttons).find(|(text, _)| *text == label);
        match found {
            Some((_, Action::Run(command))) => command,
            other => panic!("{label}: {other:?}"),
        }
    }

    #[test]
    fn a_moment_offers_the_character() {
        let (mut world, id) = asked();
        let name = world.person(id).name(id);
        let mut view = View::new(Kind::Life, 0);
        let life = view.sheet(&world);
        assert_eq!(life.buttons[0], ("Decisión pendiente".into(), Action::Card));
        view.press(Action::Card, &life);
        let sheet = view.sheet(&world);
        assert_eq!(sheet.title, format!("Decisión · {name}"));
        assert_eq!(order(&sheet, "Casarse"), Command::Answer(id, Some(0)));
        assert_eq!(order(&sheet, "Rechazar"), Command::Answer(id, Some(2)));
        assert!(!sheet
            .buttons
            .iter()
            .any(|(text, _)| text == "Decidir luego"));
        let alone = order(&sheet, &format!("Que decida {name}"));
        assert_eq!(alone, Command::Answer(id, None));
        assert!(view.run(&mut world, alone));
        assert!(world.moment(id).is_none());
        assert_eq!(view.draft, crate::life::Draft::default());
    }

    /// A paragraph takes the width of the panel; the panel can only put a line under another.
    #[test]
    fn what_a_card_says_is_not_cut_into_lines() {
        let (world, id) = asked();
        let card = world.moment(id).unwrap();
        let sheet = sheet(&world, &card);
        let says = |items: &[Item], text: &str| {
            let mut items = items.iter();
            items.any(|item| matches!(item, Item::Line(line, _) if line == text))
        };
        assert!(card.situation.chars().count() > 44);
        assert!(says(&sheet.left, &card.situation));
        assert!(says(&sheet.right, &format!("«{}»", card.gut)));
        assert!(card.advice.is_none_or(|word| says(&sheet.right, &word)));
        // Marrying is for the family.
        let served = "Casarse · riesgo bajo · sirve a la familia";
        assert!(says(&sheet.right, served), "{:?}", sheet.right);
    }

    #[test]
    fn a_kind_can_be_left_for_good_and_taken_back() {
        let (mut world, id) = asked();
        let mut view = View::new(Kind::Life, 0);
        view.press(Action::Card, &Sheet::default());
        let always = order(&view.sheet(&world), "Que lo decida siempre");
        assert_eq!(always, Command::Delegate(id, MomentKind::Match, true));
        assert!(view.run(&mut world, always));
        assert!(world.moment(id).is_none());
        let back = order(&view.sheet(&world), "Volver a decidir · bodas");
        assert!(view.run(&mut world, back));
        assert!(!world.campaign().unwrap().delegated(MomentKind::Match));
    }

    /// A child brought up at work is asked their first trade, once and never «siempre».
    #[test]
    fn a_first_trade_is_a_card_that_nobody_leaves_to_character_for_ever() {
        let options = CampaignOptions {
            choices: true,
            childhood: true,
            ..CampaignOptions::GAME
        };
        for seed in 1..=8 {
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            let id = world
                .residents(0)
                .find(|&id| world.person(id).age(0) == 15)
                .unwrap();
            world.follow(id).unwrap();
            for _ in 0..2 * 336 {
                if world.moment_kind(id) == Some(MomentKind::FirstTrade) {
                    let mut view = View::new(Kind::Life, 0);
                    view.press(Action::Card, &Sheet::default());
                    let sheet = view.sheet(&world);
                    assert_eq!(sheet.buttons.len(), 1, "{:?}", sheet.buttons);
                    let other = order(&sheet, "Probar otra cosa");
                    let told = other.run(&mut world).unwrap();
                    assert!(told.contains("eligió oficio"), "{told}");
                    assert!(world.moment(id).is_none());
                    return;
                }
                world.advance_day();
            }
        }
        panic!("never asked");
    }

    #[test]
    fn every_kind_left_to_character_can_be_taken_back_by_its_name() {
        let options = CampaignOptions {
            choices: true,
            promotions: true,
            surprises: true,
            childhood: true,
            childhood_surprises: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, options);
        let id = world.residents(0).next().unwrap();
        world.follow(id).unwrap();
        let every = || MomentKind::ALL.into_iter().chain(MomentKind::YOUNG);
        for kind in every() {
            world.delegate(id, kind, true).unwrap();
        }
        let sheet = View::new(Kind::Life, 0).sheet(&world);
        let back = |(text, _): &&(String, Action)| text.starts_with("Volver a decidir");
        assert_eq!(sheet.buttons.iter().filter(back).count(), MomentKind::COUNT);
        for kind in every() {
            // The first button of a name: were it shared, it would take back another kind.
            let label = format!("Volver a decidir · {}", name(kind));
            assert_eq!(order(&sheet, &label), Command::Delegate(id, kind, false));
        }
    }

    #[test]
    fn an_answer_says_what_came_of_it() {
        for (option, word) in [
            (0, "se casaron"),
            (1, "prefirió esperar"),
            (2, "no quiso casarse"),
        ] {
            let (mut world, id) = asked();
            let told = Command::Answer(id, Some(option)).run(&mut world).unwrap();
            // What anybody feels about it is told after it.
            let mut events = world.campaign().unwrap().events();
            let last = events.rfind(|event| event.kind != EventKind::Feeling);
            let last = last.unwrap();
            assert_eq!(told, last.text);
            assert!(told.contains(word) || option == 0, "{told}");
        }
    }

    #[test]
    fn an_answer_that_leaves_no_event_says_what_was_chosen() {
        let (mut world, id) = asked_about(MomentKind::Accusation);
        // With the last answer of an evening the day is judged, and what somebody feels about it is told.
        let count = |world: &World| {
            let events = world.campaign().unwrap().events();
            let others = events.filter(|event| event.kind != EventKind::Feeling);
            others.count()
        };
        let events = count(&world);
        let told = Command::Answer(id, Some(0)).run(&mut world).unwrap();
        assert_eq!(told, "Elegiste «Callar».");
        assert_eq!(count(&world), events);
    }

    /// Someone who heads a post and whose home leaves: they are told they moved, not that they left
    /// the post, which comes after it.
    #[test]
    fn whoever_leaves_with_a_post_is_told_that_they_left() {
        let options = CampaignOptions {
            choices: true,
            surprises: true,
            hands: true,
            posts: true,
            ..CampaignOptions::GAME
        };
        let mut left = 0;
        for seed in 1..=12 {
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            while world.month() < 40 * 12 && left == 0 {
                if (world.tick() / 24 + 1).is_multiple_of(28) {
                    if let Some(id) = leader_of_a_departure(&world) {
                        left += usize::from(leaves_with_a_post(world.clone(), id));
                    }
                }
                world.advance_day();
            }
        }
        assert!(left > 0, "nobody left with a post");
    }

    /// The first grown-up of a home that a copy of the island sees leave tonight.
    fn leader_of_a_departure(world: &World) -> Option<usize> {
        let before = world.campaign()?.events().count();
        let mut night = world.clone();
        night.advance_day();
        let mut told = night.campaign()?.events().skip(before);
        let gone = told.find(|event| event.text.contains(" emigra de "))?;
        let id = gone.actors[0];
        (world.alive(id) && world.person(id).age(world.month()) >= 18).then_some(id)
    }

    /// Whether this home, its leader now at the head of a post, was asked and left.
    fn leaves_with_a_post(mut world: World, id: usize) -> bool {
        let town = world.person(id).town;
        let named = strata_sim::campaign::Post::ALL
            .into_iter()
            .any(|post| world.name_to_post(town, post, id).is_ok());
        world.follow(id).unwrap();
        world.advance_day();
        if !named || world.moment_kind(id) != Some(MomentKind::Leaving) {
            return false;
        }
        let before = world.campaign().unwrap().events().count();
        let told = Command::Answer(id, Some(0)).run(&mut world).unwrap();
        let after = world.campaign().unwrap().events().skip(before);
        let texts: Vec<&str> = after.map(|event| event.text.as_str()).collect();
        if texts.len() < 2 {
            return false;
        }
        assert!(told.contains(" emigra de "), "{told} {texts:?}");
        true
    }

    /// Someone followed who gives a seat, or is offered one.
    #[test]
    fn a_promotion_is_answered_on_its_card_and_life_says_who_decides() {
        let options = CampaignOptions {
            choices: true,
            promotions: true,
            ..CampaignOptions::GAME
        };
        for seed in 1..=8 {
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            for _ in 0..40 {
                world.advance_day();
            }
            let campaign = world.campaign().unwrap();
            let rank = |id: usize| campaign.job(id).map_or(0, |job| job.rank);
            let id = world
                .residents(0)
                .filter(|&id| world.person(id).age(0) < 45)
                .max_by_key(|&id| (rank(id), std::cmp::Reverse(id)))
                .unwrap();
            let below = world.residents(0).find(|&id| rank(id) == 2).unwrap();
            let view = View::new(Kind::Life, 0);
            world.follow(below).unwrap();
            let lines = view.sheet(&world).right;
            let said = lines.iter().any(
                |item| matches!(item, Item::Line(text, _) if text.contains("Su ascenso lo decide")),
            );
            assert!(said, "{lines:?}");
            world.follow(id).unwrap();
            for _ in 0..15 * 336 {
                if world.moment_kind(id) == Some(MomentKind::Promotion) {
                    let mut view = View::new(Kind::Life, 0);
                    view.press(Action::Card, &Sheet::default());
                    let sheet = view.sheet(&world);
                    let options = world.moment(id).unwrap().options;
                    let last = options.len() - 1;
                    let answer = order(&sheet, options[last].label);
                    assert_eq!(answer, Command::Answer(id, Some(last)));
                    assert!(view.run(&mut world, answer));
                    return;
                }
                if !world.alive(id) {
                    break;
                }
                world.advance_day();
            }
        }
        panic!("never asked");
    }
}
