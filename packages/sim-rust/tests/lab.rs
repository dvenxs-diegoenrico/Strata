use strata_sim::campaign::Difficulty;
use strata_sim::lab::{self, Metrics};

const YEARS: u32 = 3;

#[test]
fn same_seed_and_rules_give_identical_metrics() {
    let o = lab::parse_rules("all").unwrap();
    let a = lab::run_metrics(7, YEARS, Difficulty::Gentle, o);
    let b = lab::run_metrics(7, YEARS, Difficulty::Gentle, o);
    assert_eq!(a, b);
    assert!(a.population > 0 && a.events > 0);
}

#[test]
fn twin_worlds_with_equal_rules_never_diverge() {
    let o = lab::parse_rules("careers,state").unwrap();
    let t = lab::twin(3, YEARS, Difficulty::Gentle, o, o);
    assert_eq!(t.diverged, None);
    assert_eq!(t.a, t.b);
    assert_eq!(t.a.len(), YEARS as usize);
}

#[test]
fn switching_a_layer_off_changes_the_world_and_its_counters() {
    let all = lab::parse_rules("all").unwrap();
    let dry = lab::parse_rules("all,-floods,-spoilage").unwrap();
    let t = lab::twin(3, YEARS, Difficulty::Gentle, all, dry);
    assert!(t.diverged.is_some());
    let (a, b) = (t.a.last().unwrap(), t.b.last().unwrap());
    assert_eq!((b.floods, b.grain_spoiled), (0, 0));
    assert!(a.grain_spoiled > 0);
}

#[test]
fn batch_summary_and_headline_are_consistent() {
    let all = lab::parse_rules("all").unwrap();
    let dry = lab::parse_rules("all,-spoilage").unwrap();
    let a: Vec<Metrics> = (1..=2)
        .map(|s| lab::run_metrics(s, YEARS, Difficulty::Gentle, all))
        .collect();
    let b: Vec<Metrics> = (1..=2)
        .map(|s| lab::run_metrics(s, YEARS, Difficulty::Gentle, dry))
        .collect();
    let stats = lab::summarize(&a);
    assert!(stats.iter().all(|s| s.min <= s.mean && s.mean <= s.max));
    assert!(lab::headline(&a, &a, 1, 5).is_empty());
    assert!(lab::headline(&a, &b, 10, 5)
        .iter()
        .any(|l| l.starts_with("grano podrido")));
}

#[test]
fn replay_of_an_old_rule_set_is_unaffected_by_the_lab() {
    // The lab only builds worlds through the public constructor: "none" is the plain campaign.
    let none = lab::parse_rules("none").unwrap();
    let w = lab::run_world(5, 1, Difficulty::Gentle, none);
    assert_eq!(Metrics::of(&w).floods, 0);
}
