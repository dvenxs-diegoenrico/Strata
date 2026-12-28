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
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    /// A followed young adult with a match waiting.
    fn asked() -> (World, usize) {
        let options = CampaignOptions {
            choices: true,
            ..CampaignOptions::GAME
        };
        for seed in 1..=8 {
            let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
            let id = world
                .residents(0)
                .find(|&id| (18..25).contains(&world.person(id).age(0)))
                .unwrap();
            world.follow(id).unwrap();
            for _ in 0..10 * 336 {
                if world.moment_kind(id) == Some(MomentKind::Match) {
                    return (world, id);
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
    fn an_answer_says_what_came_of_it() {
        for (option, word) in [
            (0, "se casaron"),
            (1, "prefirió esperar"),
            (2, "no quiso casarse"),
        ] {
            let (mut world, id) = asked();
            let told = Command::Answer(id, Some(option)).run(&mut world).unwrap();
            let last = world.campaign().unwrap().events().next_back().unwrap();
            assert_eq!(told, last.text);
            assert!(told.contains(word) || option == 0, "{told}");
        }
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
