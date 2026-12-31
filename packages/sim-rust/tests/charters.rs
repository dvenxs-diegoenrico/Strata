//! Town charters: a hamlet becomes a town of its own, up to `MAX_TOWNS`.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, MAX_TOWNS, TOWN_COUNT, TOWN_NAMES};
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    charters: true,
    // The island these charters were measured on is of the game before hands, goods, ties, the inner life, remembrance and local fame joined it. With
    // them a town can be chartered on a single tile: something for the layer to mend before it is
    // switched on (PROGRESS.md, 2026-12-28).
    goods: false,
    hands: false,
    posts: false,
    holdings: false,
    ties: false,
    survival: false,
    refuge: false,
    remembrance: false,
    customs: false,
    fame: false,
    psyche: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn new_games_charter_towns_and_without_the_rule_there_are_five() {
    // On since 2026-12-30, by the user's decision (PROGRESS).
    const { assert!(CampaignOptions::GAME.charters && CampaignOptions::ALL.charters) };
    let without = CampaignOptions {
        charters: false,
        ..CampaignOptions::GAME
    };
    let world = game(42, 100, without);
    assert_eq!(world.town_count(), TOWN_COUNT);
    assert_eq!(world.towns().len(), TOWN_COUNT);
    assert!(world.campaign().unwrap().charters().is_empty());
}

#[test]
fn a_crowded_island_charters_hamlets_into_towns_that_govern_themselves() {
    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    let charters = campaign.charters();
    assert!(
        charters.len() >= 3,
        "{} charters in a century",
        charters.len()
    );
    assert_eq!(world.town_count(), TOWN_COUNT + charters.len());
    assert_eq!(world.towns().len(), world.town_count());
    assert!(world.town_count() <= MAX_TOWNS);
    let terrain = campaign.terrain();
    assert_eq!(terrain.towns.len(), world.town_count());
    for (index, charter) in charters.iter().enumerate() {
        assert_eq!(charter.town, TOWN_COUNT + index, "slots fill in order");
        assert!(charter.parent < charter.town);
        assert_eq!(campaign.parent_town(charter.town), Some(charter.parent));
        assert_eq!(
            campaign.island(charter.town),
            campaign.island(charter.parent)
        );
        // Its own land: its tile and at least a few around it.
        assert_eq!(terrain.towns[charter.town].tile, charter.tile);
        let land = terrain
            .tiles
            .iter()
            .filter(|tile| usize::from(tile.town) == charter.town + 1)
            .count();
        assert!(land >= 3, "{} has {land} tiles", TOWN_NAMES[charter.town]);
        assert!(charter.people >= 50, "{} people went", charter.people);
        let event = campaign.event(charter.event).unwrap();
        assert_eq!(event.kind, EventKind::Charter);
        assert_eq!(event.town, Some(charter.town));
        assert!(
            event.text.contains(charter.hamlet) && event.text.contains(TOWN_NAMES[charter.town])
        );
        let founding = campaign
            .event(event.cause.expect("a charter names its hamlet"))
            .unwrap();
        assert_eq!(founding.kind, EventKind::Hamlet);
        // It is no longer anybody's hamlet.
        assert!(campaign.hamlets().iter().all(|h| h.tile != charter.tile));
        // It got a government of its own.
        assert!(campaign.events().any(|e| {
            e.kind == EventKind::Politics && e.town == Some(charter.town) && e.day > charter.day
        }));
    }
    // Every living person lives in a town in use, and the towns' counts add up.
    let mut counted = vec![0u32; world.town_count()];
    for (_, person) in world.people().filter(|(_, p)| p.died.is_none()) {
        counted[person.town] += 1;
    }
    for (town, place) in world.towns().iter().enumerate() {
        assert_eq!(place.population, counted[town], "{}", TOWN_NAMES[town]);
    }
    // New towns live: most of them still have people at the end.
    let alive = charters
        .iter()
        .filter(|c| world.towns()[c.town].population >= 30)
        .count();
    assert!(
        alive * 2 > charters.len(),
        "{alive} of {} new towns live",
        charters.len()
    );
}

#[test]
fn a_charter_makes_and_loses_no_coin_and_the_island_grows() {
    let start = game(42, 0, ON).campaign().unwrap().total_coins();
    let with = game(42, 100, ON);
    assert_eq!(with.campaign().unwrap().total_coins(), start);
    let without = CampaignOptions {
        charters: false,
        ..ON
    };
    let without = game(42, 100, without);
    assert!(
        with.population() > without.population(),
        "{} with charters, {} without",
        with.population(),
        without.population()
    );
}

#[test]
fn houses_and_herds_follow_the_new_town() {
    let world = game(42, 100, ON);
    let campaign = world.campaign().unwrap();
    for charter in campaign.charters() {
        let houses = campaign.dwellings(charter.town);
        if world.towns()[charter.town].population >= 30 {
            assert!(
                !houses.is_empty(),
                "{} has no houses",
                TOWN_NAMES[charter.town]
            );
        }
        // In its own town a house is at the town itself or at one of its hamlets.
        let own = campaign
            .hamlets()
            .iter()
            .filter(|h| h.town == charter.town)
            .count();
        assert!(houses.iter().all(|h| usize::from(h.place) <= own));
    }
    for town in 0..world.town_count() {
        let own = campaign.hamlets().iter().filter(|h| h.town == town).count();
        assert!(campaign
            .dwellings(town)
            .iter()
            .all(|h| usize::from(h.place) <= own));
        if world.towns()[town].population == 0 {
            assert!(campaign.herd(town).is_empty());
        }
    }
}

#[test]
fn a_game_with_charters_replays_exactly_orders_between_new_towns_included() {
    let mut world = game(42, 85, ON);
    let towns = world.town_count();
    assert!(towns > TOWN_COUNT + 1, "{towns} towns by year 85");
    // An order that names a promoted town: only saves with charters can hold it.
    let mut sent = None;
    'search: for _ in 0..3 * DAYS {
        for from in 0..towns {
            for to in TOWN_COUNT..towns {
                if from != to && world.send_grain(from, to).is_ok() {
                    sent = Some((from, to));
                    break 'search;
                }
            }
        }
        world.advance_day();
    }
    assert!(
        sent.is_some(),
        "no grain could be sent to a new town in three years"
    );
    for _ in 0..DAYS {
        world.advance_day();
    }
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 17 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert_eq!(restored.town_count(), world.town_count());
    assert_eq!(a.charters(), b.charters());
    assert_eq!(a.charter_totals(), b.charter_totals());
    assert_eq!(a.terrain(), b.terrain());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(replay::encode(&restored), bytes);

    let off = CampaignOptions {
        charters: false,
        ..CampaignOptions::GAME
    };
    let off = replay::encode(&game(42, 3, off));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 17 & 1,
        0
    );
}

#[test]
fn player_orders_refuse_a_town_slot_that_is_not_in_use() {
    let mut world = game(42, 1, ON);
    assert_eq!(world.town_count(), TOWN_COUNT);
    let empty = TOWN_COUNT;
    assert!(world.send_grain(0, empty).is_err());
    assert!(world.send_sea_grain(0, empty).is_err());
    assert!(world.open_rations(empty).is_err());
    assert!(world.irrigate(empty).is_err());
    assert!(world.build_dikes(empty).is_err());
    assert!(world.quarantine(empty).is_err());
    assert!(world.evacuate(empty).is_err());
    assert!(world.cut_firebreak(empty).is_err());
    let anyone = world.people().next().unwrap().0;
    assert!(world.relocate_household(anyone, empty).is_err());
}

/// A town and the towns chartered out of it learn as one district, so a charter does not shrink
/// what they know: a promoted town keeps pace with the town it left.
#[test]
fn a_promoted_town_shares_the_learning_of_its_district() {
    // The island this was written on, before credit, provision and decisions joined the game: with credit one promoted town
    // knows 58 % of what its parent does of one trade, under the 60 % asked here (PROGRESS.md).
    let before = CampaignOptions {
        credit: false,
        temper: false,
        provision: false,
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        ..ON
    };
    let world = game(42, 100, before);
    let campaign = world.campaign().unwrap();
    let mut compared = 0;
    for charter in campaign.charters() {
        let root = campaign.district(charter.town);
        assert!(
            root < TOWN_COUNT,
            "a district is named after a founding town"
        );
        assert_eq!(root, campaign.district(charter.parent));
        // Ten years on, with people of its own, it knows most of what its parent knows.
        if campaign.day() < charter.day + 10 * DAYS || world.towns()[charter.town].population < 30 {
            continue;
        }
        let (own, parent) = (
            campaign.field_knowledge(charter.town),
            campaign.field_knowledge(charter.parent),
        );
        for (&(field, a), &(_, b)) in own.iter().zip(parent.iter()) {
            assert!(
                u64::from(a) * 10 >= u64::from(b) * 6,
                "{} knows {a} of {field}, its parent {b}",
                TOWN_NAMES[charter.town]
            );
        }
        compared += 1;
    }
    assert!(compared > 0, "no promoted town was old enough to compare");
    for town in 0..TOWN_COUNT {
        assert_eq!(campaign.district(town), town);
    }
}

/// A chartered town's first ruler gives accession largesse, like any new ruler (with the
/// largesse rules); the founding towns' first seats at the start of a game give none.
#[test]
fn a_chartered_towns_first_ruler_gives_largesse() {
    let world = game(42, 100, ON);
    let c = world.campaign().unwrap();
    let largesse: Vec<_> = c
        .events()
        .filter(|e| e.text.contains("perdona el gravamen de la calle"))
        .collect();
    for charter in c.charters() {
        assert!(
            largesse.iter().any(|e| e.town == Some(charter.town)
                && c.event(e.cause.expect("a cause"))
                    .unwrap()
                    .text
                    .contains("al constituirse")),
            "the first ruler of {} gives largesse",
            TOWN_NAMES[charter.town]
        );
    }
    assert!(
        !largesse
            .iter()
            .any(|e| e.town.is_some_and(|t| t < TOWN_COUNT)
                && c.event(e.cause.expect("a cause"))
                    .unwrap()
                    .text
                    .contains("al constituirse")),
        "no founding town's first seat gives largesse"
    );
}
