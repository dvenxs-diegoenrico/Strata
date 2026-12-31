//! Credit and debt (`campaign/credit.rs`): loans for bread, repayment, default, and the books.
use strata_sim::campaign::{CampaignOptions, Difficulty, EventKind, Lender};
use strata_sim::demo_world::{World, LONG_END_MONTH};
use strata_sim::replay;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions::GAME;
/// The game as it was before the layer.
const OFF: CampaignOptions = CampaignOptions {
    credit: false,
    ..CampaignOptions::GAME
};

fn game(seed: u32, years: u32, options: CampaignOptions) -> World {
    let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options);
    for _ in 0..years * DAYS {
        world.advance_day();
    }
    world
}

/// Claims held and debts owed are kept in two places; they must agree, loan by loan.
fn assert_books_agree(world: &World, when: &str) {
    let campaign = world.campaign().unwrap();
    let (claims, debts) = campaign.credit_books();
    assert_eq!(claims, debts, "claims and debts differ {when}");
    let mut by_home = std::collections::BTreeMap::new();
    for loan in campaign.loans() {
        assert!(loan.owed > 0, "a paid loan stays in the book {when}");
        *by_home.entry(loan.borrower).or_insert(0u64) += loan.owed;
        let home = campaign.household(loan.borrower).unwrap();
        assert!(!home.members.is_empty(), "an empty home owes {when}");
        if let Lender::Home(lender) = loan.lender {
            assert_ne!(lender, loan.borrower, "a home owes itself {when}");
            let lender = campaign.household(lender).unwrap();
            assert!(!lender.members.is_empty(), "an empty home lends {when}");
        }
    }
    for (&home, &owed) in &by_home {
        assert_eq!(campaign.household_debt(home), owed, "home {home} {when}");
    }
}

#[test]
fn credit_is_part_of_new_games_and_can_be_left_out() {
    // On in the game and in the Lab's `all` since 2026-12-28 (the user's decision; PROGRESS.md).
    const { assert!(CampaignOptions::GAME.credit && CampaignOptions::ALL.credit) };
    let world = game(42, 30, OFF);
    let campaign = world.campaign().unwrap();
    assert!(!campaign.credit_enabled());
    assert!(campaign.loans().is_empty());
    assert_eq!(campaign.credit_totals(), Default::default());
    assert!(campaign
        .events()
        .all(|e| e.kind != EventKind::Credit && e.kind != EventKind::Default));
    assert_eq!(campaign.unrest_parts(0).debt, 0);
}

#[test]
fn no_coin_is_made_or_lost_and_every_claim_has_its_debt() {
    for seed in [42, 7] {
        let mut world = World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, ON);
        let total = world.campaign().unwrap().total_coins();
        for day in 0..100 * DAYS {
            world.advance_day();
            assert_eq!(
                world.campaign().unwrap().total_coins(),
                total,
                "seed {seed} day {day}"
            );
            if day % 28 == 13 {
                assert_books_agree(&world, &format!("seed {seed} day {day}"));
            }
        }
        let totals = world.campaign().unwrap().credit_totals();
        assert!(totals.loans > 0, "seed {seed}: nobody borrowed");
        assert!(totals.repaid > 0, "seed {seed}: nothing was repaid");
        // Everything lent, with its interest, is repaid, written off, forgiven or still owed.
        let (claims, _) = world.campaign().unwrap().credit_books();
        assert_eq!(
            totals.lent + totals.interest,
            totals.repaid + totals.written_off + totals.forgiven + claims,
            "seed {seed}"
        );
    }
}

#[test]
fn loans_and_defaults_are_told_with_their_causes() {
    let world = game(7, 100, ON);
    let campaign = world.campaign().unwrap();
    let events: Vec<_> = campaign.events().collect();
    let loans: Vec<_> = events
        .iter()
        .filter(|e| e.kind == EventKind::Credit)
        .collect();
    assert!(!loans.is_empty());
    let totals = campaign.credit_totals();
    assert!(totals.defaults > 0, "a century without one default");
    let defaults: Vec<_> = events
        .iter()
        .filter(|e| e.kind == EventKind::Default)
        .collect();
    assert_eq!(defaults.len() as u32, totals.defaults);
    for default in defaults {
        let cause = default.cause.expect("a default names its loan");
        assert_eq!(events[cause].kind, EventKind::Credit);
        assert!(!default.actors.is_empty());
    }
    // The towns' figures add up to the island's.
    let towns: Vec<_> = (0..world.town_count())
        .map(|town| campaign.town_credit(town))
        .collect();
    assert_eq!(
        towns.iter().map(|t| t.outstanding).sum::<u64>(),
        campaign.credit_books().0
    );
    assert_eq!(
        towns.iter().map(|t| t.defaults).sum::<u32>(),
        totals.defaults
    );
}

#[test]
fn a_game_with_credit_replays_exactly_and_uses_extra_flag_29() {
    let world = game(5, 60, ON);
    let bytes = replay::encode(&world);
    let extra = u32::from_le_bytes(bytes[28..32].try_into().unwrap());
    assert_eq!(extra >> 29 & 1, 1);
    let (restored, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let (a, b) = (world.campaign().unwrap(), restored.campaign().unwrap());
    assert!(a.credit_totals().loans > 0);
    assert_eq!(a.credit_totals(), b.credit_totals());
    assert_eq!(a.loans(), b.loans());
    assert_eq!(restored.towns(), world.towns());
    assert!(a.events().eq(b.events()));
    let off = replay::encode(&game(5, 3, OFF));
    assert_eq!(
        u32::from_le_bytes(off[28..32].try_into().unwrap()) >> 29 & 1,
        0
    );
}

#[test]
fn a_long_game_keeps_its_books_past_the_first_century_and_replays() {
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, ON);
    world.use_end_month(LONG_END_MONTH).unwrap();
    let total = world.campaign().unwrap().total_coins();
    let mut before = Default::default();
    for day in 0..130 * DAYS {
        world.advance_day();
        if day == 100 * DAYS {
            before = world.campaign().unwrap().credit_totals();
        }
    }
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    assert_books_agree(&world, "at year 130");
    assert!(
        campaign.credit_totals().loans > before.loans,
        "nobody borrows after year 100"
    );
    let (restored, fidelity) = replay::restore_checked(&replay::encode(&world)).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    assert_eq!(
        restored.campaign().unwrap().credit_totals(),
        campaign.credit_totals()
    );
}

#[test]
fn with_a_mint_public_loans_come_from_the_vault_and_return_to_it() {
    let options = CampaignOptions { mint: true, ..ON };
    let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
    let total = world.campaign().unwrap().total_coins();
    for _ in 0..100 * DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    assert_eq!(campaign.total_coins(), total);
    let (credit, mint) = (campaign.credit_totals(), campaign.mint_totals());
    assert!(credit.from_vault > 0, "the vault never lent");
    assert!(credit.retired > 0, "no coin went back to the vault");
    assert!(credit.retired <= credit.from_vault);
    // The vault holds what it started with, less what was struck and what is still out on loan.
    assert_eq!(
        campaign.mint_vault(),
        1_100 * 1_500 - mint.coins - credit.from_vault + credit.retired
    );
    assert_eq!(campaign.circulating_coins(), total - campaign.mint_vault());
    assert_books_agree(&world, "with a mint");
}

#[test]
fn most_of_what_is_lent_comes_back() {
    // Lending that is mostly lost is alms under another name (PROGRESS.md records the terms
    // that were tried and why).
    for seed in 1..=3 {
        let world = game(seed, 60, ON);
        let totals = world.campaign().unwrap().credit_totals();
        assert!(
            totals.defaults < totals.loans / 2,
            "seed {seed}: {totals:?}"
        );
        assert!(
            totals.repaid > 2 * (totals.written_off + totals.forgiven),
            "seed {seed}: {totals:?}"
        );
    }
    // On the islands this was measured on: with owners for the land a treasury is once left
    // without alms and lends, as it should (seeds 1-3).
    let plain = CampaignOptions {
        holdings: false,
        // Nor charters, minting and the laws of an era, in the game since 2026-12-30.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        ..ON
    };
    for seed in 1..=3 {
        let world = game(seed, 60, plain);
        assert_eq!(
            world.campaign().unwrap().credit_totals().public_loans,
            0,
            "the treasury lends only after alms run out"
        );
    }
}

#[test]
fn credit_grows_up_with_the_island() {
    // Founders lend by word; with tallies, law and banking the terms change, and houses are
    // bought on credit only once debts are signed.
    // Without the lore of the land and office careers, with which a town may keep tallies by year 3.
    let plain = CampaignOptions {
        land: false,
        offices: false,
        lore: false,
        ..ON
    };
    let young = game(7, 3, plain);
    let campaign = young.campaign().unwrap();
    for town in 0..young.town_count() {
        assert_eq!(
            campaign.credit_stage(town).0,
            "favor",
            "town {town} at year 3"
        );
    }
    assert!(campaign.credit_totals().loans > 0);
    assert_eq!(
        campaign.credit_totals().interest,
        0,
        "a favour bore interest"
    );
    assert_eq!(campaign.credit_totals().seized, 0, "a favour was seized");
    assert_eq!(campaign.credit_totals().house_loans, 0);

    // Island 1, for island 7 is a poor one whose towns empty and lose what they knew.
    let mut world = World::new_seeded_campaign(1, 1_100, Difficulty::Gentle, ON);
    world.use_end_month(LONG_END_MONTH).unwrap();
    for _ in 0..200 * DAYS {
        world.advance_day();
    }
    let campaign = world.campaign().unwrap();
    let stages: Vec<_> = (0..world.town_count())
        .map(|town| campaign.credit_stage(town).0)
        .collect();
    assert!(
        stages.contains(&"bank"),
        "no town reached banking: {stages:?}"
    );
    let totals = campaign.credit_totals();
    assert!(totals.interest > 0 && totals.seized > 0);
    assert!(totals.house_loans > 0, "no house was bought on credit");
    assert!(totals.cargo_loans > 0, "no cargo sailed on credit");
    // Banking brought banks: deposits make more money than there is coin, and it adds up.
    assert!(totals.deposited > 0, "no bank ever took a deposit");
    let deposits: u64 = (0..world.town_count())
        .map(|town| campaign.bank(town).deposits)
        .sum();
    let chests: u64 = (0..world.town_count())
        .map(|town| campaign.bank(town).vault)
        .sum();
    assert_eq!(
        campaign.money_supply(),
        campaign.circulating_coins() - chests + deposits
    );
    let runs = campaign
        .events()
        .filter(|e| e.kind == EventKind::BankRun)
        .count() as u32;
    assert_eq!(runs, totals.bank_runs);
    let changes: Vec<_> = campaign
        .events()
        .filter(|e| e.kind == EventKind::Credit && e.text.contains("manera de fiar"))
        .collect();
    assert!(
        changes.len() >= world.town_count(),
        "{} changes",
        changes.len()
    );
    assert!(changes.iter().any(|e| e.cause.is_some()));
    assert_books_agree(&world, "at year 200");
}
