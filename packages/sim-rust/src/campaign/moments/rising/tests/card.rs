//! What the card says, and what it does not.
use super::*;

#[test]
fn the_card_says_who_leads_who_rules_and_where_their_group_is() {
    let mut case = risen();
    let name = |id: usize| case.world.people[id].name(id);
    let (leader, ruler, who) = (name(case.war().organizer), name(case.ruler()), case.who);
    let own = name(who);
    let town = TOWN_NAMES[case.town];
    let card = case.world.moment(who).unwrap();
    assert_eq!(
        card.situation,
        format!(
            "{leader} ha levantado a {town} contra el gobierno de {ruler}. \
             {own} es del pueblo, que está con los rebeldes. \
             Quien toma partido puede morir en los combates."
        )
    );
    let shown: Vec<_> = card.options.iter().map(|o| (o.label, o.risk)).collect();
    assert_eq!(
        shown,
        [
            ("Unirse al alzamiento", Risk::High),
            ("Defender al gobierno", Risk::High),
            ("Mantenerse al margen", Risk::Low),
        ]
    );
    assert!(card.options.iter().all(|option| option.blocked.is_none()));
    case.edit().lives[who].values[3] = 255;
    let text = case.world.moment(who).unwrap().situation;
    assert!(text.contains("de los devotos, que están con el gobierno"));
    case.edit().lives[who].values[3] = 0;
    let home = case.campaign().lives[who].household;
    case.edit().homes[home].coins = 1_000_000;
    let text = case.world.moment(who).unwrap().situation;
    assert!(text.contains("de los propietarios, que están con el gobierno"));
}

/// Today's rule lets the ruler lead the people who rise.
#[test]
fn a_ruler_who_leads_does_not_rise_against_themselves() {
    let mut case = risen();
    let (town, leader) = (case.town, case.war().organizer);
    case.edit().seats[town].as_mut().unwrap().ruler = leader;
    let [name, own] = [leader, case.who].map(|id| case.world.people[id].name(id));
    let place = TOWN_NAMES[town];
    let card = case.world.moment(case.who).unwrap();
    assert_eq!(
        card.situation,
        format!(
            "{name} gobierna {place} y se ha puesto al frente de quienes se alzan contra el \
             consejo; el resto del gobierno está con el consejo. \
             {own} es del pueblo, que está con los rebeldes. \
             Quien toma partido puede morir en los combates."
        )
    );
}

#[test]
fn neither_the_card_nor_printing_says_how_it_goes() {
    let base = risen();
    let shown = |case: &Case| {
        let card = case.world.moment(case.who);
        (card.unwrap(), format!("{:?}", case.campaign().moments))
    };
    let before = shown(&base);
    assert!(before.1.contains("Rising"));
    for usual in [JOIN, DEFEND, KEEP_OUT, UNDECLARED] {
        let mut case = base.clone();
        case.edit().moments.waiting[0].usual = usual;
        case.edit().rebellions[0].as_mut().unwrap().momentum = 299;
        case.edit().unrest[0] = 900;
        for id in case.plain(PEOPLE).into_iter().take(30) {
            case.take(id, Stance::Rebels);
        }
        assert_eq!(shown(&case), before);
    }
}

#[test]
fn staying_undeclared_is_no_answer_of_the_card() {
    let mut case = risen();
    assert_eq!(case.answer(UNDECLARED), Err("Opción desconocida."));
    assert!(case.asked() && case.stances().is_empty());
}

#[test]
fn only_the_followed_life_is_told_of() {
    for (option, stance, says) in [
        (JOIN, Stance::Rebels, "se une al alzamiento de"),
        (
            DEFEND,
            Stance::Government,
            "se pone del lado del gobierno en",
        ),
        (
            KEEP_OUT,
            Stance::Out,
            "se mantiene al margen del alzamiento de",
        ),
    ] {
        let mut case = risen();
        let who = case.who;
        let before = case.campaign().events.len();
        case.answer(option).unwrap();
        assert_eq!(case.stances().get(&who), Some(&stance));
        let events = &case.campaign().events[before..];
        assert_eq!(events.len(), 1);
        assert_eq!(
            (events[0].kind, events[0].cause),
            (EventKind::Choice, Some(case.war().event))
        );
        assert_eq!(events[0].actors[..], [who]);
        assert!(events[0].text.contains(says), "{}", events[0].text);
        assert!(!case.campaign().may_blame(who, events[0].id));
    }
    // Residents took sides too, and the town only hears of the rising itself.
    let mut case = eve();
    let before = case.campaign().events.len();
    case.month();
    assert!(case.stances().len() > 1);
    assert_eq!(case.campaign().events.len(), before + 1);
}
