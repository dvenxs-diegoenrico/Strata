//! The three layers that give the scene's records weight: `building` (a household pays for its
//! house works), `husbandry` (herds feed their town) and `wounds` (disaster survivors can be hurt).
use strata_sim::campaign::{CampaignOptions, Condition, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const OFF: CampaignOptions = CampaignOptions {
    building: false,
    holdings: false,
    husbandry: false,
    wounds: false,
    ..CampaignOptions::GAME
};
const BUILDING: CampaignOptions = CampaignOptions {
    building: true,
    ..OFF
};
const HUSBANDRY: CampaignOptions = CampaignOptions {
    husbandry: true,
    ..OFF
};
const WOUNDS: CampaignOptions = CampaignOptions {
    wounds: true,
    ..OFF
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

#[test]
fn households_pay_the_town_for_their_house_and_no_coin_is_made_or_lost() {
    let start = game(42, 0, BUILDING);
    let coins = start.campaign().unwrap().total_coins();
    let founders = start.campaign().unwrap();
    // The founders arrive housed: nobody pays on the first day.
    assert!(start
        .people()
        .all(|(id, _)| founders.housed(founders.life(id).unwrap().household)));
    let world = game(42, 60, BUILDING);
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), coins);
    let totals = campaign.building_totals();
    assert!(totals.paid_works > 100, "{} works paid", totals.paid_works);
    // A house costs 400 at most and a household that cannot put down a quarter waits.
    assert!(totals.coins <= u64::from(totals.paid_works) * 400);
    assert!(totals.coins >= u64::from(totals.paid_works) * 50);
    assert!(
        totals.waited > 0,
        "some household had to wait for its house"
    );
    let off = game(42, 60, OFF);
    assert_eq!(off.campaign().unwrap().building_totals().paid_works, 0);
}

#[test]
fn herds_feed_their_town_every_month_and_give_meat_in_famines() {
    let world = game(42, 60, HUSBANDRY);
    let campaign = world.campaign().unwrap();
    let totals = campaign.husbandry_totals();
    assert!(totals.dairy_and_eggs > 0 && totals.meat > 0);
    // Meat comes only from the animals a town ate: 240 a sheep, 24 a hen.
    let eaten = u64::from(campaign.scene_totals().animals_culled);
    assert!(totals.meat >= eaten * 24 && totals.meat <= eaten * 240);
    let start = game(42, 0, HUSBANDRY).campaign().unwrap().total_coins();
    assert_eq!(campaign.total_coins(), start, "food is grain, not coin");
    assert_eq!(
        game(42, 60, OFF)
            .campaign()
            .unwrap()
            .husbandry_totals()
            .meat,
        0
    );
}

#[test]
fn survivors_of_a_fire_or_an_eruption_are_wounded_and_the_chronicle_says_where() {
    let mut wounded = 0;
    for seed in 1..=4 {
        let world = game(seed, 100, WOUNDS);
        let campaign = world.campaign().unwrap();
        wounded += campaign.wound_totals().wounded;
        let mut seen = 0;
        for event in campaign.events() {
            if event.kind != EventKind::Illness || !event.text.contains("quedó herido") {
                continue;
            }
            seen += 1;
            let cause = campaign.event(event.cause.expect("a wound names its disaster"));
            let kind = cause.unwrap().kind;
            assert!(matches!(kind, EventKind::Fire | EventKind::Volcano));
            assert_eq!(event.actors.len(), 1);
            assert_eq!(event.town, cause.unwrap().town);
        }
        assert_eq!(seen, campaign.wound_totals().wounded);
        let off = game(seed, 100, OFF);
        assert_eq!(off.campaign().unwrap().wound_totals().wounded, 0);
    }
    assert!(wounded > 0, "four centuries with nobody wounded");
}

#[test]
fn a_wounded_person_is_seen_wounded_until_the_wound_heals_or_kills() {
    let mut world = game(1, 0, WOUNDS);
    let mut days_wounded = 0u32;
    let mut healed_or_dead = 0;
    let mut hurt: Vec<(usize, u32)> = Vec::new();
    for _ in 0..100 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        let day = campaign.day();
        for event in campaign.events().rev().take_while(|e| e.day == day) {
            if event.kind == EventKind::Illness && event.text.contains("quedó herido") {
                let id = event.actors[0];
                assert_eq!(campaign.life(id).unwrap().condition, Some(Condition::Wound));
                hurt.push((id, day));
            }
        }
        hurt.retain(|&(id, since)| {
            let life = campaign.life(id).unwrap();
            if life.condition == Some(Condition::Wound) {
                days_wounded += 1;
                assert!(day - since <= 56, "a wound lasts eight weeks at most");
                true
            } else {
                healed_or_dead += 1;
                false
            }
        });
    }
    assert!(days_wounded > 0 && healed_or_dead > 0);
}

#[test]
fn the_three_layers_replay_exactly_and_use_extra_flags_13_to_15() {
    for (options, bit) in [(BUILDING, 13), (HUSBANDRY, 14), (WOUNDS, 15)] {
        let world = game(5, 40, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 13 & 0b111, 1 << (bit - 13), "only flag {bit}");
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(a.building_totals(), b.building_totals());
        assert_eq!(a.husbandry_totals(), b.husbandry_totals());
        assert_eq!(a.wound_totals(), b.wound_totals());
        assert_eq!(restored.towns(), world.towns());
        assert!(a.events().eq(b.events()));
    }
    let off = replay::encode(&game(5, 3, OFF));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 13 & 0b111,
        0
    );
}
