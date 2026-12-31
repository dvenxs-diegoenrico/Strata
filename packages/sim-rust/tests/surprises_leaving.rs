//! Homes about to leave a town in crisis (`moments/leaving.rs`, option `surprises`) as whole
//! islands bring them.
use std::collections::BTreeSet;
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const MONTH: u32 = 28;
const LEAVING: usize = MomentKind::Leaving as usize;
const GO: usize = 0;
const STAY: usize = 1;
const CHOICES: CampaignOptions = CampaignOptions {
    choices: true,
    // These islands and digests are of the game before credit, drive, hands, goods, era steps, ties,
    // the grain layers, the land and office careers, remembrance and daily bread joined it (PROGRESS.md, 2026-12-28).
    credit: false,
    temper: false,
    provision: false,
    drive: false,
    goods: false,
    hands: false,
    posts: false,
    ties: false,
    survival: false,
    refuge: false,
    era_steps: false,
    land: false,
    offices: false,
    lore: false,
    remembrance: false,
    daily_bread: false,
    customs: false,
    fame: false,
    // The other layers of decisions, in the game since 2026-12-29, are not what is tried here; each
    // digest and island below is of the game without them.
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    holdings: false,
    // The island as it was before 2026-12-30, when towns began to charter others, rulers to strike
    // coin and eras to bring their own laws.
    charters: false,
    districts: false,
    mint: false,
    era_rules: false,
    // Nor had anybody an inner life.
    psyche: false,
    ..CampaignOptions::GAME
};
const ON: CampaignOptions = CampaignOptions {
    surprises: true,
    ..CHOICES
};

/// Island 4, where droughts come early and often.
fn island(options: CampaignOptions) -> World {
    World::new_seeded_campaign(4, 1_100, Difficulty::Gentle, options)
}

fn count(world: &World) -> usize {
    world.campaign().unwrap().events().count()
}

fn coins(world: &World) -> u64 {
    world.campaign().unwrap().total_coins()
}

/// The homes that went or stayed since event `from`: who is at their head and what they did.
fn leavings(world: &World, from: usize) -> Vec<(usize, usize)> {
    let events = world.campaign().unwrap().events().skip(from);
    events
        .filter_map(|event| {
            let option = match event.kind {
                EventKind::Relocation if event.text.contains(" emigra de ") => GO,
                EventKind::Choice if event.text.contains(" se queda en ") => STAY,
                _ => return None,
            };
            Some((event.actors[0], option))
        })
        .collect()
}

/// What leaving can change, but for the order in which an evening tells it.
fn outcome(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let people: Vec<_> = world
        .people()
        .map(|(id, person)| {
            let life = campaign.life(id).unwrap();
            let home = campaign.household(life.household).unwrap();
            (
                (person.town, home.town, home.coins),
                campaign.standing(id),
                life.opinions.clone(),
            )
        })
        .collect();
    let mut told: Vec<_> = campaign.events().map(|e| (e.day, e.text.clone())).collect();
    told.sort();
    let totals = campaign.migration_totals();
    (people, world.towns().to_vec(), totals, told)
}

/// Lives to the last day of each month, and hands over the eve and the evening of those when a
/// home was about to leave, until `done` says so.
fn each_month(world: &mut World, months: u32, mut done: impl FnMut(&World, &World) -> bool) {
    while world.month() < months {
        while !(world.tick() / 24 + 1).is_multiple_of(MONTH) {
            world.advance_day();
        }
        let eve = world.clone();
        world.advance_day();
        if !leavings(world, count(&eve)).is_empty() && done(&eve, world) {
            return;
        }
    }
}

/// The eve with this life followed and everything but leaving left to character.
fn seat(eve: &World, id: usize) -> World {
    let mut seat = eve.clone();
    seat.follow(id).unwrap();
    for kind in seat.campaign().unwrap().moment_kinds() {
        if kind != MomentKind::Leaving {
            seat.delegate(id, kind, true).unwrap();
        }
    }
    seat
}

/// Each home of thirty-three years with whoever is at its head followed: the answer the resident
/// gave leaves the same island that evening and a month later.
#[test]
fn an_answer_does_what_the_resident_did() {
    let mut world = island(ON);
    let total = coins(&world);
    let mut answered = [0; 2];
    each_month(&mut world, 33 * 12, |eve, evening| {
        let mut later = evening.clone();
        for _ in 1..MONTH {
            later.advance_day();
        }
        for (head, option) in leavings(evening, count(eve)) {
            let mut seat = seat(eve, head);
            seat.advance_day();
            if eve.person(head).age(eve.month()) < 16 {
                // Children left alone go as character says, whoever is followed.
                assert_eq!(seat.moment_kind(head), None);
                assert_eq!(outcome(&seat), outcome(evening), "{head}");
                continue;
            }
            assert_eq!(seat.moment_kind(head), Some(MomentKind::Leaving));
            seat.answer(head, Some(option)).unwrap();
            assert_eq!(outcome(&seat), outcome(evening), "{head}");
            for _ in 1..MONTH {
                seat.advance_day();
            }
            assert_eq!(outcome(&seat), outcome(&later), "{head}");
            answered[option] += 1;
        }
        false
    });
    assert_eq!(coins(&world), total);
    assert!(answered[GO] >= 15 && answered[STAY] > 0, "{answered:?}");
    assert!(answered[STAY] < answered[GO], "{answered:?}");
}

/// What an evening leaves by the next one, whichever day each thing was told.
fn settled(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let people: Vec<_> = world
        .people()
        .map(|(id, person)| {
            let life = campaign.life(id).unwrap();
            let home = campaign.household(life.household).unwrap();
            let mut mates = home.members.clone();
            mates.sort_unstable();
            ((person.town, home.town), person.partner, mates)
        })
        .collect();
    let mut left: Vec<_> = campaign
        .events()
        .filter(|e| matches!(e.kind, EventKind::Relocation | EventKind::Marriage))
        .map(|e| e.text.clone())
        .collect();
    left.sort();
    (people, campaign.migration_totals(), left)
}

/// The lives that had a part in what a day told, or in what it told of the homes that left.
fn lives_of(eve: &World, evening: &World, of_those_who_left: bool) -> BTreeSet<usize> {
    let events = || evening.campaign().unwrap().events().skip(count(eve));
    let gone: BTreeSet<usize> = events()
        .filter(|event| event.kind == EventKind::Relocation)
        .flat_map(|event| event.actors.to_vec())
        .collect();
    events()
        .filter(|event| event.kind != EventKind::Relocation)
        .filter(|event| !of_those_who_left || event.actors.iter().any(|id| gone.contains(id)))
        .flat_map(|event| event.actors.to_vec())
        .filter(|&id| eve.alive(id))
        .collect()
}

/// Each of those lives is followed in turn and asked about everything. Character's own answers
/// leave everyone where they were, and a home that somebody waits for leaves at dawn. Not checked,
/// for it is not always so: an adult with no living parent whom a wedding decided a day late
/// leaves behind may end in another home than after a resident's (`matches.rs`). None does here.
///
/// Counts the lives asked, those with a home awaited and those with whom another home left.
fn ask_everything(seed: u32, months: u32, of_those_who_left: bool) -> [u32; 3] {
    let (mut asked, mut awaited, mut others) = (0, 0, 0);
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
    let mut saved = false;
    each_month(&mut world, months, |eve, evening| {
        let mut next = evening.clone();
        next.advance_day();
        let there = settled(&next);
        for id in lives_of(eve, evening, of_those_who_left) {
            let mut seat = eve.clone();
            if seat.follow(id).is_err() {
                continue;
            }
            seat.advance_day();
            let mut kinds = Vec::new();
            while let Some(kind) = seat.moment_kind(id) {
                kinds.push(kind);
                seat.answer(id, None).unwrap();
            }
            asked += u32::from(!kinds.is_empty());
            let still = leavings(&seat, count(eve)).len();
            if still < leavings(evening, count(eve)).len() {
                // The save does not hold it, and it comes back with it.
                if !saved {
                    seat = replay::restore(&replay::encode(&seat)).unwrap();
                    saved = true;
                }
                awaited += 1;
            }
            seat.advance_day();
            let left = |world: &World| {
                let left = leavings(world, count(eve)).into_iter();
                left.collect::<BTreeSet<_>>()
            };
            if left(&seat) == left(&next) {
                assert_eq!(settled(&seat), there, "{id} in {}", eve.month());
            } else {
                // The coin of an answer still to come counts in who is poorest that evening.
                let coin = [
                    MomentKind::Temptation,
                    MomentKind::Match,
                    MomentKind::Accusation,
                    MomentKind::Plea,
                ];
                assert!(
                    kinds.iter().any(|kind| coin.contains(kind)),
                    "{id}: {kinds:?}"
                );
                others += 1;
            }
        }
        false
    });
    [asked, awaited, others]
}

#[test]
fn answers_of_character_leave_these_islands_as_residents_do() {
    // Everyone of thirty-three years on one island, and those around the homes that left in
    // forty-four years of three others, side by side.
    let islands = [
        (4, 33 * 12, false),
        (2, 530, true),
        (8, 530, true),
        (12, 530, true),
    ];
    let lived = islands.map(|(seed, months, of_those_who_left)| {
        std::thread::spawn(move || ask_everything(seed, months, of_those_who_left))
    });
    let lived = lived.map(|island| island.join().unwrap());
    let [asked, awaited, others] =
        [0, 1, 2].map(|i| lived.iter().map(|island| island[i]).sum::<u32>());
    assert!(asked > 100 && awaited >= 5, "{asked} {awaited}");
    assert!(others * 20 < asked, "{others} of {asked}");
}

#[test]
fn an_answer_replays_and_makes_no_coin() {
    let mut world = island(ON);
    let total = coins(&world);
    let mut asked = None;
    each_month(&mut world, 22 * 12, |eve, evening| {
        let (head, _) = leavings(evening, count(eve))[0];
        let mut seat = seat(eve, head);
        seat.advance_day();
        asked = Some((seat, head));
        true
    });
    let (asked, id) = asked.expect("a home about to leave");
    // The question itself comes back with the save.
    let restored = replay::restore(&replay::encode(&asked)).unwrap();
    assert!(asked.moment(id).is_some());
    assert_eq!(restored.moment(id), asked.moment(id));
    for (option, told) in [(GO, " emigra de "), (STAY, " se queda en ")] {
        let mut world = asked.clone();
        world.answer(id, Some(option)).unwrap();
        let last = world.campaign().unwrap().events().next_back().unwrap();
        assert!(last.text.contains(told), "{}", last.text);
        for _ in 0..YEAR {
            world.advance_day();
        }
        assert_eq!(coins(&world), total);
        let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(outcome(&restored), outcome(&world));
    }
}

/// Taken from the rules as they were before anyone was asked.
#[test]
fn without_the_layer_they_leave_as_ever() {
    let mut world = island(CHOICES);
    for _ in 0..22 * YEAR {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let gone = leavings(&world, 0);
    assert!(gone.iter().all(|(_, option)| *option == GO));
    assert_eq!(gone.len(), 16);
    assert_eq!(campaign.choice_totals().asked[LEAVING], 0);
    assert_eq!(replay::state_digest(&world), [3_053_126_227, 1_761_690_469]);
}
