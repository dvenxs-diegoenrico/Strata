use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const BASE: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: true,
    rumors: true,
    unrest: true,
    polity: true,
    council: true,
    rebellion: true,
    diplomacy: true,
    migration: true,
    funerals: true,
    floods: true,
    spoilage: true,
    epidemics: true,
    volcano: true,
    fire: true,
    damage: true,
    aftermath: false,
    economy: false,
};
const AFTER: CampaignOptions = CampaignOptions {
    aftermath: true,
    ..BASE
};

fn run(seed: u32, years: u32, options: CampaignOptions, defend: bool) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    for _ in 0..years * DAYS {
        world.advance_day();
        if defend {
            for town in 0..5 {
                if world.can_build_dikes(town).is_ok() {
                    world.build_dikes(town).unwrap();
                }
                if world.can_cut_firebreak(town).is_ok() {
                    world.cut_firebreak(town).unwrap();
                }
                if world.can_evacuate(town).is_ok() {
                    world.evacuate(town).unwrap();
                }
                if world.can_quarantine(town).is_ok() {
                    world.quarantine(town).unwrap();
                }
            }
        }
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn relief_and_grievance_never_mint_or_burn_money() {
    let start = run(2, 0, AFTER, false).campaign().unwrap().total_coins();
    let world = run(2, 30, AFTER, true);
    let totals = world.campaign().unwrap().aftermath_totals();
    assert!(totals.disasters > 0 && totals.grievance > 0);
    assert_eq!(world.campaign().unwrap().total_coins(), start);
}

#[test]
fn grievance_follows_a_disaster_and_fades() {
    let mut world = World::new_campaign_with_options(3, 1_100, Difficulty::Historical, AFTER);
    let (mut peak, mut last) = (0, 0);
    for _ in 0..60 * DAYS {
        world.advance_day();
        let campaign = world.campaign().unwrap();
        for t in 0..5 {
            peak = peak.max(campaign.grievance(t));
        }
        last = (0..5).map(|t| campaign.grievance(t)).max().unwrap();
    }
    assert!(peak >= 40, "peak {peak}");
    assert!(last < peak, "grievance never fades: {last} vs {peak}");
}

#[test]
fn a_defended_town_keeps_less_grievance() {
    let (mut open, mut walled) = (0, 0);
    for seed in 1..=4 {
        open += run(seed, 40, AFTER, false)
            .campaign()
            .unwrap()
            .aftermath_totals()
            .grievance;
        walled += run(seed, 40, AFTER, true)
            .campaign()
            .unwrap()
            .aftermath_totals()
            .grievance;
    }
    assert!(walled < open, "{walled} vs {open}");
}

fn crisis_months(seed: u32, options: CampaignOptions) -> (u32, u32) {
    let mut world = World::new_campaign_with_options(seed, 1_100, Difficulty::Historical, options);
    let mut months = 0;
    for day in 1..=40 * DAYS {
        world.advance_day();
        if day % 28 == 0 {
            let campaign = world.campaign().unwrap();
            months += (0..5).filter(|&t| campaign.crisis_months(t) > 0).count() as u32;
        }
    }
    let u = world.campaign().unwrap().unrest_totals();
    (months, u.protests + u.riots)
}

// Flight itself is chaotic (12 seeds: 239 people with the layer, 208 without), so this checks the
// mechanisms: more town-months in crisis, which is what pushes households out, and more unrest.
#[test]
fn disasters_stir_unrest_and_push_towns_into_crisis() {
    let (mut crisis_calm, mut crisis_stirred, mut calm, mut stirred) = (0, 0, 0, 0);
    for seed in 1..=4 {
        let (c, u) = crisis_months(seed, BASE);
        crisis_calm += c;
        calm += u;
        let (c, u) = crisis_months(seed, AFTER);
        crisis_stirred += c;
        stirred += u;
    }
    assert!(stirred > calm, "unrest {stirred} vs {calm}");
    assert!(
        crisis_stirred > crisis_calm,
        "crisis {crisis_stirred} vs {crisis_calm}"
    );
}

#[test]
fn allies_send_relief_and_every_relief_names_its_disaster() {
    let mut sent = 0;
    for seed in 1..=4 {
        let world = run(seed, 40, AFTER, false);
        let campaign = world.campaign().unwrap();
        sent += campaign.aftermath_totals().relief_sent;
        let events: Vec<_> = campaign.events().collect();
        for relief in events.iter().filter(|e| e.kind == EventKind::Relief) {
            let cause = events
                .iter()
                .find(|e| Some(e.id) == relief.cause)
                .expect("a cause");
            assert!(
                matches!(
                    cause.kind,
                    EventKind::Flood | EventKind::Fire | EventKind::Volcano | EventKind::Epidemic
                ) && cause.id < relief.id,
                "{cause:?}"
            );
        }
    }
    assert!(sent > 0);
}

#[test]
fn ships_carry_the_disease_to_other_ports_with_a_cause() {
    let mut imported = 0;
    for seed in 1..=10 {
        let world = run(seed, 40, AFTER, false);
        let campaign = world.campaign().unwrap();
        imported += campaign.aftermath_totals().imported_outbreaks;
        let events: Vec<_> = campaign.events().collect();
        for ship in events.iter().filter(|e| e.text.starts_with("Un barco de")) {
            assert!(ship.cause.is_some() && ship.kind == EventKind::Epidemic);
        }
    }
    assert!(imported > 0);
}

#[test]
fn aftermath_games_replay_exactly_and_earlier_versions_do_not_change() {
    let world = run(5, 30, AFTER, true);
    assert_eq!(version_of(&world), 28);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.aftermath_enabled());
    assert_eq!(a.aftermath_totals(), b.aftermath_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    assert_eq!(version_of(&run(5, 3, BASE, false)), 27);
}

#[test]
fn a_forged_aftermath_header_is_refused() {
    let world = run(
        5,
        1,
        CampaignOptions {
            damage: false,
            fire: false,
            volcano: false,
            epidemics: false,
            spoilage: false,
            floods: false,
            ..BASE
        },
        false,
    );
    let mut data = replay::encode(&world);
    let flags = u32::from_le_bytes(data[16..20].try_into().unwrap()) | 1 << 12;
    data[16..20].copy_from_slice(&flags.to_le_bytes());
    assert!(replay::restore(&data).is_err());
}

/// Theft used to calm a town (coins flow to the poor, and nobody minded). With the layer on, the
/// month's thefts also raise unrest. No disaster layer is on, so only that link can differ.
#[test]
fn thefts_make_a_town_uneasy_even_without_disasters() {
    let quiet = CampaignOptions {
        careers: false,
        trade: false,
        rumors: false,
        polity: false,
        council: false,
        rebellion: false,
        diplomacy: false,
        migration: false,
        funerals: false,
        floods: false,
        spoilage: false,
        epidemics: false,
        volcano: false,
        fire: false,
        damage: false,
        ..BASE
    };
    let (mut calm, mut uneasy) = (0, 0);
    for seed in 1..=4 {
        let a = run(seed, 30, quiet, false)
            .campaign()
            .unwrap()
            .unrest_totals();
        let b = run(
            seed,
            30,
            CampaignOptions {
                aftermath: true,
                ..quiet
            },
            false,
        )
        .campaign()
        .unwrap()
        .unrest_totals();
        calm += a.protests + a.riots;
        uneasy += b.protests + b.riots;
    }
    assert!(uneasy > calm, "{uneasy} vs {calm}");
}
