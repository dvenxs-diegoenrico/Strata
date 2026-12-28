use strata_sim::audit::{self, flags, AuditMap, SeedAudit};
use strata_sim::campaign::{CampaignOptions, Difficulty};

const YEARS: u32 = 4;

fn quick(seed: u32) -> SeedAudit {
    audit::run_seed(seed, YEARS, Difficulty::Gentle, CampaignOptions::ALL)
}

#[test]
fn the_same_seed_audits_to_the_same_hash_and_figures() {
    let (a, b) = (quick(7), quick(7));
    assert_eq!(a, b);
    assert!(audit::diff(&a, &b).is_empty());
    assert_eq!(a.months, YEARS * 12);
    assert!(a.population > 0 && !a.events.is_empty());
}

#[test]
fn different_seeds_differ_and_the_diff_names_the_fields() {
    let (a, b) = (quick(7), quick(8));
    assert_ne!(a.state_hash, b.state_hash);
    let fields = audit::diff(&a, &b);
    assert!(fields.iter().any(|f| f.starts_with("seed:")));
    assert!(fields.iter().any(|f| f.starts_with("state_hash:")));
}

#[test]
fn an_audit_runs_the_years_it_is_asked_for() {
    // 200 since games can last that long (`campaign/length.rs`); it was 100.
    assert_eq!(audit::MAX_YEARS, 200);
    let a = audit::run_seed(3, 1, Difficulty::Gentle, CampaignOptions::NONE);
    assert_eq!(a.months, 12);
}

#[test]
fn an_audit_counts_thefts_and_how_risings_end() {
    let islands = [2, 7].map(|seed| {
        let options = CampaignOptions::ALL;
        audit::run_seed_on(seed, 20, Difficulty::Gentle, options, 0, AuditMap::Game)
    });
    for a in &islands {
        let ended = a.rebel_wins + a.government_wins + a.stalemates;
        assert!(a.thefts > 0 && ended <= a.risings, "{}", a.seed);
    }
}

/// A synthetic seed: every field neutral, then shaped by the test.
fn fake(seed: u32, ending: &'static str) -> SeedAudit {
    let mut a = quick(1);
    a.seed = seed;
    a.ending = ending;
    a.extinct_year = None;
    a.price_min = 20;
    a.price_max = 60;
    a.medicine_year = [
        Some(0),
        Some(10),
        Some(20),
        Some(40),
        Some(60),
        Some(80),
        Some(95),
    ];
    a.top_rank = 6;
    a.ranks = [500, 250, 120, 80, 40, 10];
    a.statutes = vec![
        [0, 1, 2, 0],
        [1, 2, 0, 1],
        [2, 0, 1, 2],
        [0, 1, 2, 0],
        [1, 2, 0, 1],
    ];
    a.era_laws = vec![vec![]; 5];
    a
}

fn codes(batch: &[SeedAudit], code: &str, subject: &str) -> bool {
    flags::summarize(batch)
        .flags
        .iter()
        .any(|f| f.code == code && f.subject == subject)
}

#[test]
fn ending_shares_are_flagged_at_the_two_and_sixty_five_percent_lines() {
    // 50 seeds: one ending at exactly 2 % (1 seed) is alive; 0 seeds is dead.
    let mut batch: Vec<SeedAudit> = (0..50).map(|s| fake(s, "continuity")).collect();
    for (i, e) in ["civil_war", "deposition", "famine", "riot_cycle"]
        .iter()
        .enumerate()
    {
        for a in batch.iter_mut().skip(i * 4).take(4) {
            a.ending = e;
        }
    }
    batch[49].ending = "civil_war"; // civil_war 5/50
    assert!(!codes(&batch, "DEAD", "ending riot_cycle"));
    assert!(
        codes(&batch, "DOMINANT", "ending continuity"),
        "33/50 = 660‰ > 650‰"
    );
    batch[48].ending = "famine"; // continuity 32/50 = 640‰
    assert!(!codes(&batch, "DOMINANT", "ending continuity"));
    for a in batch
        .iter_mut()
        .filter(|a| a.ending == "riot_cycle")
        .skip(1)
    {
        a.ending = "famine";
    }
    assert!(
        !codes(&batch, "DEAD", "ending riot_cycle"),
        "1/50 = 20‰ is not under 20‰"
    );
    for a in batch.iter_mut().filter(|a| a.ending == "riot_cycle") {
        a.ending = "famine";
    }
    assert!(codes(&batch, "DEAD", "ending riot_cycle"));
    assert!(codes(&batch, "NOT_BUILT", "ending line_extinct"));
}

#[test]
fn pacing_economy_and_extinction_outliers_name_their_seeds() {
    let mut batch: Vec<SeedAudit> = (0..10).map(|s| fake(s, "continuity")).collect();
    batch[3].medicine_year[4] = Some(5); // median 60, 5 < 33 % of 60
    batch[4].price_max = 300; // 15× the lowest price
    batch[5].extinct_year = Some(70);
    let s = flags::summarize(&batch);
    let find = |code: &str| {
        s.flags
            .iter()
            .find(|f| f.code == code)
            .map(|f| f.seeds.clone())
    };
    assert_eq!(find("EARLY"), Some(vec![3]));
    assert_eq!(find("PRICE_SWING"), Some(vec![4]));
    assert_eq!(find("EXTINCT"), Some(vec![5]));
}

#[test]
fn an_apex_rank_holding_too_many_workers_is_not_scarce() {
    let mut batch: Vec<SeedAudit> = (0..4).map(|s| fake(s, "continuity")).collect();
    assert!(!flags::summarize(&batch)
        .flags
        .iter()
        .any(|f| f.code == "NOT_SCARCE"));
    for a in &mut batch {
        a.ranks = [400, 200, 100, 100, 100, 100];
    }
    assert!(flags::summarize(&batch)
        .flags
        .iter()
        .any(|f| f.code == "NOT_SCARCE"));
}

#[test]
fn the_audit_measures_the_map_new_games_use() {
    let (game, original) = (
        audit::run_seed_on(
            4,
            1,
            Difficulty::Gentle,
            CampaignOptions::GAME,
            0,
            AuditMap::Game,
        ),
        audit::run_seed_on(
            4,
            1,
            Difficulty::Gentle,
            CampaignOptions::GAME,
            0,
            AuditMap::Original,
        ),
    );
    assert_eq!((game.map, original.map), ("juego", "original"));
    assert_ne!(game.state_hash, original.state_hash, "two maps, two worlds");
}
