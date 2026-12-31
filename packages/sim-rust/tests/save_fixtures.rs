//! Frozen saves, one per save ruleset this program still loads, with the state each one must replay
//! into (CLAUDE.md rule 6). Tests that build a game and load it back only prove that today's writer
//! and today's reader agree; these files were written by the code of their time, so a change that
//! alters how an old save replays fails here.
//!
//! `tests/fixtures/saves/expected.txt` lists each file with its ruleset and the digest of the world
//! it reaches (`replay::state_digest`). The files are written once by the ignored test
//! `write_save_fixtures` (`STRATA_WRITE_FIXTURES=1 cargo test --release --test save_fixtures --
//! --ignored`) and never rewritten to make a test pass: a new ruleset adds files, it does not
//! replace old ones.
use std::fs;
use std::path::PathBuf;

use strata_sim::campaign::{
    Act, CampaignOptions, Difficulty, EventKind, MomentKind, Owner, Post, WorkKind, WorkshopKind,
};
use strata_sim::demo_world::{Decree, World, LONG_END_MONTH, TOWN_COUNT};
use strata_sim::hash::Hasher;
use strata_sim::replay;

#[path = "common/every_kind.rs"]
mod every_kind;

const DAYS: u32 = 336;

fn dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves")
}

fn hex([a, b]: [u32; 2]) -> String {
    format!("{a:08x}{b:08x}")
}

struct Expected {
    file: String,
    ruleset: u32,
    digest: String,
}

fn expected() -> Vec<Expected> {
    let text = fs::read_to_string(dir().join("expected.txt")).expect("expected.txt");
    text.lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .map(|line| {
            let parts: Vec<_> = line.split_whitespace().collect();
            assert_eq!(parts.len(), 3, "file ruleset digest: {line}");
            Expected {
                file: parts[0].to_string(),
                ruleset: parts[1].parse().expect("ruleset"),
                digest: parts[2].to_string(),
            }
        })
        .collect()
}

#[test]
fn every_frozen_save_replays_into_its_recorded_world() {
    let list = expected();
    assert!(list.len() >= 30, "{} fixtures", list.len());
    for fixture in &list {
        let bytes = fs::read(dir().join(&fixture.file)).expect("fixture file");
        if fixture.file == TRIAL {
            continue;
        }
        let (world, fidelity) = replay::restore_checked(&bytes)
            .unwrap_or_else(|error| panic!("{} no longer loads: {error}", fixture.file));
        assert_ne!(fidelity, replay::Fidelity::Diverged, "{}", fixture.file);
        assert_eq!(
            hex(replay::state_digest(&world)),
            fixture.digest,
            "{} (ruleset {}) replays into another world",
            fixture.file,
            fixture.ruleset
        );
    }
}

/// The inner life was on trial, off in every new game, when this file was frozen with it (level 1),
/// and its rules have changed since. It is told apart from a broken file and never replayed into
/// another history.
const TRIAL: &str = "game_ties.save";

#[test]
fn a_save_of_the_inner_life_on_trial_is_refused_by_name() {
    let bytes = fs::read(dir().join(TRIAL)).unwrap();
    assert_eq!(
        replay::restore(&bytes).err(),
        Some("La partida usa otra versión de la mente de los vecinos.")
    );
}

/// Each set of rules of surprises has a save that plays by them.
#[test]
fn the_frozen_saves_cover_every_level_of_surprises() {
    for (level, file) in [
        (0, "game_surprises.save"),
        (1, "game_surprises_1.save"),
        (2, "game_surprises_2.save"),
    ] {
        let world = replay::restore(&fs::read(dir().join(file)).unwrap()).unwrap();
        assert_eq!(world.campaign().unwrap().surprise_level(), level, "{file}");
    }
}

#[test]
fn the_frozen_saves_cover_every_ruleset_the_reader_accepts() {
    let mut rulesets: Vec<u32> = expected().iter().map(|fixture| fixture.ruleset).collect();
    rulesets.sort_unstable();
    rulesets.dedup();
    let wanted: Vec<u32> = (3..=35).collect();
    assert_eq!(rulesets, wanted);
}

/// Plays `years` with a rotating set of player orders, keeping those the rules accept, so the
/// save holds real commands and not only a seed.
fn play(mut world: World, years: u32, sea: bool) -> World {
    for day in 0..years * DAYS {
        if day % 41 == 7 {
            let town = (day as usize / 41) % TOWN_COUNT;
            let other = (town + 1) % TOWN_COUNT;
            let person = world.people().nth(day as usize % 17).map(|(id, _)| id);
            let _ = match (day / 41) % 12 {
                0 => world.decree(town, Decree::Bless),
                1 => world.send_grain(town, other).map(|_| ()),
                2 => world.open_rations(town),
                3 => world.irrigate(town),
                4 => world.build_dikes(town),
                5 => world.quarantine(town),
                6 => world.evacuate(town),
                7 => world.cut_firebreak(town),
                8 => person.map_or(Ok(()), |p| world.choose_track(p, day as usize % 4)),
                10 if sea => world.send_sea_grain(town, other).map(|_| ()),
                11 => world.decree(town, Decree::Shelter),
                _ => Ok(()),
            };
        }
        world.advance_day();
    }
    world
}

/// Advances day by day until `order` succeeds once, then a little further.
fn until(mut world: World, order: impl Fn(&mut World) -> bool) -> World {
    for _ in 0..6 * DAYS {
        if order(&mut world) {
            for _ in 0..20 {
                world.advance_day();
            }
            return world;
        }
        world.advance_day();
    }
    world
}

fn only(options: CampaignOptions) -> World {
    World::new_campaign_with_options(7, 400, Difficulty::Gentle, options)
}

fn dry() -> World {
    World::new_campaign_with_options(13, 400, Difficulty::Historical, none())
}

fn none() -> CampaignOptions {
    CampaignOptions::default()
}

/// Writes a save by hand in the pre-v2 layout, for map rulesets no public constructor reaches.
fn handmade(version: u32, seed: u32, founders: u32, days: u32, map_flags: Option<u32>) -> Vec<u8> {
    let mut data = b"STRATAR\0".to_vec();
    for word in [version, seed, founders, days * 24] {
        data.extend_from_slice(&word.to_le_bytes());
    }
    if let Some(flags) = map_flags {
        data.extend_from_slice(&flags.to_le_bytes());
    }
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

/// Born into a home of the island, and born again each time that life ends small, until one grows
/// up beside a parent at work and chooses a first trade: every order of childhood is in the file.
fn childhood(seed: u32) -> Option<World> {
    let options = CampaignOptions {
        childhood: true,
        choices: true,
        // Made before offers and rents were asked about.
        deals: false,
        landlords: false,
        bosses: false,
        survival: false,
        refuge: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    let (mut carried, mut chose) = (false, false);
    for _ in 0..60 * DAYS {
        let followed = world.campaign().and_then(|campaign| campaign.followed());
        match followed.filter(|&id| world.alive(id)) {
            Some(id) => {
                if world.year_due(id) {
                    let page = world.year_page(id).unwrap();
                    let along = page.options.last().map_or(0, |option| 1 << option.index);
                    if world.plan_year(id, along).is_err() {
                        world.begin_year(id).unwrap();
                    }
                }
                if world.moment_kind(id) == Some(MomentKind::FirstTrade) {
                    world.answer(id, Some(2)).unwrap();
                    chose = true;
                }
            }
            None if world.expecting().is_some() => {}
            None => {
                if world.carry_on().is_ok() {
                    carried = true;
                } else if let Some(cradle) = world.cradles(0).first() {
                    world.expect(cradle.mother).unwrap();
                }
            }
        }
        if chose {
            break;
        }
        world.advance_day();
    }
    (carried && chose).then_some(world)
}

/// Twelve years of someone who talks to whoever they can, picks whom to see often and in the end
/// leaves the visits to character.
/// Sixty years of the game as it starts, following a child who decides how to find food and to live
/// alone, on an island with every kind of shelter and a town that keeps a house.
fn fending(seed: u32) -> Option<World> {
    use strata_sim::campaign::Fend;
    let options = CampaignOptions {
        bosses: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.advance_day();
    let id = world
        .residents(0)
        .find(|&id| world.person(id).age(world.month()) == 9)?;
    world.follow(id).ok()?;
    world.fend(id, Fend::Way(1)).ok()?;
    world.fend(id, Fend::Alone).ok()?;
    while world.month() < 60 * 12 {
        world.advance_day();
    }
    let campaign = world.campaign()?;
    let taken = campaign.refuge_totals();
    let whole = campaign.survival_totals().grown > 0
        && taken.family > 0
        && taken.neighbours > 0
        && taken.kept > 0;
    whole.then_some(world)
}

/// Twelve years of today's game, inner life and all, of someone who talks to their people, picks whom
/// to see and gets visits: the first file of the inner life's level 3.
fn inner_life(seed: u32) -> Option<World> {
    let world = known_people(seed, 5, CampaignOptions::GAME)?;
    let felt = |kind| kind == EventKind::Feeling;
    let told = world.campaign()?.events().filter(|e| felt(e.kind)).count();
    (told >= 20).then_some(world)
}

fn ties(seed: u32) -> Option<World> {
    let options = CampaignOptions {
        choices: true,
        ties: true,
        psyche: true,
        // The file was made before the rest of the decisions was on in the game.
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        deals: false,
        landlords: false,
        bosses: false,
        survival: false,
        refuge: false,
        ..CampaignOptions::GAME
    };
    known_people(seed, 7, options)
}

/// Twelve years of orders to somebody's own people, with at least so many kinds of act among them.
fn known_people(seed: u32, kinds: usize, options: CampaignOptions) -> Option<World> {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    let young = |world: &World| {
        let mut lives = world.residents(0);
        lives.find(|&id| (18..25).contains(&world.person(id).age(world.month())))
    };
    let mut id = young(&world).unwrap();
    world.follow(id).unwrap();
    let (mut acts, mut picks, mut visits) = (Vec::new(), 0, 0);
    for day in 0..12 * DAYS {
        if !world.alive(id) {
            id = young(&world).unwrap();
            world.follow(id).unwrap();
        }
        if world.year_due(id) {
            world.begin_year(id).unwrap();
        }
        while world.moment(id).is_some() {
            visits += u32::from(world.moment_kind(id) == Some(MomentKind::Visit));
            if world.answer(id, Some(0)).is_err() {
                world.answer(id, None).unwrap();
            }
        }
        if day % 10 == 0 {
            for one in world.people_known(id) {
                if !one.picked && world.see(id, one.id, true).is_ok() {
                    picks += 1;
                }
                // What was done least goes first, so that all kinds of act are in the file. One
                // argument is enough: more would leave them nobody to confide in.
                let mut free: Vec<Act> = one
                    .acts
                    .iter()
                    .filter(|x| x.1.is_none())
                    .map(|x| x.0)
                    .collect();
                free.retain(|act| *act != Act::Argue || !acts.contains(act));
                free.sort_by_key(|act| acts.iter().filter(|done| *done == act).count());
                if free
                    .first()
                    .is_some_and(|&act| world.talk(id, one.id, act).is_ok())
                {
                    acts.push(free[0]);
                    break;
                }
            }
        }
        if day == 11 * DAYS {
            world.delegate(id, MomentKind::Visit, true).unwrap();
        }
        world.advance_day();
    }
    acts.sort_by_key(|&act| act as usize);
    acts.dedup();
    (acts.len() >= kinds && picks > 0 && visits > 0).then_some(world)
}

/// Waits for the town's next birth and grows up answering what only children are asked, until the
/// first trade; one kind is left to character on the way.
fn childhood_surprises(seed: u32) -> Option<World> {
    let options = CampaignOptions {
        childhood: true,
        childhood_surprises: true,
        choices: true,
        // Made before offers and rents were asked about.
        deals: false,
        landlords: false,
        bosses: false,
        survival: false,
        refuge: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.expect_next(0).unwrap();
    let mut answered = Vec::new();
    for _ in 0..40 * DAYS {
        let followed = world.campaign().and_then(|campaign| campaign.followed());
        if let Some(id) = followed {
            if !world.alive(id) {
                world.carry_on().ok()?;
                continue;
            }
            if world.year_due(id) {
                world.begin_year(id).unwrap();
            }
            match world.moment_kind(id) {
                Some(MomentKind::FirstTrade) => break,
                Some(kind) => {
                    if world.answer(id, Some(1)).is_err() {
                        world.answer(id, None).unwrap();
                    }
                    if answered.contains(&kind) && kind == MomentKind::Blamed {
                        world.delegate(id, kind, true).unwrap();
                    }
                    answered.push(kind);
                }
                None => {}
            }
        }
        world.advance_day();
    }
    let usual = [
        MomentKind::SickParent,
        MomentKind::Blamed,
        MomentKind::Dare,
        MomentKind::Bully,
    ];
    let whole = world.moment_kind(world.campaign()?.followed()?) == Some(MomentKind::FirstTrade);
    (whole && usual.iter().all(|kind| answered.contains(kind))).then_some(world)
}

/// A new game exactly as it starts, lived from a birth: the life plans its years and answers in turn
/// whatever comes until 40, asked as a child, about its first trade and as an adult.
fn whole_game(seed: u32, rules: [bool; 5]) -> Option<World> {
    let [property, deals, landlords, remembrance, customs] = rules;
    let options = CampaignOptions {
        holdings: property,
        posts: property,
        deals,
        landlords,
        // Workshops of families came right before customs.
        bosses: customs,
        remembrance,
        daily_bread: false,
        customs,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.use_end_month(LONG_END_MONTH).unwrap();
    world.expect_next(0).unwrap();
    let (mut young, mut trade, mut grown) = (0, 0, 0);
    let mut property = [0; 2];
    let mut asked_customs = 0;
    for day in 0..60 * DAYS {
        if let Some(id) = world.campaign()?.followed() {
            if !world.alive(id) {
                world.carry_on().ok()?;
                continue;
            }
            while let Some(kind) = world.moment_kind(id) {
                property[0] += u32::from(kind == MomentKind::Deal);
                property[1] += u32::from(kind == MomentKind::Rent);
                asked_customs += u32::from(kind == MomentKind::Custom);
                *match kind {
                    MomentKind::FirstTrade => &mut trade,
                    kind if MomentKind::YOUNG.contains(&kind) => &mut young,
                    _ => &mut grown,
                } += 1;
                if world.answer(id, Some(day as usize % 3)).is_err() {
                    world.answer(id, None).unwrap();
                }
            }
            if world.year_due(id) {
                let page = world.year_page(id)?;
                let pick = page.options.get(day as usize % page.options.len().max(1));
                let picks = pick.map_or(0, |option| 1 << option.index);
                if world.plan_year(id, picks).is_err() {
                    world.begin_year(id).unwrap();
                }
            }
            if world.person(id).age(world.month()) >= 40 {
                if deals {
                    // Both left to character, and one taken back.
                    world.delegate(id, MomentKind::Deal, true).unwrap();
                    world.delegate(id, MomentKind::Rent, true).unwrap();
                    world.delegate(id, MomentKind::Deal, false).unwrap();
                }
                break;
            }
        }
        world.advance_day();
    }
    let whole = young >= 3 && trade == 1 && grown >= 4;
    let kept = world.campaign()?.remembrance_totals();
    let remembers = !remembrance || kept.kept >= 20 && (customs || kept.ended >= 1);
    // Tables begun, laid and handed on, and the followed life asked about one.
    let tables = world.campaign()?.custom_totals();
    let shares = !customs || asked_customs >= 1 && tables.laid >= 20 && tables.handed_on >= 1;
    // `game_deals` and `game_landlords` keep the offers and rents; the last is there for its days.
    let asked = !deals || remembrance || property[0] >= 2 && property[1] >= 1;
    (whole && remembers && shares && asked).then_some(world)
}

/// Whether a save is already frozen. One searched for among many islands is not looked for again: it stays
/// as it is, and today's rules may need another island.
fn frozen(name: &str) -> bool {
    dir().join(format!("{name}.save")).exists()
}

/// Today's whole game, lived until a town has chartered another and a ruler has struck coin, and a
/// year more: in the save there are more towns than were founded.
fn new_towns(seed: u32) -> Option<World> {
    let mut world =
        World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    world.use_end_month(LONG_END_MONTH).unwrap();
    let came = |world: &World| {
        let mut events = world.campaign().unwrap().events();
        let minted = events.any(|event| event.kind == EventKind::Mint);
        minted && world.town_count() > strata_sim::demo_world::TOWN_COUNT
    };
    for _ in 0..40 {
        for _ in 0..DAYS {
            world.advance_day();
        }
        if came(&world) {
            for _ in 0..DAYS {
                world.advance_day();
            }
            return Some(world);
        }
    }
    None
}

/// A new game where the fish has an owner, lived for 45 years: boats that sell at the landing, towns
/// that take up the stalls and one that went back to the shore.
fn fish_trade(seed: u32) -> Option<World> {
    let options = CampaignOptions {
        fish_trade: true,
        // Frozen before customs joined the game.
        customs: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..45 * DAYS + 100 {
        world.advance_day();
    }
    let totals = world.campaign()?.fish_totals();
    let whole = totals.at_stalls > 0 && totals.closed > 0 && totals.given > totals.shared;
    whole.then_some(world)
}

/// A new game where somebody who runs a workshop of their family's answers whatever it asks for eight
/// years, leaves it to character and takes it back.
fn bosses(seed: u32) -> Option<World> {
    // Frozen before customs joined the game.
    let options = CampaignOptions {
        customs: false,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    world.use_end_month(LONG_END_MONTH).unwrap();
    let owner = |world: &World| {
        let campaign = world.campaign()?;
        let mut shops = (0..world.town_count()).flat_map(|town| campaign.workshops(town));
        shops.find_map(|shop| {
            let id = shop.boss?;
            (campaign.household_part(id, shop.holding?) > 0).then_some(id)
        })
    };
    let mut id = None;
    for _ in 0..40 * DAYS {
        world.advance_day();
        id = owner(&world);
        if id.is_some() {
            break;
        }
    }
    let id = id?;
    world.follow(id).unwrap();
    let mut asked = 0;
    for day in 0..8 * DAYS {
        if !world.alive(id) {
            return None;
        }
        while let Some(kind) = world.moment_kind(id) {
            asked += u32::from(kind == MomentKind::Shop);
            if world.answer(id, Some(day as usize % 3)).is_err() {
                world.answer(id, None).unwrap();
            }
        }
        if world.year_due(id) {
            world.begin_year(id).unwrap();
        }
        world.advance_day();
    }
    world.delegate(id, MomentKind::Shop, true).unwrap();
    world.delegate(id, MomentKind::Shop, false).unwrap();
    (asked >= 3).then_some(world)
}

#[test]
#[ignore = "writes the frozen saves; run once per new ruleset with STRATA_WRITE_FIXTURES=1"]
fn write_save_fixtures() {
    if std::env::var("STRATA_WRITE_FIXTURES").is_err() {
        return;
    }
    let layer = |set: fn(&mut CampaignOptions)| {
        let mut options = none();
        set(&mut options);
        play(only(options), 2, false)
    };
    let mut worlds: Vec<(&str, Vec<u8>)> = Vec::new();
    let mut monthly = World::new(3, 300);
    for month in 0..30 {
        if month % 5 == 1 {
            let _ = monthly.decree(month as usize % TOWN_COUNT, Decree::Shelter);
        }
        monthly.advance();
    }
    worlds.push(("monthly", replay::encode(&monthly)));
    worlds.push(("daily", replay::encode(&only(none()))));
    let mut daily = only(none());
    for _ in 0..40 {
        daily.advance_day();
    }
    let _ = daily.send_grain(0, 1);
    for _ in 0..40 {
        daily.advance_day();
    }
    worlds.push(("supply", replay::encode(&daily)));
    worlds.push((
        "well",
        replay::encode(&until(dry(), |world| {
            (0..TOWN_COUNT).any(|town| world.irrigate(town).is_ok())
        })),
    ));
    worlds.push((
        "relocation",
        replay::encode(&until(dry(), |world| {
            let ids: Vec<usize> = world.people().map(|(id, _)| id).take(400).collect();
            ids.into_iter()
                .any(|id| (0..TOWN_COUNT).any(|town| world.relocate_household(id, town).is_ok()))
        })),
    ));
    worlds.push((
        "sea",
        replay::encode(&until(only(none()), |world| {
            (0..TOWN_COUNT).any(|from| {
                (0..TOWN_COUNT).any(|to| from != to && world.send_sea_grain(from, to).is_ok())
            })
        })),
    ));
    worlds.push((
        "all_layers",
        replay::encode(&play(only(CampaignOptions::ALL), 2, false)),
    ));
    worlds.push(("careers", replay::encode(&layer(|o| o.careers = true))));
    worlds.push(("trade", replay::encode(&layer(|o| o.trade = true))));
    worlds.push(("state", replay::encode(&layer(|o| o.state = true))));
    worlds.push(("justice", replay::encode(&layer(|o| o.justice = true))));
    worlds.push(("rumors", replay::encode(&layer(|o| o.rumors = true))));
    worlds.push(("unrest", replay::encode(&layer(|o| o.unrest = true))));
    worlds.push(("polity", replay::encode(&layer(|o| o.polity = true))));
    worlds.push(("council", replay::encode(&layer(|o| o.council = true))));
    worlds.push(("rebellion", replay::encode(&layer(|o| o.rebellion = true))));
    worlds.push(("diplomacy", replay::encode(&layer(|o| o.diplomacy = true))));
    worlds.push(("migration", replay::encode(&layer(|o| o.migration = true))));
    worlds.push(("funerals", replay::encode(&layer(|o| o.funerals = true))));
    worlds.push(("floods", replay::encode(&layer(|o| o.floods = true))));
    worlds.push(("spoilage", replay::encode(&layer(|o| o.spoilage = true))));
    worlds.push(("epidemics", replay::encode(&layer(|o| o.epidemics = true))));
    worlds.push(("volcano", replay::encode(&layer(|o| o.volcano = true))));
    worlds.push(("fire", replay::encode(&layer(|o| o.fire = true))));
    worlds.push(("damage", replay::encode(&layer(|o| o.damage = true))));
    worlds.push(("aftermath", replay::encode(&layer(|o| o.aftermath = true))));
    worlds.push(("economy", replay::encode(&layer(|o| o.economy = true))));
    let game = |options: CampaignOptions| {
        let mut world = World::new_seeded_campaign(11, 1_100, Difficulty::Historical, options);
        let tiles = world.campaign().unwrap().terrain().tiles.len();
        if (0..tiles).any(|tile| world.found_puerto(tile).is_ok()) {
            let campaign = world.campaign().unwrap();
            let work = (0..tiles).find(|&tile| campaign.work_bonus(tile, WorkKind::Farm).is_ok());
            if let Some(tile) = work {
                let _ = world.build_puerto(tile, WorkKind::Farm);
            }
        }
        play(world, 3, true)
    };
    worlds.push(("game", replay::encode(&game(CampaignOptions::GAME))));
    worlds.push(("game_format2", replay::encode(&game(CampaignOptions::GAME))));
    worlds.push(("game_long", {
        // A game of 200 years: its last month travels in the header.
        let mut world =
            World::new_seeded_campaign(11, 1_100, Difficulty::Historical, CampaignOptions::GAME);
        world.use_end_month(LONG_END_MONTH).unwrap();
        replay::encode(&play(world, 3, true))
    }));
    worlds.push((
        "game_price_signal",
        replay::encode(&game(CampaignOptions {
            price_signal: true,
            ..CampaignOptions::GAME
        })),
    ));
    worlds.push(("game_empty_hamlets", {
        // Saved in year 43, with hamlet houses standing empty.
        let mut world =
            World::new_seeded_campaign(11, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..14_200 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_climate", {
        // Climate cycles and indexation, saved in year 61, once the coin per head has fallen.
        let mut world =
            World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..60 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_diet", {
        // What everyone eats, saved in year 21, once a generation has grown up on the island.
        let mut world =
            World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..20 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_necessity", {
        // Households that feel their hunger together, saved in year 21.
        let options = CampaignOptions {
            necessity: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        for _ in 0..20 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_credit", {
        // Loans from favours to banks, saved in year 99, with banks open and debts on the books.
        let options = CampaignOptions {
            credit: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        for _ in 0..98 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_provision", {
        // Greedy and kind lenders and grain bought, given and owed between towns, saved in year 80.
        let mut world =
            World::new_seeded_campaign(28, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..80 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_drive", {
        // Work by need and ambition, not for want of comfort, saved in year 21.
        let options = CampaignOptions {
            drive: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        for _ in 0..20 * DAYS + 100 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("game_goods", {
        // Ovens at home, neighbours who bake and the towns' workshops, with the hands that work them,
        // saved in year 61, with an order for a workshop and a ban on brewing.
        let options = CampaignOptions {
            goods: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        let (mut opened, mut banned) = (false, false);
        for _ in 0..60 * DAYS + 100 {
            world.advance_day();
            let towns = 0..world.town_count();
            for town in towns {
                opened = opened || world.order_workshop(town, WorkshopKind::Mill, true).is_ok();
                banned = banned || world.ban_brewing(town, true).is_ok();
            }
        }
        assert!(opened && banned);
        replay::encode(&world)
    }));
    worlds.push(("game_era_steps", {
        // The frozen file is seed 8, written before provision joined the game; now it is seed 13,
        // without what joined later (ties, property and named posts).
        // A long game whose island holds the last era's techniques too soon, saved in year 104, when it
        // has climbed the seven eras one at a time.
        let options = CampaignOptions {
            era_steps: true,
            ties: false,
            survival: false,
            refuge: false,
            bosses: false,
            holdings: false,
            posts: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(13, 1_100, Difficulty::Gentle, options);
        world.use_end_month(LONG_END_MONTH).unwrap();
        for _ in 0..104 * DAYS {
            world.advance_day();
        }
        assert_eq!(world.campaign().unwrap().era_index(), 6);
        replay::encode(&world)
    }));
    worlds.push(("game_holdings", {
        // Fields and houses with owners, saved in year 41, with a rent raised, a thing sold and
        // another bought by order.
        let options = CampaignOptions {
            holdings: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        let mut ordered = [false; 3];
        for day in 0..40 * DAYS + 100 {
            world.advance_day();
            if day % 28 != 0 || ordered == [true; 3] {
                continue;
            }
            // Orders are the followed household's: its field's owner gives the first two, and
            // whoever has most coin the last.
            let things = world.campaign().unwrap().holdings().len();
            for id in 0..things {
                let campaign = world.campaign().unwrap();
                let owner = match campaign.holdings()[id].parts[0].owner {
                    Owner::Person(owner) => owner,
                    _ => continue,
                };
                let buyer = campaign.buyers(&world, id).first().map(|&(who, _)| who);
                let Some(buyer) = buyer else {
                    continue;
                };
                if !(ordered[0] && ordered[1]) && world.follow(owner).is_ok() {
                    ordered[0] = ordered[0] || world.set_rent(id, 300).is_ok();
                    ordered[1] = ordered[1] || world.sell_holding(id, buyer).is_ok();
                } else if !ordered[2] && world.follow(buyer).is_ok() {
                    ordered[2] = world.buy_holding(id, buyer).is_ok();
                }
            }
        }
        assert_eq!(ordered, [true; 3]);
        replay::encode(&world)
    }));
    worlds.push(("game_posts", {
        // The game with property and posts: people at the head of each post, one of
        // them named by order, fields and houses with owners. Saved in year 60.
        let mut world =
            World::new_seeded_campaign(12, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let mut named = false;
        for day in 0..60 * DAYS + 100 {
            world.advance_day();
            if named || day % 28 != 0 {
                continue;
            }
            for (town, post) in (0..5).flat_map(|t| Post::ALL.map(|post| (t, post))) {
                let all = world.campaign().unwrap().candidates(&world, town, post);
                named = named
                    || all
                        .iter()
                        .any(|who| world.name_to_post(town, post, who.person).is_ok());
            }
        }
        assert!(named);
        replay::encode(&world)
    }));
    worlds.push(("game_lore", {
        // The game with the careers of the land and of the town, which teach their towns. Someone takes up
        // mining by order. Saved in year 45, past the first two eras.
        let options = CampaignOptions {
            deals: false,
            landlords: false,
            bosses: false,
            survival: false,
            refuge: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(21, 1_100, Difficulty::Gentle, options);
        for _ in 0..DAYS {
            world.advance_day();
        }
        let beginner = |world: &World, id: usize| {
            let job = world.campaign().unwrap().job(id);
            job.is_some_and(|job| job.rank == 1 && job.track != 8)
        };
        let ids: Vec<usize> = world.people().map(|(id, _)| id).collect();
        assert!(ids.into_iter().any(|id| world.alive(id)
            && beginner(&world, id)
            && world.choose_track(id, 8).is_ok()));
        for _ in 0..44 * DAYS + 100 {
            world.advance_day();
        }
        let campaign = world.campaign().unwrap();
        assert!(campaign.lore_enabled() && campaign.era_history().len() >= 2);
        replay::encode(&world)
    }));
    worlds.push(("game_promotions", {
        // Seats given by people, one of them the followed life, saved in year 9: answers and the
        // wide delegation tag are in the file.
        let options = CampaignOptions {
            promotions: true,
            choices: true,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        let senior = |world: &World| {
            let campaign = world.campaign().unwrap();
            world
                .residents(0)
                .filter(|&id| world.person(id).age(world.month()) < 60)
                .max_by_key(|&id| campaign.job(id).map_or(0, |job| job.rank))
                .unwrap()
        };
        let mut id = usize::MAX;
        for day in 0..8 * DAYS + 100 {
            if day >= 40 && (id == usize::MAX || !world.alive(id)) {
                id = senior(&world);
                world.follow(id).unwrap();
            }
            if day >= 40 && world.moment(id).is_some() {
                world.answer(id, Some(0)).unwrap();
            }
            if day == 7 * DAYS {
                world.delegate(id, MomentKind::Promotion, true).unwrap();
            }
            world.advance_day();
        }
        replay::encode(&world)
    }));
    // Every kind of moment answered under the rules `--decisiones` had then, and a hundred days more.
    // `game_surprises.save` is frozen from seed 12, before credit and drive joined the game, and plays
    // by the first rules of surprises (level 0); `game_surprises_1`, of seed 47 before ties joined the
    // game, by those of level 1. No save of either can be written any more: were a file lost, git has
    // it. In the third a day of bread costs what the market charges (level 2).
    if !frozen("game_surprises_2") {
        let (mut world, asked) = every_kind::play(7, 30);
        assert!(every_kind::all_asked(&asked), "{asked:?}");
        for _ in 0..100 {
            world.advance_day();
        }
        worlds.push(("game_surprises_2", replay::encode(&world)));
    }
    worlds.push(("game_one_flag_word", {
        // Two years of the game, frozen before any save had a second word of flags:
        // `tests/psyche/saves.rs` checks that a save without those layers keeps every byte.
        let options = CampaignOptions {
            credit: false,
            necessity: false,
            ..CampaignOptions::GAME
        };
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        for _ in 0..2 * DAYS {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    // The first was made before property and named posts joined the game; the second has them,
    // the third asks about offers and rents too, in the fourth very old rent debts end, and in the
    // next the towns keep the days of their calamities, and in the last they lay their tables.
    for (name, rules) in [
        ("game_decisions", [false; 5]),
        ("game_decisions_1", [true, false, false, false, false]),
        ("game_deals", [true, true, false, false, false]),
        ("game_landlords", [true, true, true, false, false]),
        ("game_remembrance", [true, true, true, true, false]),
        ("game_customs", [true; 5]),
    ] {
        if frozen(name) {
            continue;
        }
        let world = (1..=30)
            .find_map(|seed| whole_game(seed, rules))
            .expect("a life asked as a child and as an adult");
        worlds.push((name, replay::encode(&world)));
    }
    // Children who fend for themselves, and those somebody takes in.
    if !frozen("game_refuge") {
        let world = (1..=30).find_map(fending);
        let world = world.expect("a life that decides, on an island that shelters");
        worlds.push(("game_refuge", replay::encode(&world)));
    }
    if !frozen("game_bosses") {
        let world = (1..=30).find_map(bosses).expect("a boss who is asked");
        worlds.push(("game_bosses", replay::encode(&world)));
    }
    // Fish with an owner, saved in year 46: four towns sell their fish at the stalls by then and one
    // is back at the shore.
    if !frozen("game_fish_trade") {
        let world = (1..=30).find_map(fish_trade);
        let world = world.expect("an island that sells its fish at the stalls");
        worlds.push(("game_fish_trade", replay::encode(&world)));
    }
    // The game with daily bread, on an island where one town was left without coin.
    if !frozen("game_daily_bread") {
        let mut world =
            World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        world.use_end_month(LONG_END_MONTH).unwrap();
        for _ in 0..30 * DAYS {
            world.advance_day();
        }
        worlds.push(("game_daily_bread", replay::encode(&world)));
    }
    // The game of 2026-12-31, saved in the year when every founding town tells of somebody and a child
    // who was told has grown up and told it in turn.
    if !frozen("game_fame") {
        let mut world =
            World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let told = |world: &World| {
            let campaign = world.campaign().unwrap();
            let everywhere = (0..TOWN_COUNT).all(|town| campaign.fames(town).count() > 0);
            let totals = campaign.fame_totals();
            everywhere && totals.told > 1_000 && totals.passed_on.iter().sum::<u32>() > 0
        };
        let year = (1..=80).find(|_| {
            for _ in 0..DAYS {
                world.advance_day();
            }
            told(&world)
        });
        year.expect("stories that go from one to another");
        worlds.push(("game_fame", replay::encode(&world)));
    }
    if !frozen("game_new_towns") {
        let world = (1..=30).find_map(new_towns);
        let world = world.expect("an island that charters a town and strikes coin");
        worlds.push(("game_new_towns", replay::encode(&world)));
    }
    // These files keep the seed they were made with: another set of rules may need another.
    if !frozen("game_ties") {
        let world = (1..=30).find_map(ties).expect("an island with visits");
        worlds.push(("game_ties", replay::encode(&world)));
    }
    if !frozen("game_psyche") {
        let world = (1..=30).find_map(inner_life);
        let world = world.expect("an island with visits and feelings");
        worlds.push(("game_psyche", replay::encode(&world)));
    }
    if !frozen("game_childhood") {
        let world = (1..=30).find_map(childhood);
        let world = world.expect("an island that shows it all");
        worlds.push(("game_childhood", replay::encode(&world)));
    }
    if !frozen("game_childhood_surprises") {
        let world = (1..=30).find_map(childhood_surprises);
        let world = world.expect("a childhood that is asked it all");
        worlds.push(("game_childhood_surprises", replay::encode(&world)));
    }
    worlds.push((
        "game_eras",
        replay::encode(&game(CampaignOptions {
            era_rules: true,
            discoveries: true,
            land: false,
            offices: false,
            ..CampaignOptions::GAME
        })),
    ));
    for (name, version) in [
        ("archipelago", 31),
        ("varied_map", 32),
        ("watersheds", 33),
        ("river_climate", 34),
    ] {
        worlds.push((name, handmade(version, 5, 300, 200, Some(0))));
    }
    worlds.push(("lineage", {
        let mut world = only(none());
        for _ in 0..10 {
            world.advance_day();
        }
        let followed = world.people().nth(3).map(|(id, _)| id);
        if let Some(id) = followed {
            let _ = world.follow(id);
        }
        for _ in 0..10 {
            world.advance_day();
        }
        replay::encode(&world)
    }));
    worlds.push(("shipping", {
        let world = play(
            World::new_seeded_campaign(9, 400, Difficulty::Gentle, none()),
            1,
            true,
        );
        replay::encode(&world)
    }));
    worlds.push(("cards", {
        let mut world = only(none());
        for day in 0..2 * DAYS {
            let holder = world
                .people()
                .find(|(id, person)| person.died.is_none() && world.card(*id).is_some())
                .map(|(id, _)| id);
            if let Some(person) = holder {
                let _ = world.choose_card(person, day as usize % 2);
            }
            world.advance_day();
        }
        replay::encode(&world)
    }));
    // Files already frozen stay as they are: a new save layout or ruleset adds files.
    let out = dir();
    fs::create_dir_all(&out).unwrap();
    let mut lines: Vec<String> = fs::read_to_string(out.join("expected.txt"))
        .map(|text| text.lines().map(str::to_string).collect())
        .unwrap_or_else(|_| {
            vec![
                "# file ruleset digest (replay::state_digest of the world the save reaches)".into(),
            ]
        });
    for (name, bytes) in worlds {
        let file = format!("{name}.save");
        if out.join(&file).exists() {
            continue;
        }
        let ruleset = u32::from_le_bytes(bytes[8..12].try_into().unwrap()) & 0xFFFF;
        let world = replay::restore(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        fs::write(out.join(&file), &bytes).unwrap();
        lines.push(format!(
            "{file} {ruleset} {}",
            hex(replay::state_digest(&world))
        ));
    }
    fs::write(out.join("expected.txt"), lines.join("\n") + "\n").unwrap();
}
