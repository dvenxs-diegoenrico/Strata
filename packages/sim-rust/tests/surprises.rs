//! Surprises (`data/people/surprises.json`, option `surprises`): five more kinds of moment behind
//! `choices`.
use strata_sim::campaign::{CampaignOptions, Difficulty, MomentKind, SURPRISE_LEVEL};
use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::replay;

#[path = "common/every_kind.rs"]
mod every_kind;

const DAYS: u32 = 336;
const CHOICES: CampaignOptions = CampaignOptions {
    choices: true,
    // The other layers of decisions, in the game since 2026-12-29, are not what is tried here; each
    // digest and island below is of the game without them.
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    customs: false,
    // The island as it was before 2026-12-30, when towns began to charter others, rulers to strike
    // coin and eras to bring their own laws.
    charters: false,
    districts: false,
    mint: false,
    era_rules: false,
    // Nor is the inner life, whose level is one more word of a save (`tests/decisions.rs` has both).
    psyche: false,
    ..CampaignOptions::GAME
};
const ON: CampaignOptions = CampaignOptions {
    surprises: true,
    ..CHOICES
};

fn new_game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

/// A young adult of the first town, followed from the first day.
fn follow_young(world: &mut World) -> usize {
    let id = world
        .residents(0)
        .find(|&id| (18..25).contains(&world.person(id).age(0)))
        .unwrap();
    world.follow(id).unwrap();
    id
}

/// A young adult of this town, or of the next that has one.
fn young_adult(world: &World, town: usize) -> usize {
    let towns = (0..5).map(|step| (town + step) % 5);
    let mut lives = towns.flat_map(|town| world.residents(town));
    let age = |id: usize| world.person(id).age(world.month());
    lives.find(|&id| (18..25).contains(&age(id))).unwrap()
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

fn enabled(world: &World) -> bool {
    world.campaign().unwrap().surprises_enabled()
}

#[test]
fn the_layer_is_on_in_the_game() {
    const { assert!(CampaignOptions::GAME.surprises && CampaignOptions::ALL.surprises) };
    assert!(enabled(&new_game(1, CampaignOptions::GAME)));
}

#[test]
fn it_needs_choices() {
    let alone = CampaignOptions {
        choices: false,
        surprises: true,
        ..CampaignOptions::GAME
    };
    assert!(!enabled(&new_game(1, alone)));
    assert!(enabled(&new_game(1, ON)));
}

#[test]
fn a_save_remembers_the_layer() {
    let mut world = new_game(3, ON);
    live(&mut world, DAYS);
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert!(enabled(&restored));
    assert_eq!(
        replay::state_digest(&restored),
        replay::state_digest(&world)
    );
}

#[test]
fn leaving_each_kind_to_character_replays() {
    let mut world = new_game(3, ON);
    let id = follow_young(&mut world);
    for kind in world.campaign().unwrap().moment_kinds() {
        world.delegate(id, kind, true).unwrap();
    }
    world.delegate(id, MomentKind::Plea, false).unwrap();
    live(&mut world, DAYS);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    for kind in a.moment_kinds() {
        assert_eq!(a.delegated(kind), kind != MomentKind::Plea, "{kind:?}");
        assert_eq!(b.delegated(kind), a.delegated(kind), "{kind:?}");
    }
    assert_eq!(
        replay::state_digest(&restored),
        replay::state_digest(&world)
    );
}

#[test]
fn a_kind_the_game_lacks_is_refused() {
    const NONE: Result<(), &str> = Err("Esta partida no tiene esa decisión.");
    let options = CampaignOptions {
        deals: false,
        bosses: false,
        ..CHOICES
    };
    let mut world = new_game(3, options);
    let id = follow_young(&mut world);
    let any = [MomentKind::Promotion, MomentKind::Visit];
    for kind in &MomentKind::ALL[2..] {
        if !any.contains(kind) {
            assert_eq!(world.delegate(id, *kind, true), NONE, "{kind:?}");
        }
    }
    // Promotions can be left to character in any game with choices: older saves did it.
    for options in [CHOICES, ON] {
        let mut world = new_game(3, options);
        let id = follow_young(&mut world);
        world.delegate(id, MomentKind::Promotion, true).unwrap();
        let restored = replay::restore(&replay::encode(&world)).unwrap();
        assert!(restored
            .campaign()
            .unwrap()
            .delegated(MomentKind::Promotion));
    }
}

/// The save with its last order, a delegation, turned into this one.
fn with_last_order(bytes: &[u8], tag: u8, target: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    let at = data.len() - 5;
    data[at] = tag;
    data[at + 1..].copy_from_slice(&target.to_le_bytes());
    sealed(data)
}

/// `data` with its checksum.
fn sealed(mut data: Vec<u8>) -> Vec<u8> {
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn a_save_with_a_flag_nobody_has_taken_is_refused() {
    let bytes = replay::encode(&new_game(3, ON));
    // The second flag word follows the 56-byte header; surprises are its bit 7
    // and necessity, hands, posts, holdings, goods, drive, era steps, provision, temper, ties, lore, deals,
    // landlords, fending, shelter, remembrance, bosses, daily bread, lodgers and local fame, on in every new game, its bits 0, 1, 2, 3, 4, 9, 10, 11, 13 to 20, 22, 24, 26 and 27.
    // Customs, bit 21, are left out above.
    const AT: usize = 56;
    const FLAGS: u32 = 1 << 27
        | 1 << 26
        | 1 << 24
        | 1 << 22
        | 1 << 20
        | 1 << 19
        | 1 << 18
        | 1 << 17
        | 1 << 16
        | 1 << 15
        | 1 << 14
        | 1 << 13
        | 1 << 11
        | 1 << 10
        | 1 << 9
        | 1 << 7
        | 1 << 4
        | 1 << 3
        | 1 << 2
        | 1 << 1
        | 1;
    let with_flags = |flags: u32| {
        let mut data = bytes[..bytes.len() - 8].to_vec();
        data[AT..AT + 4].copy_from_slice(&flags.to_le_bytes());
        sealed(data)
    };
    assert_eq!(with_flags(FLAGS), bytes);
    // From bit 28 on nobody has asked for one.
    assert_eq!(
        replay::restore(&with_flags(FLAGS | 1 << 28)).err(),
        Some("La partida pertenece a otra versión de la simulación."),
    );
}

/// The eighth word of the header holds the balance revision and, in its second byte, the level of
/// the rules of surprises: an old save says 0 there and plays by the rules of then.
#[test]
fn a_save_says_which_rules_of_surprises_it_was_played_under() {
    const AT: usize = 8 + 4 * 7;
    let bytes = replay::encode(&new_game(3, ON));
    let with = |word: u32| {
        let mut data = bytes[..bytes.len() - 8].to_vec();
        data[AT..AT + 4].copy_from_slice(&word.to_le_bytes());
        replay::restore(&sealed(data))
    };
    let level = |world: &World| world.campaign().unwrap().surprise_level();
    assert_eq!(level(&replay::restore(&bytes).unwrap()), SURPRISE_LEVEL);
    for past in 1..=SURPRISE_LEVEL {
        assert_eq!(level(&with(u32::from(past) << 8).unwrap()), past);
    }
    let old = with(0).unwrap();
    assert_eq!(level(&old), 0);
    assert_eq!(level(&replay::restore(&replay::encode(&old)).unwrap()), 0);
    assert_eq!(
        with(u32::from(SURPRISE_LEVEL + 1) << 8).err(),
        Some("La partida usa reglas de sorpresas más nuevas que este programa.")
    );
    assert_eq!(with(1 << 16).err(), Some("Archivo de partida inválido."));
    // Without the layer there is no level to tell, and the save keeps every byte.
    let bytes = replay::encode(&new_game(3, CHOICES));
    assert_eq!(bytes[AT..AT + 4], [0; 4]);
    let mut data = bytes[..bytes.len() - 8].to_vec();
    data[AT + 1] = 1;
    assert_eq!(
        replay::restore(&sealed(data)).err(),
        Some("Archivo de partida inválido.")
    );
}

/// Tag 217: `person << 4 | kind << 1 | on`.
fn wide(id: usize, kind: u32) -> u32 {
    (id as u32) << 4 | kind << 1 | 1
}

#[test]
fn the_first_two_kinds_keep_their_tag_and_the_rest_use_a_wider_one() {
    for options in [CHOICES, ON] {
        let mut world = new_game(3, options);
        let id = follow_young(&mut world);
        world.delegate(id, MomentKind::Match, true).unwrap();
        let bytes = replay::encode(&world);
        let target = (id as u32) << 2 | 1 << 1 | 1;
        assert_eq!(with_last_order(&bytes, 212, target), bytes);
    }
    let mut world = new_game(3, ON);
    let id = follow_young(&mut world);
    world.delegate(id, MomentKind::Rising, true).unwrap();
    let bytes = replay::encode(&world);
    assert_eq!(with_last_order(&bytes, 217, wide(id, 7)), bytes);
}

/// Tag 231: `person << 4 | place << 1 | on`, 0 the deals and 1 the rents.
#[test]
fn deals_and_rents_are_left_to_character_with_a_tag_of_their_own() {
    let mut world = new_game(3, ON);
    let id = follow_young(&mut world);
    world.delegate(id, MomentKind::Rent, true).unwrap();
    let bytes = replay::encode(&world);
    assert_eq!(with_last_order(&bytes, 231, wide(id, 1)), bytes);
    for place in 2..8 {
        let forged = with_last_order(&bytes, 231, wide(id, place));
        assert!(replay::restore(&forged).is_err(), "place {place}");
    }
    // A game without the layer refuses the order, given or read.
    let options = CampaignOptions { deals: false, ..ON };
    let mut world = new_game(3, options);
    let id = follow_young(&mut world);
    assert!(world.delegate(id, MomentKind::Deal, true).is_err());
    world.delegate(id, MomentKind::Match, true).unwrap();
    let forged = with_last_order(&replay::encode(&world), 231, wide(id, 0));
    assert!(replay::restore(&forged).is_err());
}

#[test]
fn a_save_delegating_a_kind_the_game_lacks_is_refused() {
    let refused = |options, kind| {
        let mut world = new_game(3, options);
        let id = follow_young(&mut world);
        world.delegate(id, MomentKind::Match, true).unwrap();
        let forged = with_last_order(&replay::encode(&world), 217, wide(id, kind));
        assert_eq!(
            replay::restore(&forged).err(),
            Some("Esta partida no tiene esa decisión."),
            "kind {kind}"
        );
    };
    for kind in 3..8 {
        refused(CHOICES, kind);
    }
}

#[test]
fn the_first_two_kinds_are_refused_under_the_wider_tag() {
    let mut world = new_game(3, ON);
    let id = follow_young(&mut world);
    world.delegate(id, MomentKind::Match, true).unwrap();
    let bytes = replay::encode(&world);
    for kind in 0..2 {
        let forged = with_last_order(&bytes, 217, wide(id, kind));
        let refused = Some("Orden desconocida.");
        assert_eq!(replay::restore(&forged).err(), refused, "kind {kind}");
    }
}

/// Lives on until the followed life is accused and could pay; another is followed when it ends.
fn until_accused() -> (World, usize) {
    // With bread at what it costs (level 2) the first of them is past the eighth island.
    for seed in 1..=24 {
        let mut world = new_game(seed, ON);
        let mut id = follow_young(&mut world);
        for _ in 0..40 * DAYS {
            if !world.alive(id) {
                let month = world.month();
                id = world
                    .residents(0)
                    .find(|&id| (18..25).contains(&world.person(id).age(month)))
                    .unwrap();
                world.follow(id).unwrap();
            }
            let able = |world: &World| world.moment(id).unwrap().options[2].blocked.is_none();
            if world.moment_kind(id) == Some(MomentKind::Accusation) && able(&world) {
                return (world, id);
            }
            world.advance_day();
        }
    }
    panic!("never accused");
}

#[test]
fn an_answered_accusation_replays_and_makes_no_coin() {
    let (accused, id) = until_accused();
    let coins = accused.campaign().unwrap().total_coins();
    for (option, told) in [(0, None), (1, Some("negó")), (2, Some("pagó a"))] {
        let mut world = accused.clone();
        let events = |world: &World| world.campaign().unwrap().events().count();
        let before = events(&world);
        world.answer(id, Some(option)).unwrap();
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
        assert_eq!(events(&world) > before, told.is_some(), "{option}");
        if let Some(told) = told {
            let last = world.campaign().unwrap().events().next_back().unwrap();
            assert!(last.text.contains(told), "{}", last.text);
        }
        live(&mut world, DAYS);
        let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!((a.total_coins(), b.total_coins()), (coins, coins));
        assert!(a.events().eq(b.events()), "{option}");
        assert_eq!(
            replay::state_digest(&restored),
            replay::state_digest(&world)
        );
    }
}

#[test]
fn every_moment_of_the_followed_life_is_counted_by_kind() {
    // Deals and rents come with deals, workshops with bosses and visits with ties, which have tests of their own.
    let options = CampaignOptions {
        ties: false,
        survival: false,
        refuge: false,
        deals: false,
        bosses: false,
        ..CHOICES
    };
    let mut matches = 0;
    for seed in 1..=6 {
        let mut world = new_game(seed, options);
        let id = follow_young(&mut world);
        world.delegate(id, MomentKind::Match, true).unwrap();
        live(&mut world, 12 * DAYS);
        let totals = world.campaign().unwrap().choice_totals();
        assert_eq!(
            totals.asked[..MomentKind::ALL.len()],
            [
                totals.temptations,
                totals.matches,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0
            ]
        );
        matches += totals.matches;
    }
    assert!(matches > 0);
}

#[test]
fn a_save_with_choices_alone_keeps_its_digest() {
    // The game this digest was taken from had no necessity, credit, drive, hands, goods, land and
    // office careers, remembrance or daily bread: `GAME` turned them, and ties, on afterwards.
    let options = CampaignOptions {
        necessity: false,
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
        holdings: false,
        land: false,
        offices: false,
        lore: false,
        remembrance: false,
        daily_bread: false,
        customs: false,
        fame: false,
        ..CHOICES
    };
    let mut world = new_game(2, options);
    let id = follow_young(&mut world);
    let mut answers = 0;
    world.delegate(id, MomentKind::Temptation, true).unwrap();
    for day in 0..12 * DAYS {
        if day == DAYS {
            world.delegate(id, MomentKind::Temptation, false).unwrap();
        }
        if world.alive(id) && world.moment(id).is_some() {
            world
                .answer(id, [Some(1), None, Some(0)][answers % 3])
                .unwrap();
            answers += 1;
        }
        world.advance_day();
    }
    let digest = replay::state_digest(&world);
    assert_eq!(answers, 6);
    assert_eq!(digest, [3_031_060_320, 4_251_796_435]);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert_eq!(replay::state_digest(&restored), digest);
}

/// In place of a town: follow whoever is richest.
const RICHEST: usize = usize::MAX;

/// Twenty years of a game with every kind of moment. Whoever is followed answers in turn whatever
/// comes, and another young adult, of this town if there is one, after them. With `RICHEST` the seat
/// goes each year to whoever is. Counts the answers.
fn answer_everything(seed: u32, town: usize) -> [u32; MomentKind::ALL.len()] {
    let options = CampaignOptions {
        promotions: true,
        // As in `common/every_kind.rs`: the islands are of the game before hands, goods and era
        // steps.
        temper: false,
        provision: false,
        goods: false,
        hands: false,
        posts: false,
        ties: true,
        era_steps: false,
        holdings: false,
        ..ON
    };
    let young = |world: &World| match town {
        RICHEST => every_kind::richest(world).unwrap(),
        town => young_adult(world, town),
    };
    let mut world = new_game(seed, options);
    let coins = world.campaign().unwrap().total_coins();
    let mut id = young(&world);
    world.follow(id).unwrap();
    let (mut answers, mut asked) = (0, [0; MomentKind::ALL.len()]);
    for day in 0..20 * DAYS {
        if !world.alive(id) || town == RICHEST && day % DAYS == 0 {
            id = young(&world);
            world.follow(id).unwrap();
        }
        while let Some(card) = world.moment(id) {
            asked[world.moment_kind(id).unwrap() as usize] += 1;
            let mut turn = (0..card.options.len()).cycle().skip(answers % 3);
            let option = turn.find(|&option| card.options[option].blocked.is_none());
            world.answer(id, option).unwrap();
            answers += 1;
        }
        world.advance_day();
    }
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    for world in [&restored, &world] {
        assert_eq!(world.campaign().unwrap().total_coins(), coins);
    }
    let digests = [&restored, &world].map(replay::state_digest);
    assert_eq!(digests[0], digests[1]);
    asked
}

#[test]
fn a_life_asked_about_everything_replays_and_makes_no_coin() {
    // Between them these towns bring everything but a home that leaves, which is too rare to come
    // by: `surprises_leaving.rs` looks for one.
    let islands = [(1, 2), (7, 1), (8, 1), (11, 2), (31, RICHEST)];
    // The levy is asked about only when it is worth a day's bread, which it is to the rich: the last
    // island follows whoever is richest.
    let lived =
        islands.map(|(seed, town)| std::thread::spawn(move || answer_everything(seed, town)));
    let lived = lived.map(|island| island.join().unwrap());
    // Nor deals, rents and workshops, as these islands have no property, nor customs: `customs/tests`
    // asks about them.
    let rare = [
        MomentKind::Leaving,
        MomentKind::Deal,
        MomentKind::Rent,
        MomentKind::Shop,
        MomentKind::Custom,
    ];
    for kind in MomentKind::ALL {
        let came = lived.iter().any(|asked| asked[kind as usize] > 0);
        assert!(came || rare.contains(&kind), "{kind:?} {lived:?}");
    }
}

/// One game where someone followed answers each kind at least once, homes that leave included.
#[test]
fn answers_of_every_kind_replay_and_keep_the_coin() {
    // The first island where all of them come within thirty years, with credit and drive in the game
    // and bread at what it costs (level 2 of the surprises; it was 34 before).
    const ISLAND: u32 = 7;
    let (mut world, asked) = every_kind::play(ISLAND, 30);
    assert!(every_kind::all_asked(&asked), "{asked:?}");
    live(&mut world, DAYS);
    let founders = new_game(ISLAND, ON).campaign().unwrap().total_coins();
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    for world in [&world, &restored] {
        assert_eq!(world.campaign().unwrap().total_coins(), founders);
    }
    let digests = [&world, &restored].map(replay::state_digest);
    assert_eq!(digests[0], digests[1]);
}
