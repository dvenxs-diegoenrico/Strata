use std::collections::BTreeSet;
use std::sync::OnceLock;

use strata_sim::demo_world::World as Island;

use super::super::furniture::Thing;
use super::super::rule::{self, Reign};
use super::super::set::What;
use super::super::tests::{all_drawn, all_in_sight, island};
use super::super::{life, rule::Scene as Town};
use super::*;
use crate::palette::Palette;
use crate::seasons::Season;

/// The island as its towns learn to lend, from a neighbour's word to banks with savers. It is
/// lived once for all the tests here.
fn moments() -> &'static [Island] {
    static LIVED: OnceLock<Vec<Island>> = OnceLock::new();
    LIVED.get_or_init(|| {
        std::thread::scope(|scope| {
            let years = [1, 9, 45, 60, 88];
            let lives = years.map(|year| scope.spawn(move || island(336 * year + 60)));
            lives.map(|life| life.join().unwrap()).into()
        })
    })
}

fn things(set: &Set) -> Vec<Thing> {
    let of = |what: &What| match what {
        What::Thing(thing, _) => Some(*thing),
        _ => None,
    };
    set.props.iter().filter_map(|prop| of(&prop.what)).collect()
}

#[test]
fn a_town_is_seen_lending_as_it_knows_how_to() {
    let palette = Palette::load().unwrap();
    let mut ways = Vec::new();
    for world in moments() {
        for town in 0..world.town_count() {
            let Some(reign) = Reign::of(world, town).filter(|reign| !reign.living.is_empty())
            else {
                continue;
            };
            let owe = reign.campaign.town_credit(town);
            assert_eq!(rule::reel(&reign).contains(&Town::Lending), owe.debtors > 0);
            let set = rule::set(&reign, Town::Lending);
            let what = format!("lending in town {town}");
            all_in_sight(&set, &what);
            all_drawn(&set, &what, &palette);
            let way = way(&reign.host);
            if !ways.contains(&way) {
                ways.push(way);
            }
            // As many sticks or papers as homes owe.
            let homes = owe.debtors as u8;
            let there = things(&set);
            match way {
                Way::Word => assert!(!there.iter().any(|t| matches!(t, Thing::Loans(_)))),
                Way::Sticks => assert!(there.contains(&Thing::Tallies(homes.min(TALLIES)))),
                Way::Paper => assert!(there.contains(&Thing::Deeds(homes.min(DEEDS)))),
            }
        }
    }
    assert!(ways.len() >= 2, "every town lends the same way: {ways:?}");
}

#[test]
fn a_home_is_seen_with_whoever_is_at_the_other_side_of_its_debt() {
    let palette = Palette::load().unwrap();
    let (mut owing, mut owed, mut saving) = (0, 0, 0);
    for world in moments() {
        for id in (0..world.people().len()).step_by(5) {
            let Some(seen) = Seen::of(world, id).filter(|seen| seen.alive(id)) else {
                continue;
            };
            let there = life::reel(&seen).contains(&life::Scene::Accounts);
            assert_eq!(there, has_accounts(&seen));
            if !there {
                continue;
            }
            let set = life::set(&seen, life::Scene::Accounts);
            let what = format!("the accounts of {id}: {:?}", account(&seen));
            all_in_sight(&set, &what);
            let once: BTreeSet<usize> = set.actors.iter().map(|actor| actor.id).collect();
            assert_eq!(once.len(), set.actors.len(), "{what}");
            assert!(seen.age(id) < 3 || once.contains(&id), "{what}");
            let words = accounts_caption(&seen);
            assert!((20..220).contains(&words.chars().count()), "{words}");
            match account(&seen).unwrap() {
                Account::Owes(debt) | Account::Owed(debt) => {
                    assert!(words.contains(&debt.owed.to_string()), "{words}");
                    if let Lender::Home(home) = debt.lender {
                        for side in [home, debt.borrower] {
                            let head = head(&seen, side);
                            assert!(head.is_none_or(|head| once.contains(&head)), "{what}");
                        }
                    }
                    if debt.borrower == seen.life.household {
                        owing += 1;
                    } else {
                        owed += 1;
                    }
                }
                Account::Saves(_) => saving += 1,
            }
            if owing + owed + saving < 30 {
                all_drawn(&set, &what, &palette);
            }
        }
    }
    assert!(owing > 0 && owed > 0, "{owing} owe and {owed} are owed");
    assert!(saving > 0, "nobody saves");
}

#[test]
fn a_bank_shows_its_safe_and_a_town_without_one_a_shut_door() {
    let palette = Palette::load().unwrap();
    let mut open = 0;
    for world in moments() {
        for town in 0..world.town_count() {
            let Some(reign) = Reign::of(world, town).filter(|reign| !reign.living.is_empty())
            else {
                continue;
            };
            let view = reign.campaign.bank(town);
            for scene in [Town::Bank, Town::Run] {
                let set = rule::set(&reign, scene);
                let what = format!("{scene:?} of town {town}");
                all_in_sight(&set, &what);
                all_drawn(&set, &what, &palette);
                let there = things(&set);
                if scene == Town::Bank && view.open {
                    let full = safe(view.vault, view.deposits);
                    assert!(there.contains(&Thing::Vault(full)) && there.contains(&Thing::Counter));
                    open += 1;
                } else {
                    assert!(there.contains(&Thing::BankFront(true)), "{what}");
                }
            }
        }
    }
    assert!(open > 0, "no town has a bank by then");
}

#[test]
fn a_safe_is_as_full_as_what_it_was_trusted_with() {
    assert_eq!(safe(0, 0), 0);
    assert_eq!(safe(0, 500), 0);
    assert_eq!(safe(1, 500), 1);
    assert_eq!(safe(150, 500), 2);
    assert_eq!(safe(300, 500), 3);
    let mut last = 0;
    for vault in 0..=500 {
        assert!(safe(vault, 500) >= last);
        last = safe(vault, 500);
    }
}

#[test]
fn what_is_lent_and_saved_with_has_a_look_in_every_era() {
    let palette = Palette::load().unwrap();
    let things = [
        Thing::Loans(false),
        Thing::Loans(true),
        Thing::Tallies(0),
        Thing::Tallies(TALLIES),
        Thing::Deeds(0),
        Thing::Deeds(DEEDS),
        Thing::Counter,
        Thing::Vault(0),
        Thing::Vault(3),
        Thing::BankFront(true),
        Thing::BankFront(false),
    ];
    for look in 0..7 {
        for thing in things {
            let what = What::Thing(thing, look);
            let missing = super::super::set::missing(&what, Season::Summer, &palette);
            assert!(missing.is_empty(), "{what:?} asks for {missing:?}");
            let mesh = super::super::set::shape(&what, Season::Summer, None, &palette);
            assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
            assert!(
                mesh.positions.iter().all(|at| at[1] > -0.002),
                "{what:?} sinks"
            );
        }
    }
}
