//! Money owed and money lost, as those it befalls take it.
use super::view::lines;
use super::*;

/// A default names the debtor and then whom they owed. The lender already thinks the worse of them
/// (`credit/collect.rs`), so what they feel adds little to that.
#[test]
fn a_default_shames_the_debtor_and_angers_the_lender() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    let (debtor, lender, stranger) = (people[0], people[1], people[2]);
    aged(&mut world, debtor, 40);
    let family = housemate(&world, debtor);
    let default = tell(&mut world, EventKind::Default, 0, &[debtor, lender]);
    campaign(&mut world).psyche_tone(default, -1);
    day_ends(&mut world);
    let felt = |person, feeling| feels(&world, person, feeling);
    assert_eq!(felt(debtor, Feeling::Shame), 60);
    assert_eq!(felt(family, Feeling::Shame), 30);
    assert_eq!(felt(lender, Feeling::Anger), 24);
    assert_eq!(mind(&world, stranger).feelings, [0; 10]);
    let opinion = world.campaign().unwrap().opinion(lender, debtor);
    assert_eq!(opinion, Some(-3), "less than what credit takes for it");
    assert!(mind(&world, lender).memories.is_empty());
    let said = &lines(&world, debtor)[0];
    assert_eq!(
        said,
        "Ahora: vergüenza leve por no haber pagado lo que debía."
    );
}

/// A home left empty owes too: then nobody is ashamed, and nobody is taken for the debtor.
#[test]
fn a_debt_of_nobody_shames_nobody() {
    let mut world = island(1_100);
    let lender = neighbours(&world, 0, 1)[0];
    tell(&mut world, EventKind::Default, 0, &[lender]);
    day_ends(&mut world);
    assert_eq!(mind(&world, lender).feelings, [0; 10]);
}

/// The chronicle names no saver, but who they are is known when the bank falls: they fear, or are
/// angry with whoever governs if they trust them little. The rest of the town hardly notices.
#[test]
fn a_run_on_the_bank_frightens_or_angers_its_savers() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 4);
    let (saver, wary, other, ruler) = (people[0], people[1], people[2], people[3]);
    seat(&mut world, 0, ruler);
    make(&mut world, wary, Disposition::Trust, 40);
    let run = tell(&mut world, EventKind::BankRun, 0, &[]);
    campaign(&mut world).psyche_befell(run, vec![saver, wary]);
    let family = housemate(&world, saver);
    day_ends(&mut world);
    assert_eq!(feels(&world, saver, Feeling::Fear), 70);
    assert_eq!(feels(&world, wary, Feeling::Anger), 70);
    assert_eq!(feels(&world, family, Feeling::Fear), 35);
    assert_eq!(feels(&world, other, Feeling::Fear), 4);
    let said = &lines(&world, saver)[0];
    assert_eq!(said, "Ahora: miedo leve por la caída del banco.");
    let said = &lines(&world, wary)[0];
    assert_eq!(said, "Ahora: rabia leve contra quien gobierna.");
    assert!(world.campaign().unwrap().psyche.unnamed.is_empty());
}
