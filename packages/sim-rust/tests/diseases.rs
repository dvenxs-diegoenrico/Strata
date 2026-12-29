//! Disease ecology (`data/world/diseases.json`): named diseases, each with its own cause, spread
//! and immunity.
use strata_sim::campaign::{disease_ids, CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::World;
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
const OFF: CampaignOptions = CampaignOptions {
    diseases: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn index(id: &str) -> usize {
    disease_ids().iter().position(|&d| d == id).unwrap()
}

#[test]
fn the_data_names_five_diseases() {
    const { assert!(CampaignOptions::GAME.diseases && CampaignOptions::ALL.diseases) };
    assert_eq!(
        disease_ids(),
        ["pox", "flux", "marsh_fever", "plague", "lung"]
    );
}

/// Without the layer no disease is named and nobody is immune to one.
#[test]
fn without_the_layer_outbreaks_have_no_name() {
    let world = game(3, 40, OFF);
    let c = world.campaign().unwrap();
    assert!(!c.diseases_enabled());
    assert!(c.disease_totals().is_empty());
    assert!(c
        .events()
        .filter(|e| e.kind == EventKind::Epidemic)
        .all(|e| !e.text.contains("viruela") && !e.text.contains("tercianas")));
}

/// Over a century several diseases strike, every outbreak ends, and the per-disease tallies add
/// up to the epidemic totals.
#[test]
fn several_diseases_strike_and_every_outbreak_ends() {
    let world = game(42, 100, ON);
    let c = world.campaign().unwrap();
    let totals = c.disease_totals();
    assert!(
        totals.iter().filter(|t| t.outbreaks > 0).count() >= 3,
        "{totals:?}"
    );
    let all = c.epidemic_totals();
    assert_eq!(
        totals.iter().map(|t| t.outbreaks).sum::<u32>(),
        all.outbreaks
    );
    assert_eq!(totals.iter().map(|t| t.infected).sum::<u32>(), all.infected);
    assert_eq!(totals.iter().map(|t| t.dead).sum::<u32>(), all.dead);
    // Burn-out: far fewer outbreaks are still open at the end than began.
    let began = c
        .events()
        .filter(|e| e.text.starts_with("Brote de "))
        .count();
    let ended = c
        .events()
        .filter(|e| e.text.starts_with("El brote de "))
        .count();
    assert!(
        began >= 10 && began - ended <= 5,
        "{began} began, {ended} ended"
    );
    assert!(
        world.population() > 1_500,
        "the island lives: {}",
        world.population()
    );
}

/// Pox leaves immunity and the others do not; marsh fever is never passed on, so it stays small.
#[test]
fn pox_leaves_immunity_and_marsh_fever_does_not_spread() {
    let world = game(42, 100, ON);
    let c = world.campaign().unwrap();
    let (pox, fever) = (index("pox"), index("marsh_fever"));
    assert!(c.immune_to(pox) > 0);
    for other in ["flux", "marsh_fever", "plague", "lung"] {
        assert_eq!(c.immune_to(index(other)), 0, "{other} leaves no immunity");
    }
    let totals = c.disease_totals();
    assert!(totals[fever].outbreaks > 0);
    // A few seed cases each time and nobody catches it from them.
    assert!(totals[fever].infected < totals[fever].outbreaks * 60);
    assert!(c
        .events()
        .any(|e| e.kind == EventKind::Recovery && e.text.contains("ya no volverá a sufrirla")));
}

/// Local diseases announce their cause; warnings lead to the outbreak they warned of.
#[test]
fn warnings_name_the_disease_and_lead_to_its_outbreak() {
    let world = game(1, 100, ON);
    let c = world.campaign().unwrap();
    assert!(c
        .events()
        .any(|e| e.text.contains("teme un brote de tercianas")));
    let outbreak = c
        .events()
        .find(|e| e.text.starts_with("Brote de "))
        .expect("an outbreak");
    let warning = c.event(outbreak.cause.expect("a cause")).unwrap();
    assert_eq!(warning.kind, EventKind::Epidemic);
    assert_eq!(warning.town, outbreak.town);
}

#[test]
fn diseases_never_mint_or_burn_money() {
    let start = World::new_seeded_campaign(5, 1_100, Difficulty::Gentle, ON)
        .campaign()
        .unwrap()
        .total_coins();
    assert_eq!(game(5, 60, ON).campaign().unwrap().total_coins(), start);
}

/// The rules ride in save layout 2 (extra flag bit 24), and a replay rebuilds the same tallies.
#[test]
fn diseases_survive_a_save() {
    for options in [ON, OFF] {
        let world = game(7, 60, options);
        let bytes = replay::encode(&world);
        let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
        assert_eq!(extra >> 24 & 1 == 1, options.diseases);
        let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
        assert_eq!(fidelity, replay::Fidelity::Verified);
        let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
        assert_eq!(b.diseases_enabled(), options.diseases);
        assert_eq!(a.disease_totals(), b.disease_totals());
        assert_eq!(a.epidemic_totals(), b.epidemic_totals());
        assert_eq!(replay::encode(&restored), bytes);
    }
}

/// Whoever is in an outbreak can be asked about: of what, and where. It is not their condition.
#[test]
fn the_sick_of_an_outbreak_say_what_they_have() {
    let mut world = World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, ON);
    let mut asked = 0;
    for _ in 0..30 * DAYS {
        world.advance_day();
        let c = world.campaign().unwrap();
        for town in 0..world.town_count() {
            for id in c.epidemic_cases(town) {
                let case = c.outbreak_case(id).unwrap();
                assert_eq!((case.town, case.disease), (town, c.outbreak_disease(town)));
                assert!(disease_ids().contains(&case.disease.unwrap().0));
                asked += 1;
            }
        }
        if asked > 200 {
            break;
        }
    }
    assert!(asked > 0);
}
