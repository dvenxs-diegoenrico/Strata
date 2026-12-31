//! Discovery layer: techniques held by each town's practitioners, lost without them, and eras
//! named after what the island holds (DESIGN §9).
use strata_sim::campaign::{self, CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::hash::Hasher;
use strata_sim::{lab, replay};

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    discoveries: true,
    // Goods bring the letters ladder with them, and hands the ecology.
    goods: false,
    hands: false,
    posts: false,
    holdings: false,
    land: false,
    offices: false,
    later_eras: false,
    letters: false,
    politics: false,
    learned_health: false,
    treasury: false,
    posito: false,
    hamlets: false,
    building: false,
    husbandry: false,
    wounds: false,
    largesse: false,
    charters: false,
    mint: false,
    price_signal: false,
    ecology: false,
    diseases: false,
    indexation: false,
    climate: false,
    diet: false,
    credit: false,
    provision: false,
    choices: false,
    // This save layout has no flag for them.
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    necessity: false,
    drive: false,
    ties: false,
    survival: false,
    refuge: false,
    remembrance: false,
    daily_bread: false,
    customs: false,
    fame: false,
    psyche: false,
    ..CampaignOptions::ALL
};

fn run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_word(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[8..12].try_into().unwrap())
}

fn reseal(bytes: &[u8], word: u32) -> Vec<u8> {
    let mut data = bytes[..bytes.len() - 8].to_vec();
    data[8..12].copy_from_slice(&word.to_le_bytes());
    for part in Hasher::default().bytes(&data).digest_parts() {
        data.extend_from_slice(&part.to_le_bytes());
    }
    data
}

#[test]
fn discoveries_never_mint_or_burn_money() {
    let start = World::new_campaign_with_options(4, 1_100, Difficulty::Gentle, ON)
        .campaign()
        .unwrap()
        .total_coins();
    let world = run(4, 40, ON);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn the_layer_replays_exactly_and_is_flagged_in_bit_19() {
    let world = run(5, 30, ON);
    let bytes = replay::encode_legacy(&world);
    assert_eq!(version_word(&bytes) >> 19 & 1, 1);
    let restored = replay::restore(&bytes).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.discoveries_enabled());
    for town in 0..TOWN_COUNT {
        assert_eq!(a.techniques(town), b.techniques(town));
        assert_eq!(a.field_knowledge(town), b.field_knowledge(town));
    }
    assert_eq!(a.current_era(), b.current_era());
    assert!(a.events().eq(b.events()));
    assert_eq!(replay::encode_legacy(&restored), bytes);
    assert_eq!(
        replay::encode_legacy(&run(5, 30, ON)),
        bytes,
        "same seed, same history"
    );
}

#[test]
fn without_the_layer_nothing_changes_in_the_header_or_the_chronicle() {
    let off = CampaignOptions {
        discoveries: false,
        goods: false,
        ..CampaignOptions::ALL
    };
    let world = run(5, 20, off);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.discoveries_enabled() && campaign.current_era().is_none());
    assert!(campaign.techniques(0).is_empty());
    assert!(!campaign
        .events()
        .any(|e| matches!(e.kind, EventKind::Discovery | EventKind::Era)));
    assert_eq!(version_word(&replay::encode_legacy(&world)) >> 19 & 1, 0);
}

#[test]
fn a_forged_header_without_careers_is_refused() {
    let world = run(3, 1, CampaignOptions::NONE);
    let bytes = replay::encode_legacy(&world);
    let word = version_word(&bytes);
    assert!(replay::restore(&reseal(&bytes, word)).is_ok());
    assert!(replay::restore(&reseal(&bytes, word | 1 << 19)).is_err());
}

#[test]
fn a_town_only_holds_a_technique_with_its_prerequisites() {
    for seed in [1, 2, 3] {
        let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Gentle, ON);
        for _ in 0..60 {
            for _ in 0..DAYS {
                world.advance_day();
            }
            let campaign = world.campaign().unwrap();
            for town in 0..TOWN_COUNT {
                let held = campaign.techniques(town);
                for id in &held {
                    for need in campaign.technique_needs(id).unwrap() {
                        let ok = match need.strip_prefix("medicine.t") {
                            Some(tier) => campaign.medicine_tier() >= tier.parse().unwrap(),
                            None => held.contains(&need.as_str()),
                        };
                        assert!(ok, "seed {seed}: town {town} holds {id} without {need}");
                    }
                }
            }
        }
    }
}

#[test]
fn every_discovery_loss_and_era_has_a_cause_in_the_chronicle() {
    let world = run(1, 80, ON);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let by_id = |id: usize| events.iter().find(|e| e.id == id).copied();
    let mut losses = 0;
    for e in &events {
        match e.kind {
            EventKind::Discovery if e.text.contains(" pierde ") => {
                losses += 1;
                let cause = by_id(e.cause.expect("a loss names what was lost")).unwrap();
                assert!(cause.kind == EventKind::Discovery && cause.town == e.town);
            }
            EventKind::Era => {
                let cause = by_id(e.cause.expect("an era names what tipped it")).unwrap();
                assert!(matches!(
                    cause.kind,
                    EventKind::Discovery | EventKind::Medicine | EventKind::Era
                ));
                assert!(cause.id < e.id);
            }
            _ => {}
        }
    }
    let totals = campaign.discovery_totals().unwrap();
    assert_eq!(losses, totals.lost);
    assert!(totals.gained > 0 && totals.era_changes > 0);
}

#[test]
fn top_ranks_wait_for_the_technique_that_opens_them() {
    // (track, technique label in the chronicle) from data/world/discoveries.json.
    let gates = [(0, "contabilidad"), (1, "albañilería"), (2, "escritura")];
    let mut checked = 0;
    for seed in [1, 4] {
        let world = run(seed, 60, ON);
        let events: Vec<_> = world.campaign().unwrap().events().collect();
        for (track, label) in gates {
            let top = format!(" a {} (", campaign::rank_title(track, 6));
            for (i, e) in events.iter().enumerate() {
                if e.kind != EventKind::Career
                    || !e.text.contains(" ascendió ")
                    || !e.text.contains(&top)
                {
                    continue;
                }
                checked += 1;
                let last = events[..i].iter().rev().find(|d| {
                    d.kind == EventKind::Discovery && d.town == e.town && d.text.contains(label)
                });
                assert!(
                    last.is_some_and(|d| d.text.contains(" domina ")),
                    "seed {seed}: {} without {label}",
                    e.text
                );
            }
        }
    }
    assert!(checked > 0, "some top rank must open in 60 years");
}

#[test]
fn the_lab_pulls_in_careers_and_the_game_plays_with_discoveries() {
    let options = lab::parse_rules("discoveries").unwrap();
    assert!(options.discoveries && options.careers);
    // Since the 23 Dec 2026 calibration the layer is part of the game and of `all` (PROGRESS.md).
    let (all, game) = (CampaignOptions::ALL, CampaignOptions::GAME);
    assert!(all.discoveries && game.discoveries && game.careers);
    assert!(!lab::parse_rules("all,-discoveries").unwrap().discoveries);
    let code = lab::share_code(7, &options);
    assert_eq!(lab::parse_share_code(&code).unwrap(), (7, options));
}

#[test]
fn knowledge_stays_local_towns_do_not_converge() {
    // Diffusion only flows between towns in contact (DESIGN §9.3), so after decades the island
    // keeps leaders and laggards instead of one level everywhere.
    for seed in [1, 2, 3] {
        let world = run(seed, 60, CampaignOptions::GAME);
        let campaign = world.campaign().unwrap();
        let living: Vec<usize> = (0..TOWN_COUNT)
            .filter(|&t| world.towns()[t].population > 0)
            .collect();
        let widest = (0..4)
            .map(|field| {
                let k: Vec<u32> = living
                    .iter()
                    .map(|&t| campaign.field_knowledge(t)[field].1)
                    .collect();
                let (max, min) = (*k.iter().max().unwrap(), *k.iter().min().unwrap());
                (max - min) * 1_000 / max.max(1)
            })
            .max()
            .unwrap();
        assert!(
            widest >= 200,
            "seed {seed}: every field within {widest} ‰ across towns"
        );
    }
}

/// Techniques marked late in `data/world/discoveries.json`: printing, steam, banking and on.
const LATE: [&str; 12] = [
    "letters.printing",
    "craft.steam_engine",
    "trade.banking",
    "craft.electricity",
    "letters.broadcast",
    "agriculture.fertilizer",
    "craft.computing",
    "letters.networks",
    "trade.global_markets",
    "craft.automation",
    "agriculture.biotech",
    "letters.synthesis",
];

fn late_held(world: &World) -> usize {
    let c = world.campaign().unwrap();
    (0..TOWN_COUNT)
        .flat_map(|town| c.techniques(town))
        .filter(|id| LATE.contains(id))
        .count()
}

fn game_run(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Eras 4 to 7 now name what they need, and the late techniques that lead there act only in games
/// with the later-eras rules: an older save, played without them, never meets them.
#[test]
fn the_later_eras_have_requirements_and_wait_for_their_rules() {
    assert!(campaign::era_ids()
        .iter()
        .all(|id| campaign::era_reachable(id)));
    assert!(LATE.iter().all(|id| campaign::technique_ids().contains(id)));
    const { assert!(CampaignOptions::GAME.later_eras && CampaignOptions::ALL.later_eras) };
    let without = CampaignOptions {
        later_eras: false,
        ..CampaignOptions::GAME
    };
    let mut reached = 0;
    for seed in 1..=3 {
        let on = game_run(seed, 100, CampaignOptions::GAME);
        assert!(on.campaign().unwrap().later_eras_enabled());
        reached += late_held(&on);
        let off = game_run(seed, 100, without);
        let c = off.campaign().unwrap();
        assert!(!c.later_eras_enabled());
        assert_eq!(
            late_held(&off),
            0,
            "seed {seed}: no late technique without the rules"
        );
        assert!(c.era_index() <= 2, "seed {seed}: no era past the third");
    }
    assert!(reached > 0, "some late technique within a century");
}

/// The rules ride in save layout 2 (extra flag bit 6) and come back on load.
#[test]
fn the_later_eras_flag_survives_a_save() {
    for options in [
        CampaignOptions::GAME,
        CampaignOptions {
            later_eras: false,
            ..CampaignOptions::GAME
        },
    ] {
        let world = game_run(6, 3, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 6 & 1 == 1, options.later_eras);
        let restored = replay::restore(&bytes).unwrap();
        assert_eq!(
            restored.campaign().unwrap().later_eras_enabled(),
            options.later_eras
        );
        assert_eq!(replay::encode(&restored), bytes);
    }
}

#[test]
fn each_era_remembers_who_was_well_off_when_it_began() {
    let mut world =
        World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
    let mut checked = 0;
    for _ in 0..40 * 336 {
        let before = world.campaign().unwrap().era_history().len();
        world.advance_day();
        let campaign = world.campaign().unwrap();
        if campaign.era_history().len() == before {
            continue;
        }
        let coins = |id: usize| {
            let home = campaign.life(id).unwrap().household;
            campaign.household(home).unwrap().coins
        };
        for town in 0..campaign.town_count() {
            let fifth = |n: u8| {
                let of: Vec<u64> = world
                    .people()
                    .filter(|(id, person)| {
                        person.town == town
                            && person.died.is_none()
                            && campaign.purse_at_era(before, *id) == Some(n)
                    })
                    .map(|(id, _)| coins(id))
                    .collect();
                assert!(!of.is_empty());
                of.iter().sum::<u64>() / of.len() as u64
            };
            assert!(fifth(4) > fifth(0), "the richest fifth of town {town}");
        }
        let unborn = world.people().len();
        assert_eq!(campaign.purse_at_era(before, unborn), None);
        assert_eq!(campaign.purse_at_era(before + 1, 0), None);
        checked += 1;
    }
    assert!(checked > 0);
}
