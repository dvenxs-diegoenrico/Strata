//! Diet (`data/world/diet.json`): how much fish, milk and meat each person eats, and what it does
//! to their health, their births and the children they raise.
use std::sync::OnceLock;
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
const OFF: CampaignOptions = CampaignOptions {
    diet: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn century() -> &'static World {
    static WORLD: OnceLock<World> = OnceLock::new();
    WORLD.get_or_init(|| game(42, 100, ON))
}

fn mean(values: impl Iterator<Item = u32>) -> u32 {
    let (sum, count) = values.fold((0u64, 0u64), |(s, n), v| (s + u64::from(v), n + 1));
    (sum / count.max(1)) as u32
}

#[test]
fn without_the_layer_nobody_has_a_plate() {
    const { assert!(CampaignOptions::GAME.diet && CampaignOptions::ALL.diet) };
    let world = game(3, 5, OFF);
    let c = world.campaign().unwrap();
    assert!(!c.diet_enabled());
    assert!(c.animal_share(0).is_none() && c.town_fare(0).is_none());
    assert!(c.grown_height(&world, 0).is_none());
    assert!(c.events().all(|e| e.kind != EventKind::Diet));
}

/// Milk and meat are eaten by those who buy their bread: the richest households eat better.
#[test]
fn those_who_can_pay_eat_better() {
    let world = century();
    let c = world.campaign().unwrap();
    let mut living: Vec<(u64, u32)> = world
        .people()
        .filter(|(_, person)| person.died.is_none())
        .filter_map(|(id, _)| {
            let home = c.household(c.life(id)?.household)?;
            Some((home.coins, c.animal_share(id)?))
        })
        .collect();
    living.sort_unstable();
    let fifth = living.len() / 5;
    let poor = mean(living[..fifth].iter().map(|&(_, share)| share));
    let rich = mean(
        living[living.len() - fifth..]
            .iter()
            .map(|&(_, share)| share),
    );
    assert!(rich > poor, "richest fifth {rich} ‰, poorest {poor} ‰");
}

/// As the island fills, the same sea and herds feed more mouths, and the children raised then
/// grow up shorter than those of the first decades.
#[test]
fn a_crowded_island_eats_worse_and_its_children_grow_less() {
    // Towns that charter others open new land and shores, and then the children of later decades often
    // grow taller: this is about an island that only fills.
    let options = CampaignOptions {
        charters: false,
        districts: false,
        ..ON
    };
    let world = &game(42, 100, options);
    let c = world.campaign().unwrap();
    let height = |from: i32, to: i32| {
        mean(
            world
                .people()
                .filter(|(_, p)| !p.female && (from * 12..to * 12).contains(&p.born))
                .filter_map(|(id, _)| c.grown_height(world, id)),
        )
    };
    let (early, late) = (height(1, 25), height(55, 80));
    assert!(early > 1_600 && late > 1_600, "{early} and {late} mm");
    assert!(early > late, "born early {early} mm, born late {late} mm");
    let told: Vec<_> = c.events().filter(|e| e.kind == EventKind::Diet).collect();
    assert!(told.iter().any(|e| e.text.contains("la gente vive de pan")));
    // "Why?" walks from good tables back to the lean years before them.
    for back in told.iter().filter(|e| e.text.starts_with("Vuelven")) {
        let before = c.event(back.cause.expect("a cause")).unwrap();
        assert!(before.text.contains("vive de pan"));
        assert_eq!(before.town, back.town);
    }
}

#[test]
fn levels_stay_in_range_and_no_coin_is_made_or_lost() {
    let world = century();
    let c = world.campaign().unwrap();
    for (id, _) in world.people() {
        assert!(c.animal_share(id).is_none_or(|share| share <= 1_000));
        assert!(c
            .fare(id)
            .is_none_or(|fare| (-1_000..=1_000).contains(&fare)));
        let height = c.grown_height(world, id);
        assert!(height.is_none_or(|mm| (1_490..=1_720).contains(&mm)));
    }
    let start = game(42, 0, ON).campaign().unwrap().total_coins();
    assert_eq!(c.total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 28) and a replay rebuilds every plate.
#[test]
fn diet_survives_a_save() {
    for options in [ON, OFF] {
        let world = game(7, 30, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 28 & 1 == 1, options.diet);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.diet_enabled(), options.diet);
        for (id, _) in world.people() {
            assert_eq!(a.animal_share(id), b.animal_share(id));
            assert_eq!(a.grown_height(&world, id), b.grown_height(&restored, id));
        }
        assert_eq!(replay::encode(&restored), bytes);
    }
}
