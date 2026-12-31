//! Balance revisions: a save records the rules it was played under and replays with them.
use strata_sim::campaign::{
    track_count, CampaignOptions, Difficulty, BALANCE_REVISION, LATEST_REVISION, RANKS,
};
use strata_sim::demo_world::World;
use strata_sim::hash::Hasher;
use strata_sim::replay;

const DAYS: u32 = 5 * 336;
/// The old save layout (the one these tests write) has no flag for the later eras or the
/// letters ladder, so its games never had them.
const LEGACY: CampaignOptions = CampaignOptions {
    later_eras: false,
    goods: false,
    hands: false,
    posts: false,
    holdings: false,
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
    land: false,
    offices: false,
    lore: false,
    remembrance: false,
    daily_bread: false,
    customs: false,
    fame: false,
    surprises: false,
    promotions: false,
    childhood: false,
    childhood_surprises: false,
    necessity: false,
    drive: false,
    ties: false,
    survival: false,
    refuge: false,
    psyche: false,
    ..CampaignOptions::ALL
};

fn run(revision: Option<u8>) -> World {
    let mut world = World::new_campaign_with_options(7, 1_100, Difficulty::Gentle, LEGACY);
    if let Some(revision) = revision {
        world.use_balance_revision(revision).unwrap();
    }
    for _ in 0..DAYS {
        world.advance_day();
    }
    world
}

fn revision_bits(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes[8..12].try_into().unwrap()) >> 30
}

#[test]
fn new_games_keep_the_default_revision_and_the_old_version_word() {
    let world = run(None);
    assert_eq!(
        world.campaign().unwrap().balance_revision(),
        BALANCE_REVISION
    );
    assert_eq!(
        BALANCE_REVISION, 0,
        "revisions 1 and 2 are still candidates"
    );
    assert_eq!(revision_bits(&replay::encode_legacy(&world)), 0);
}

#[test]
fn a_latest_revision_game_saves_it_and_replays_with_it() {
    let world = run(Some(LATEST_REVISION));
    let bytes = replay::encode_legacy(&world);
    assert_eq!(revision_bits(&bytes), u32::from(LATEST_REVISION));
    let restored = replay::restore(&bytes).unwrap();
    assert_eq!(
        restored.campaign().unwrap().balance_revision(),
        LATEST_REVISION
    );
    assert_eq!(replay::encode_legacy(&restored), bytes);
}

#[test]
fn a_revision_zero_save_replays_the_original_rules() {
    let old = run(Some(0));
    let bytes = replay::encode_legacy(&old);
    assert_eq!(revision_bits(&bytes), 0);
    let restored = replay::restore(&bytes).unwrap();
    assert_eq!(restored.campaign().unwrap().balance_revision(), 0);
    assert_eq!(
        restored.campaign().unwrap().knowledge(),
        old.campaign().unwrap().knowledge()
    );
    assert_eq!(replay::encode_legacy(&restored), bytes);
}

#[test]
fn revision_one_keeps_more_medical_knowledge() {
    // Without careers the rank seats play no part: only the yearly decay differs.
    let knowledge = |revision: u8| -> u32 {
        (1..=4)
            .map(|seed| {
                let mut world = World::new_campaign_with_options(
                    seed,
                    1_100,
                    Difficulty::Gentle,
                    CampaignOptions::default(),
                );
                world.use_balance_revision(revision).unwrap();
                for _ in 0..DAYS {
                    world.advance_day();
                }
                world.campaign().unwrap().knowledge()
            })
            .sum()
    };
    let (old, new) = (knowledge(0), knowledge(1));
    assert!(
        new > old,
        "decay 10 per mille must keep more than 15: {new} <= {old}"
    );
}

/// Revision 2 makes each scholar point worth 8 knowledge instead of 5, on top of revision 1's
/// lighter decay, so the fourth medicine tier comes in most campaigns (see `docs/PROGRESS.md`).
#[test]
fn revision_two_learns_medicine_faster_than_revision_one() {
    let knowledge = |revision: u8| -> u32 {
        (1..=4)
            .map(|seed| {
                let mut world = World::new_campaign_with_options(
                    seed,
                    1_100,
                    Difficulty::Gentle,
                    CampaignOptions::default(),
                );
                world.use_balance_revision(revision).unwrap();
                for _ in 0..DAYS {
                    world.advance_day();
                }
                world.campaign().unwrap().knowledge()
            })
            .sum()
    };
    let (one, two) = (knowledge(1), knowledge(2));
    assert!(
        two > one,
        "8 points per scholar must beat 5: {two} <= {one}"
    );
}

#[test]
fn a_save_from_a_newer_revision_is_refused() {
    let bytes = replay::encode_legacy(&run(Some(0)));
    // Sealed again so only the revision can refuse it; the unchanged save still loads.
    let reseal = |revision: u32| {
        let mut data = bytes[..bytes.len() - 8].to_vec();
        let word = u32::from_le_bytes(data[8..12].try_into().unwrap()) | revision << 30;
        data[8..12].copy_from_slice(&word.to_le_bytes());
        for part in Hasher::default().bytes(&data).digest_parts() {
            data.extend_from_slice(&part.to_le_bytes());
        }
        data
    };
    assert!(replay::restore(&reseal(0)).is_ok());
    assert!(replay::restore(&reseal(u32::from(LATEST_REVISION))).is_ok());
    assert_eq!(
        replay::restore(&reseal(u32::from(LATEST_REVISION) + 1)).err(),
        Some("La partida usa reglas de equilibrio más nuevas que este programa.")
    );
}

#[test]
fn the_revision_is_fixed_before_the_first_day() {
    let mut world =
        World::new_campaign_with_options(7, 1_100, Difficulty::Gentle, CampaignOptions::ALL);
    assert!(world.use_balance_revision(LATEST_REVISION + 1).is_err());
    world.advance_day();
    assert!(world.use_balance_revision(0).is_err());
}

/// Revision 1 narrows rank-4 seats so the ladder is a pyramid on every 8-seed window, not only on
/// the one `tests/careers.rs` measures (under revision 0 seeds 9-16 tie ranks 3 and 4).
#[test]
fn revision_one_keeps_the_rank_pyramid_on_wider_seed_windows() {
    let handles: Vec<_> = (1..=24_u32)
        .map(|seed| {
            std::thread::spawn(move || {
                let mut world = World::new_campaign_with_careers(seed, 1_100, Difficulty::Gentle);
                world.use_balance_revision(1).unwrap();
                for _ in 0..20 * 336 {
                    world.advance_day();
                }
                world.campaign().unwrap().rank_histogram()
            })
        })
        .collect();
    let histograms: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    for window in histograms.chunks(8) {
        let mut total = vec![[0_u32; RANKS]; track_count()];
        for histogram in window {
            for (track, counts) in histogram.iter().enumerate() {
                for rank in 0..RANKS {
                    total[track][rank] += counts[rank];
                }
            }
        }
        for (track, c) in total.iter().enumerate() {
            assert!(
                c[0] > c[1] && c[1] > c[2] && c[2] > c[3] && c[3] >= c[4] && c[4] >= c[5],
                "track {track}: {c:?}"
            );
        }
    }
}
