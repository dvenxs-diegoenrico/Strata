//! Hungry neighbours (`moments/plea.rs`, option `surprises`) as whole islands bring them.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const MONTH: u32 = 28;
const PLEA: usize = MomentKind::Plea as usize;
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
/// What is told of a plea: given, lent and refused.
const TOLD: [&str; 3] = [" dio ", " prestó ", " no ayudó a "];

fn island(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn day(world: &World) -> u32 {
    world.tick() / 24
}

/// The pleas since event `from`: who was asked and what they did.
fn pleas(world: &World, from: usize) -> Vec<(usize, usize)> {
    let events = world.campaign().unwrap().events().skip(from);
    events
        .filter(|event| event.kind == EventKind::Choice && event.actors.len() == 2)
        .filter(|event| event.text.contains("no podía pagar el pan"))
        .map(|event| {
            let told = TOLD.iter().position(|text| event.text.contains(text));
            (event.actors[0], told.unwrap())
        })
        .collect()
}

fn count(world: &World) -> usize {
    world.campaign().unwrap().events().count()
}

fn coins(world: &World) -> u64 {
    world.campaign().unwrap().total_coins()
}

/// Everything outsiders can see of the coin and the debts of people, and the digest.
fn books(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let people: Vec<_> = world
        .people()
        .map(|(id, _)| {
            let life = campaign.life(id).unwrap();
            let home = campaign.household(life.household).unwrap();
            let debt = campaign.obligation(id);
            (
                home.coins,
                debt,
                campaign.standing(id),
                life.opinions.clone(),
            )
        })
        .collect();
    (people, replay::state_digest(world))
}

/// Brings islands to the end of each month with nobody followed and, one at a time, follows those
/// who were asked from the day before; the first world and life that `wanted` accepts.
fn until(wanted: impl Fn(&World, usize) -> bool) -> (World, usize) {
    for seed in 1..=8 {
        let mut world = island(seed, ON);
        while world.month() < 30 * 12 {
            while !(day(&world) + 1).is_multiple_of(MONTH) {
                world.advance_day();
            }
            let eve = world.clone();
            world.advance_day();
            for (asked, _) in pleas(&world, count(&eve)) {
                let mut seat = eve.clone();
                if !seat.alive(asked) || seat.follow(asked).is_err() {
                    continue;
                }
                seat.advance_day();
                if seat.moment(asked).is_some() && wanted(&seat, asked) {
                    return (seat, asked);
                }
            }
        }
    }
    panic!("never asked");
}

#[test]
fn an_answered_plea_replays_and_makes_no_coin() {
    let (asked, id) = until(|world, id| {
        world.moment_kind(id) == Some(MomentKind::Plea)
            && (world.moment(id).unwrap().options.iter()).all(|option| option.blocked.is_none())
    });
    let total = coins(&asked);
    for (option, told) in TOLD.iter().enumerate() {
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
        assert_eq!(books(&restored), books(&world));
    }
}

#[test]
fn two_moments_wait_and_are_asked_in_turn() {
    let (mut world, id) = until(|world, id| {
        let mut world = world.clone();
        world.moment_kind(id) == Some(MomentKind::Levy)
            && world.answer(id, None).is_ok()
            && world.moment_kind(id) == Some(MomentKind::Plea)
    });
    let save = |world: &World| {
        let restored = replay::restore(&replay::encode(world)).unwrap();
        assert_eq!(restored.moment(id), world.moment(id));
        assert_eq!(books(&restored), books(world));
        restored
    };
    let total = coins(&world);
    world = save(&world);
    // The levy came first.
    assert_eq!(world.moment_kind(id), Some(MomentKind::Levy));
    world.answer(id, Some(0)).unwrap();
    world = save(&world);
    assert_eq!(world.moment_kind(id), Some(MomentKind::Plea));
    world.answer(id, Some(2)).unwrap();
    assert!(world.moment(id).is_none());
    world = save(&world);
    assert_eq!(coins(&world), total);
    // Left unanswered, both are settled the next day.
    world.advance_day();
    assert!(world.moment(id).is_none());
}

/// Taken from the rules as they were before anyone could plead, with lenders and without.
#[test]
fn without_the_layer_nobody_pleads() {
    for (credit, digest) in [
        (false, [660_353_949, 949_697_041]),
        // Taken again on 2026-12-28, for three changes to the rules of credit: bread is lent
        // without interest, the levy and riots see savings in the bank (`credit.json`), and a
        // home that owes several lenders fails once, not once for each (`credit/collect.rs`).
        (true, [3_892_211_239, 1_618_281_962]),
    ] {
        let mut world = island(4, CampaignOptions { credit, ..CHOICES });
        for _ in 0..15 * YEAR {
            world.advance_day();
        }
        assert_eq!(pleas(&world, 0), []);
        assert_eq!(world.campaign().unwrap().choice_totals().asked[PLEA], 0);
        assert_eq!(replay::state_digest(&world), digest, "credit {credit}");
        // The same island with the layer has them.
        let mut world = island(4, CampaignOptions { credit, ..ON });
        for _ in 0..15 * YEAR {
            world.advance_day();
        }
        assert!(!pleas(&world, 0).is_empty());
    }
}

#[test]
fn residents_mostly_refuse_and_some_give_or_lend() {
    let mut answers = [0_u32; 3];
    for seed in 1..=2 {
        let mut world = island(seed, ON);
        let total = coins(&world);
        for _ in 0..25 * YEAR {
            world.advance_day();
        }
        assert_eq!(coins(&world), total, "seed {seed}");
        for (_, answer) in pleas(&world, 0) {
            answers[answer] += 1;
        }
    }
    let [given, lent, refused] = answers;
    assert!(given > 0 && lent > 0, "{answers:?}");
    assert!(refused > given + lent, "{answers:?}");
}

/// What a plea can change, but for the order in which a day tells its pleas.
fn outcome(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let debt = |id| {
        campaign
            .obligation(id)
            .map(|debt| (debt.creditor, debt.amount, debt.due))
    };
    let people: Vec<_> = world
        .people()
        .map(|(id, _)| {
            let life = campaign.life(id).unwrap();
            let home = campaign.household(life.household).unwrap();
            (
                home.coins,
                debt(id),
                campaign.standing(id),
                life.opinions.clone(),
            )
        })
        .collect();
    let mut told: Vec<_> = campaign.events().map(|e| (e.day, e.text.clone())).collect();
    told.sort();
    (people, told)
}

/// Each plea of eight years with the one asked followed: the answer the resident gave leaves
/// the same island that evening and the next.
#[test]
fn an_answer_does_what_the_resident_did() {
    let mut world = island(1, ON);
    let mut answered = 0;
    while world.month() < 8 * 12 {
        while !(day(&world) + 1).is_multiple_of(MONTH) {
            world.advance_day();
        }
        let eve = world.clone();
        world.advance_day();
        let evening = outcome(&world);
        let told = pleas(&world, count(&eve));
        world.advance_day();
        let next = outcome(&world);
        for (asked, option) in told {
            let mut seat = eve.clone();
            seat.follow(asked).unwrap();
            for kind in seat.campaign().unwrap().moment_kinds() {
                if kind != MomentKind::Plea {
                    seat.delegate(asked, kind, true).unwrap();
                }
            }
            seat.advance_day();
            seat.answer(asked, Some(option)).unwrap();
            assert_eq!(outcome(&seat), evening, "{asked} on {}", day(&seat));
            seat.advance_day();
            assert_eq!(outcome(&seat), next, "{asked} on {}", day(&seat));
            answered += 1;
        }
    }
    assert!(answered > 100, "{answered}");
}
