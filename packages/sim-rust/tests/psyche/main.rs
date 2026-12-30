//! The inner life of every resident (`campaign/psyche.rs`): off by default. What a save says of it
//! is in `saves.rs`.
mod saves;

use strata_sim::campaign::{
    CampaignOptions, Crisis, Difficulty, Disposition, Event, EventKind, Feeling, InnerNews,
};
use strata_sim::demo_world::World;
use strata_sim::replay::{self, Fidelity};
use strata_sim::rule_files;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    psyche: true,
    ..CampaignOptions::GAME
};

fn new_game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(mut world: World, days: u32) -> World {
    for _ in 0..days {
        world.advance_day();
    }
    world
}

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    live(new_game(seed, options), years * DAYS)
}

#[test]
fn the_layer_is_off_in_the_game_and_in_all() {
    const { assert!(!CampaignOptions::GAME.psyche && !CampaignOptions::ALL.psyche) };
    let world = new_game(1, CampaignOptions::GAME);
    assert!(!world.campaign().unwrap().psyche_enabled());
    let world = new_game(1, ON);
    assert!(world.campaign().unwrap().psyche_enabled());
}

#[test]
fn without_the_layer_nobody_has_a_mind() {
    let world = game(3, 1, CampaignOptions::GAME);
    let campaign = world.campaign().unwrap();
    assert!(world.people().all(|(id, _)| campaign.mind(id).is_none()));
}

/// Founders from the first day, and every child as soon as it is born.
#[test]
fn everyone_has_a_mind_from_their_first_day() {
    let mut world = new_game(5, ON);
    let founders = world.people().count();
    assert_eq!(founders, 1_100);
    for day in 0..2 * DAYS {
        let campaign = world.campaign().unwrap();
        for (id, _) in world.people() {
            assert!(campaign.mind(id).is_some(), "person {id}, day {day}");
        }
        assert!(campaign.mind(founders + world.births() as usize).is_none());
        world.advance_day();
    }
    assert!(world.births() > 0);
    let world = live(world, 28 * DAYS);
    let campaign = world.campaign().unwrap();
    for (id, _) in world.people() {
        let mind = campaign.mind(id).unwrap();
        assert!(mind.stress <= 1_000);
        assert!(mind.memories.len() <= 12);
        assert!(mind.memories.iter().all(|memory| memory.weight > 0));
    }
    let remembering = |id: &usize| !campaign.mind(*id).unwrap().memories.is_empty();
    assert!(world.people().map(|(id, _)| id).any(|id| remembering(&id)));
    let felt = |feeling: Feeling| {
        let of = |id| campaign.mind(id).unwrap().feelings[feeling as usize];
        world.people().filter(|&(id, _)| of(id) > 0).count()
    };
    for feeling in [Feeling::Joy, Feeling::Grief, Feeling::Fear, Feeling::Hope] {
        assert!(felt(feeling) > 0, "nobody feels {}", feeling.key());
    }
}

/// A chartered town's people come from the towns that exist: they bring their minds with them.
#[test]
fn the_people_of_a_chartered_town_have_a_mind() {
    let mut world = new_game(
        42,
        CampaignOptions {
            charters: true,
            ..ON
        },
    );
    while world.campaign().unwrap().charters().is_empty() {
        assert!(!world.finished(), "no charter in a century");
        world.advance_day();
    }
    let world = live(world, DAYS);
    let campaign = world.campaign().unwrap();
    let town = campaign.charters()[0].town;
    assert!(world.people().any(|(_, person)| person.town == town));
    for (id, _) in world.people() {
        assert!(campaign.mind(id).is_some(), "person {id}");
    }
}

fn same_minds(one: &World, other: &World) -> bool {
    let (a, b) = (one.campaign().unwrap(), other.campaign().unwrap());
    one.people().all(|(id, _)| a.mind(id) == b.mind(id))
}

/// People choose other weeks, so the harvests are others; but the sky and the fields throw the same
/// dice. (That neither judging a day nor beginning a week takes a roll is a unit test of the layer,
/// `tests/bends.rs`.)
#[test]
fn the_layer_rolls_no_dice() {
    let (with, without) = (game(9, 3, ON), game(9, 3, CampaignOptions::GAME));
    let of = |world: &World, kind: EventKind| -> Vec<(u32, Option<usize>, String)> {
        let events = world.campaign().unwrap().events();
        let told = events.filter(|event| event.kind == kind);
        // Of a harvest, only the weather it had: "con clima al 99 %".
        let sky = |text: &str| {
            let said = text.split_once("con clima al ");
            said.map_or(text, |(_, rest)| rest.split_once('.').unwrap().0)
                .to_owned()
        };
        told.map(|event| (event.day, event.town, sky(&event.text)))
            .collect()
    };
    for kind in [EventKind::Weather, EventKind::Harvest] {
        assert!(!of(&without, kind).is_empty(), "{kind:?}");
        assert_eq!(of(&with, kind), of(&without, kind), "{kind:?}");
    }
}

/// The same game twice, and the game its save replays, end in the same island and the same minds.
/// Beside the layers that let people decide: a followed life whose moments are answered between
/// days, households that feel their hunger together, and credit.
#[test]
fn a_game_with_the_layer_repeats_itself() {
    let lived = || {
        let options = CampaignOptions {
            choices: true,
            necessity: true,
            credit: true,
            ..ON
        };
        let mut world = new_game(9, options);
        let mut answered = 0;
        for _ in 0..12 * DAYS {
            let campaign = world.campaign().unwrap();
            if campaign.followed().is_none_or(|id| !world.alive(id)) {
                let month = world.month();
                let young = world
                    .residents(0)
                    .find(|&id| (18..25).contains(&world.person(id).age(month)))
                    .unwrap();
                world.follow(young).unwrap();
            }
            let id = world.campaign().unwrap().followed().unwrap();
            while world.moment(id).is_some() {
                // Whoever cannot pay does what character says.
                if world.answer(id, Some(0)).is_err() {
                    world.answer(id, None).unwrap();
                }
                answered += 1;
            }
            world.advance_day();
        }
        assert!(answered > 0, "nothing was decided between days");
        world
    };
    let (world, again) = (lived(), lived());
    assert_eq!(replay::state_digest(&world), replay::state_digest(&again));
    assert!(same_minds(&world, &again));
    let (back, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, Fidelity::Verified);
    assert_eq!(replay::state_digest(&back), replay::state_digest(&world));
    assert!(same_minds(&world, &back));
}

/// What people remember changes what they think of each other, and so whom they meet: the layer
/// does something.
#[test]
fn the_layer_changes_the_island() {
    let (with, without) = (game(9, 5, ON), game(9, 5, CampaignOptions::GAME));
    assert_ne!(replay::state_digest(&with), replay::state_digest(&without));
    let campaign = with.campaign().unwrap();
    let explained = with.people().any(|(id, _)| {
        let life = campaign.life(id).unwrap();
        let mut peers = life.opinions.iter().map(|&(peer, _)| peer);
        peers.any(|peer| campaign.opinion_reason(id, peer).is_some())
    });
    assert!(explained, "no opinion has a reason");
}

#[test]
fn every_feeling_event_has_a_cause() {
    // Between these two islands every kind of crisis comes, in time for stories of collapses to end.
    let mut seen = [false; Crisis::ALL.len()];
    for seed in [42, 7] {
        let came = causes_of_what_is_felt(seed);
        seen.iter_mut()
            .zip(came)
            .for_each(|(seen, came)| *seen |= came);
    }
    use Crisis::{Acceptance, Collapse, GivingUp, Hardening, TurnToGod, Vow};
    for kind in [Collapse, TurnToGod, Vow, GivingUp, Acceptance, Hardening] {
        assert!(seen[kind as usize], "{kind:?}");
    }
}

/// Sixty years of an island in which each of these events has its cause; the crises that came.
fn causes_of_what_is_felt(seed: u32) -> [bool; Crisis::ALL.len()] {
    let world = game(seed, 60, ON);
    let campaign = world.campaign().unwrap();
    let of = |kind: fn(InnerNews) -> bool| -> Vec<_> {
        let marked = |event: &&Event| campaign.inner_news(event.id).is_some_and(kind);
        campaign.events().filter(marked).collect()
    };
    let changes = of(|news| news == InnerNews::Change);
    let crises = of(|news| matches!(news, InnerNews::Crisis(_)));
    let mourned = of(|news| matches!(news, InnerNews::Mourning | InnerNews::Stayed));
    assert!(!changes.is_empty() && !crises.is_empty() && !mourned.is_empty());
    // Every one of them is marked, and nothing else is.
    let told = campaign.events();
    let told = told
        .filter(|event| event.kind == EventKind::Feeling)
        .count();
    assert_eq!(changes.len() + crises.len() + mourned.len(), told);
    assert!(changes
        .iter()
        .all(|event| event.text.contains(" se ha vuelto ")));
    for event in &mourned {
        let cause = campaign.event(event.cause.expect("a cause")).unwrap();
        assert!(cause.id < event.id, "{}", event.text);
        assert_eq!((event.kind, event.actors.len()), (EventKind::Feeling, 2));
    }
    for event in &changes {
        let cause = event.cause.expect("a cause");
        assert!(cause < event.id && campaign.event(cause).unwrap().day == event.day);
        assert_eq!(event.actors.len(), 1);
    }
    // A crisis comes from something they remember, perhaps from long ago, that moved them.
    let mut seen = [false; Crisis::ALL.len()];
    for event in &crises {
        let cause = campaign.event(event.cause.expect("a cause")).unwrap();
        assert!(cause.id < event.id && cause.kind != EventKind::Feeling);
        let kind = campaign.crisis_told(event.id).expect("a crisis");
        let with = matches!(kind, Crisis::Vow | Crisis::Reconciliation);
        assert_eq!(event.actors.len(), 1 + usize::from(with), "{kind:?}");
        seen[kind as usize] = true;
    }
    for (id, _) in world.people() {
        if let Some((_, event)) = campaign.mind(id).unwrap().crisis {
            assert!(crises
                .iter()
                .any(|told| told.id == event && told.actors[0] == id));
        }
    }
    seen
}

#[test]
fn people_are_born_different() {
    let world = new_game(5, ON);
    let campaign = world.campaign().unwrap();
    for disposition in Disposition::ALL {
        let of = |id| campaign.mind(id).unwrap().born[disposition as usize];
        let levels = || world.people().map(|(id, _)| of(id));
        let (low, high) = (levels().min().unwrap(), levels().max().unwrap());
        assert!(
            low < 100 && high > 156,
            "{}: {low}-{high}",
            disposition.key()
        );
    }
}

#[test]
fn dispositions_and_feelings_have_a_key_and_a_spanish_name() {
    assert_eq!(Disposition::SelfEsteem.key(), "selfEsteem");
    assert_eq!(
        Disposition::ALL.map(Disposition::name)[..3],
        ["ambición", "amor propio", "disciplina"]
    );
    assert_eq!(Disposition::Honour.name(), "honra");
    assert_eq!(Feeling::Loneliness.key(), "loneliness");
    assert_eq!(
        Feeling::ALL.map(Feeling::name)[..3],
        ["alegría", "duelo", "miedo"]
    );
    assert_eq!(Feeling::Loneliness.name(), "soledad");
}

#[test]
fn the_data_file_is_listed() {
    assert!(rule_files::FILES
        .iter()
        .any(|(name, _)| *name == "data/people/psyche.json"));
}
