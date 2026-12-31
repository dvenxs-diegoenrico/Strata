//! The levy as a surprise (`moments/levy.rs`, option `surprises`): whole years of a followed home
//! with savings.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const YEAR: u32 = 336;
const LEVY: usize = MomentKind::Levy as usize;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
    surprises: true,
    // The savers of these seeds were found before the other layers of decisions joined the game.
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    ..CampaignOptions::GAME
};

/// What the home this person is the first member of holds.
fn coins(world: &World, id: usize) -> u64 {
    let campaign = world.campaign().unwrap();
    let home = campaign
        .household(campaign.life(id).unwrap().household)
        .unwrap();
    if home.members[0] == id {
        home.coins
    } else {
        0
    }
}

fn rules(world: &World, id: usize) -> bool {
    let campaign = world.campaign().unwrap();
    let mut seats = (0..world.town_count()).filter_map(|town| campaign.seat(town));
    seats.any(|seat| seat.ruler == id)
}

/// Follows the young head of the richest home there is whose head rules no town: a ruler who is
/// followed waits for the player's orders instead of giving their own.
fn follow_saver(world: &mut World) -> usize {
    let month = world.month();
    let id = (0..world.towns().len())
        .flat_map(|town| world.residents(town).collect::<Vec<_>>())
        .filter(|&id| (18..45).contains(&world.person(id).age(month)))
        .filter(|&id| !rules(world, id))
        .max_by_key(|&id| (coins(world, id), std::cmp::Reverse(id)))
        .unwrap();
    world.follow(id).unwrap();
    id
}

/// A game ten years old, when some homes have savings, and one of them followed.
fn savers(seed: u32) -> (World, usize) {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
    for _ in 0..10 * YEAR {
        world.advance_day();
    }
    let id = follow_saver(&mut world);
    (world, id)
}

/// Everything of the levy that can be seen from outside: each person's home, the treasuries and
/// the totals.
fn books(world: &World) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign().unwrap();
    let towns = 0..world.towns().len();
    let living: Vec<usize> = towns
        .clone()
        .flat_map(|town| world.residents(town))
        .collect();
    (
        living
            .iter()
            .map(|&id| coins(world, id))
            .collect::<Vec<_>>(),
        towns
            .map(|town| campaign.treasury(town))
            .collect::<Vec<_>>(),
        (campaign.justice_totals(), campaign.state_totals()),
        replay::state_digest(world),
    )
}

#[test]
fn with_the_levy_left_to_character_history_is_the_same_as_without_a_seat() {
    let (mut chances, mut islands) = (0, 0);
    // A ruler who is followed waits for the player's orders, so the islands where the saver comes to
    // rule a town, even for a while, are passed over.
    for seed in 1..=12 {
        let (mut seat, id) = savers(seed);
        let mut none = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
        while none.tick() < seat.tick() {
            none.advance_day();
        }
        for kind in seat.campaign().unwrap().moment_kinds() {
            seat.delegate(id, kind, true).unwrap();
        }
        let mut ruled = false;
        for _ in 0..10 * YEAR {
            seat.advance_day();
            none.advance_day();
            assert!(seat.moment(id).is_none());
            ruled |= rules(&seat, id);
        }
        if ruled {
            continue;
        }
        assert_eq!(books(&seat), books(&none), "seed {seed}");
        chances += seat.campaign().unwrap().choice_totals().asked[LEVY];
        islands += 1;
        // Two islands at least, and more until some home had a levy worth hiding.
        if islands >= 2 && chances > 0 {
            break;
        }
    }
    assert!(islands >= 2, "on too many islands the saver came to rule");
    assert!(chances > 0, "nobody could have hidden anything");
}

/// Ten years of a saver who always answers the levy the same way (`None`, as character decides).
fn ten_years(seed: u32, option: Option<usize>) -> (World, u32, u32) {
    let (mut world, id) = savers(seed);
    let (mut asked, mut days) = (Vec::new(), 0);
    let coins = world.campaign().unwrap().total_coins();
    while days < 10 * YEAR && world.alive(id) {
        while let Some(kind) = world.moment_kind(id) {
            let levy = kind == MomentKind::Levy;
            if levy {
                let life = world.campaign().unwrap().life(id).unwrap();
                asked.push((life.household, world.tick() / 24));
            }
            world.answer(id, option.filter(|_| levy)).unwrap();
        }
        world.advance_day();
        days += 1;
    }
    assert_eq!(world.campaign().unwrap().total_coins(), coins);
    for pair in asked.windows(2) {
        let [(old, before), (new, after)] = [pair[0], pair[1]];
        assert!(old != new || after - before >= YEAR, "{asked:?}");
    }
    (world, asked.len() as u32, days)
}

#[test]
fn an_answered_levy_replays_and_makes_no_coin() {
    for option in [Some(0), Some(1), None] {
        let (mut total, mut lived) = (0, 0);
        for seed in 1..=3 {
            let (world, asked, days) = ten_years(seed, option);
            total += asked;
            lived += days;
            let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
            assert_eq!(fidelity, replay::Fidelity::Verified);
            assert_eq!(books(&restored), books(&world));
        }
        assert!(
            0 < total && total <= lived.div_ceil(YEAR),
            "{option:?}: {total} questions in {lived} days"
        );
    }
}
