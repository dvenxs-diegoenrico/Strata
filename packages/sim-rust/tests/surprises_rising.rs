//! Risings (`moments/rising.rs`, option `surprises`) as whole islands bring them.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const MONTH: u32 = 28;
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
    // Nor had anybody an inner life, with which hardly anyone rises here.
    psyche: false,
    ..CampaignOptions::GAME
};
const ON: CampaignOptions = CampaignOptions {
    surprises: true,
    ..CHOICES
};

fn island(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn coins(world: &World) -> u64 {
    world.campaign().unwrap().total_coins()
}

fn risings(world: &World) -> u32 {
    world.campaign().unwrap().rebellion_totals().risings
}

/// The eve and the evening of the first rising of an island, and the town.
fn first_rising(seed: u32) -> (World, World, usize) {
    let mut world = island(seed, ON);
    loop {
        live(&mut world, MONTH - 1);
        let eve = world.clone();
        world.advance_day();
        if risings(&world) > 0 {
            let mut towns = 0..world.towns().len();
            let campaign = world.campaign().unwrap();
            let town = towns.find(|&town| campaign.rebellion(town).is_some());
            return (eve, world, town.unwrap());
        }
        assert!(world.month() < 100 * 12, "nobody ever rose");
    }
}

/// The eve with this life followed and everything but risings left to character.
fn seat(eve: &World, id: usize) -> Option<World> {
    let mut seat = eve.clone();
    seat.follow(id).ok()?;
    for kind in seat.campaign().unwrap().moment_kinds() {
        if kind != MomentKind::Rising {
            seat.delegate(id, kind, true).unwrap();
        }
    }
    Some(seat)
}

/// Everything outsiders can see of people and of the war, but for what the followed life chose.
fn outcome(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let people: Vec<_> = world
        .people()
        .map(|(id, person)| {
            let life = campaign.life(id).unwrap();
            let home = campaign.household(life.household).unwrap();
            let own = (person.town, person.died, life.death);
            (own, home.coins, life.opinions.clone())
        })
        .collect();
    let events = campaign.events();
    let told: Vec<_> = events
        .filter(|event| event.kind != EventKind::Choice)
        .map(|event| {
            // Gossip names a theft by the number of its event, which the choice moves by one.
            let text = event.text.split(" (").next().unwrap_or_default();
            (event.day, text.to_owned())
        })
        .collect();
    (people, campaign.rebellion_totals(), told)
}

/// Every adult of the first town to rise is followed in turn; what their dice said leaves the
/// same island that evening, after each round and when the war is over.
#[test]
fn an_answer_does_what_the_resident_did() {
    let (eve, evening, town) = first_rising(8);
    let mut later = evening.clone();
    let mut steps = vec![outcome(&later)];
    while later.campaign().unwrap().rebellion(town).is_some() {
        live(&mut later, MONTH);
        steps.push(outcome(&later));
    }
    assert!(steps.len() > 2, "over before a round was fought");
    let (mut asked, mut told) = (0, 0);
    for id in evening.residents(town) {
        let Some(mut seat) = seat(&eve, id) else {
            continue;
        };
        seat.advance_day();
        if seat.moment(id).is_none() {
            continue;
        }
        assert_eq!(seat.moment_kind(id), Some(MomentKind::Rising));
        seat.answer(id, None).unwrap();
        asked += 1;
        let last = seat.campaign().unwrap().events().next_back().unwrap();
        told += u32::from(last.kind == EventKind::Choice && last.actors[..] == [id]);
        for (step, there) in steps.iter().enumerate() {
            if step > 0 {
                live(&mut seat, MONTH);
            }
            assert!(outcome(&seat) == *there, "{id} at step {step}");
        }
    }
    // All but who leads and who rules, and most say nothing.
    let adults = evening.residents(town);
    let adults = adults.filter(|&id| evening.person(id).age(evening.month()) >= 16);
    assert_eq!(asked, adults.count() - 2);
    assert!(told > 0 && told < asked as u32 / 3, "{told} of {asked}");
}

#[test]
fn an_answer_replays_and_makes_no_coin() {
    let (eve, evening, town) = first_rising(8);
    let total = coins(&evening);
    let (asked, id) = evening
        .residents(town)
        .find_map(|id| {
            let mut seat = seat(&eve, id)?;
            seat.advance_day();
            seat.moment(id).is_some().then_some((seat, id))
        })
        .unwrap();
    let restored = replay::restore(&replay::encode(&asked)).unwrap();
    assert_eq!(restored.moment(id), asked.moment(id));
    for (option, told) in ["se une al alzamiento", "se pone del lado", "al margen"]
        .into_iter()
        .enumerate()
    {
        let mut world = asked.clone();
        world.answer(id, Some(option)).unwrap();
        let campaign = world.campaign().unwrap();
        let last = campaign.events().next_back().unwrap();
        assert!(last.text.contains(told), "{}", last.text);
        let cause = campaign.event(last.cause.unwrap()).unwrap();
        assert_eq!((cause.kind, cause.town), (EventKind::War, Some(town)));
        live(&mut world, YEAR);
        assert!(world.campaign().unwrap().rebellion(town).is_none());
        assert_eq!(coins(&world), total);
        let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        assert_eq!(outcome(&restored), outcome(&world));
    }
}

/// Taken from the rules as they were before anyone chose a side.
#[test]
fn without_the_layer_risings_are_as_before() {
    for (seed, digest) in [
        (3, [1_009_426_870, 3_719_150_874]),
        (4, [3_889_729_595, 4_112_741_551]),
    ] {
        let mut world = island(seed, CHOICES);
        live(&mut world, 4 * YEAR);
        let campaign = world.campaign().unwrap();
        let totals = campaign.rebellion_totals();
        assert_eq!((totals.risings, totals.rebel_wins), (1, 1), "seed {seed}");
        let asked = campaign.choice_totals().asked;
        assert_eq!(asked[MomentKind::Rising as usize], 0);
        assert_eq!(replay::state_digest(&world), digest, "seed {seed}");
    }
}
