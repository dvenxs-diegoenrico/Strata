use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind};
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::{replay, wealth::wealth};

const DAYS: u32 = 336;
const FULL: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: true,
    justice: false,
    rumors: false,
    unrest: false,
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
    aftermath: false,
    economy: false,
    traits: false,
    era_rules: false,
    discoveries: false,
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
    districts: false,
    empty_hamlets: false,
    indexation: false,
    ecology: false,
    mint: false,
    price_signal: false,
    diseases: false,
    climate: false,
    diet: false,
    credit: false,
    choices: false,
    necessity: false,
    psyche: false,
    codes: false,
};
const NO_STATE: CampaignOptions = CampaignOptions {
    careers: true,
    trade: true,
    state: false,
    justice: false,
    rumors: false,
    unrest: false,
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
    aftermath: false,
    economy: false,
    traits: false,
    era_rules: false,
    discoveries: false,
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
    districts: false,
    empty_hamlets: false,
    indexation: false,
    ecology: false,
    mint: false,
    price_signal: false,
    diseases: false,
    climate: false,
    diet: false,
    credit: false,
    choices: false,
    necessity: false,
    psyche: false,
    codes: false,
};

fn run(seed: u32, years: u32, difficulty: Difficulty, options: CampaignOptions) -> World {
    let mut world = World::new_campaign_with_options(seed, 1_100, difficulty, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

fn version_of(world: &World) -> u32 {
    u32::from_le_bytes(replay::encode(world)[8..12].try_into().unwrap())
}

#[test]
fn the_state_never_mints_or_burns_money() {
    for difficulty in [Difficulty::Gentle, Difficulty::Historical] {
        let fresh = World::new_campaign_with_options(5, 1_100, difficulty, FULL);
        let start = fresh.campaign().unwrap().total_coins();
        let world = run(5, 25, difficulty, FULL);
        let campaign = world.campaign().unwrap();
        let totals = campaign.state_totals();
        assert!(totals.wealth_levy > 0, "{totals:?}");
        assert_eq!(campaign.total_coins(), start, "{difficulty:?} {totals:?}");
        let held: u64 = (0..TOWN_COUNT).map(|town| campaign.treasury(town)).sum();
        assert_eq!(held, wealth(&world).treasury_coins);
    }
}

#[test]
fn every_levy_is_explained_in_the_chronicle() {
    let world = run(5, 10, Difficulty::Gentle, FULL);
    let campaign = world.campaign().unwrap();
    let levies: Vec<_> = campaign
        .events()
        .filter(|event| event.kind == EventKind::Levy)
        .collect();
    assert!(levies.len() > 20, "{} levy events", levies.len());
    assert!(levies.iter().all(|event| event.town.is_some()));
}

#[test]
fn state_games_replay_exactly_and_old_versions_do_not_change() {
    let world = run(5, 8, Difficulty::Gentle, FULL);
    assert_eq!(version_of(&world), 12);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(b.state_enabled() && b.trade_enabled() && b.careers_enabled());
    assert_eq!(a.state_totals(), b.state_totals());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    for town in 0..TOWN_COUNT {
        assert_eq!(a.treasury(town), b.treasury(town));
    }
    // Without the state flag the same options keep their earlier versions.
    let trade_only = run(5, 2, Difficulty::Gentle, NO_STATE);
    assert_eq!(version_of(&trade_only), 11);
    assert!(!trade_only.campaign().unwrap().state_enabled());
    let careers = run(
        5,
        2,
        Difficulty::Gentle,
        CampaignOptions {
            careers: true,
            trade: false,
            state: false,
            justice: false,
            rumors: false,
            unrest: false,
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
            aftermath: false,
            economy: false,
            traits: false,
            era_rules: false,
            discoveries: false,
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
            districts: false,
            empty_hamlets: false,
            indexation: false,
            ecology: false,
            mint: false,
            price_signal: false,
            diseases: false,
            climate: false,
            diet: false,
            credit: false,
            choices: false,
            necessity: false,
            psyche: false,
            codes: false,
        },
    );
    assert_eq!(version_of(&careers), 10);
    assert_eq!(careers.campaign().unwrap().state_totals().wealth_levy, 0);
}

#[test]
fn the_state_alone_is_a_valid_game() {
    let only = CampaignOptions {
        careers: false,
        trade: false,
        state: true,
        justice: false,
        rumors: false,
        unrest: false,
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
        aftermath: false,
        economy: false,
        traits: false,
        era_rules: false,
        discoveries: false,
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
        districts: false,
        empty_hamlets: false,
        indexation: false,
        ecology: false,
        mint: false,
        price_signal: false,
        diseases: false,
        climate: false,
        diet: false,
        credit: false,
        choices: false,
        necessity: false,
        psyche: false,
        codes: false,
    };
    let world = run(7, 6, Difficulty::Gentle, only);
    assert_eq!(version_of(&world), 12);
    let restored = replay::restore(&replay::encode(&world)).unwrap();
    assert!(!restored.campaign().unwrap().careers_enabled());
    assert_eq!(restored.towns(), world.towns());
}

#[test]
fn levies_lower_inequality_on_average() {
    let (mut with, mut without, mut top_with, mut top_without) = (0, 0, 0, 0);
    let seeds = [1u32, 2, 3, 4, 5, 6, 7, 8];
    for seed in seeds {
        let a = wealth(&run(seed, 50, Difficulty::Gentle, FULL));
        let b = wealth(&run(seed, 50, Difficulty::Gentle, NO_STATE));
        with += a.gini_permille;
        without += b.gini_permille;
        top_with += a.top10_percent;
        top_without += b.top10_percent;
    }
    println!("gini {with} vs {without}; top10 {top_with} vs {top_without}");
    assert!(with < without, "gini {with} vs {without}");
    assert!(top_with < top_without, "top10 {top_with} vs {top_without}");
}

#[test]
fn the_treasury_does_not_become_the_new_hoard() {
    for seed in [3u32, 9] {
        let world = run(seed, 60, Difficulty::Gentle, FULL);
        let stats = wealth(&world);
        let total = world.campaign().unwrap().total_coins();
        assert!(
            stats.treasury_coins * 100 < total * 15,
            "seed {seed}: treasuries hold {} of {total}",
            stats.treasury_coins
        );
    }
}
