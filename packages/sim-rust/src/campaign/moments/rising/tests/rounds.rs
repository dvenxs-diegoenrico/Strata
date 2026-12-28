//! Who fights, who can fall and how strong each side is.
use super::*;

#[test]
fn with_nobody_declared_a_round_equals_today() {
    let mut on = eve();
    let mut off = on.clone();
    off.edit().surprises_on = false;
    for case in [&mut on, &mut off] {
        case.month();
    }
    on.edit().moments.stances = Stances::default();
    let [owners, people, faithful] = on.groups();
    assert!(!owners.is_empty() && !faithful.is_empty());
    assert_eq!(on.sides(), [people, [owners, faithful].concat()]);
    assert_eq!(on.power(), [0, 0]);
    for _ in 0..12 {
        for case in [&mut on, &mut off] {
            case.edit().day += DAYS_PER_MONTH;
            case.month();
        }
        assert_eq!(whole(&on), whole(&off));
        assert_eq!(told(&on), told(&off));
    }
    assert!(on.campaign().rebellion_totals.dead > 0);
}

/// Only stances of their own side change neither who can fall nor in what order.
#[test]
fn declaring_for_their_own_side_moves_nobody() {
    let mut case = risen();
    let before = case.sides();
    let rebel = case.plain(PEOPLE)[3];
    let owner = case.plain(0)[0];
    case.take(rebel, Stance::Rebels);
    case.take(owner, Stance::Government);
    assert_eq!(case.sides(), before);
    // Whoever crosses goes from one side to the other.
    case.take(rebel, Stance::Government);
    case.take(owner, Stance::Rebels);
    let [rebels, loyal] = case.sides();
    assert!(!rebels.contains(&rebel) && loyal.contains(&rebel));
    assert!(rebels.contains(&owner) && !loyal.contains(&owner));
}

#[test]
fn whoever_keeps_out_cannot_fall() {
    let mut fell = Vec::new();
    for out in [false, true] {
        let mut case = risen();
        let mut quiet: Vec<usize> = (0..3).flat_map(|group| case.plain(group)).collect();
        // A few stay on each side, so that there is someone to fall.
        quiet.retain(|id| id % 4 != 0);
        quiet.push(case.who);
        if out {
            case.answer(KEEP_OUT).unwrap();
            for &id in &quiet {
                case.take(id, Stance::Out);
            }
        }
        for _ in 0..12 {
            case.round();
        }
        let dead = |id: &&usize| case.world.people[**id].died.is_some();
        fell.push(quiet.iter().filter(dead).count());
        assert!(case.campaign().rebellion_totals.dead > 0);
    }
    assert!(fell[0] > 0, "nobody would have fallen anyway");
    assert_eq!(fell[1], 0);
}

#[test]
fn declaring_adds_strength_up_to_the_cap() {
    let base = risen();
    let momentum = |case: &Case| {
        let mut case = case.clone();
        case.round();
        case.war().momentum
    };
    let before = momentum(&base);
    for (stance, side) in [(Stance::Rebels, 0), (Stance::Government, 1)] {
        for (count, added) in [(1, 2), (29, 58), (30, 60), (31, 60), (40, 60)] {
            let mut case = base.clone();
            for &id in base.plain(PEOPLE).iter().take(count) {
                case.take(id, stance);
            }
            let mut power = [0, 0];
            power[side] = added;
            assert_eq!(case.power(), power);
            let gains = [1, -1][side] * added / 2;
            assert_eq!(momentum(&case) - before, gains, "{count}");
        }
    }
    let mut case = base;
    for id in case.plain(PEOPLE).into_iter().take(40) {
        case.take(id, Stance::Out);
    }
    assert_eq!(case.power(), [0, 0]);
}

#[test]
fn only_those_alive_in_town_who_neither_lead_nor_rule_count() {
    let mut case = risen();
    let owner = case.plain(0)[0];
    let town = case.town;
    case.take(owner, Stance::Rebels);
    assert_eq!(case.power(), [2, 0]);
    let mut dead = case.clone();
    dead.with(|campaign, world| campaign.die(world, owner, DeathCause::War, None));
    let mut away = case.clone();
    away.world.people[owner].town = town + 1;
    let mut leads = case.clone();
    leads.edit().rebellions[town].as_mut().unwrap().organizer = owner;
    let mut rules = case.clone();
    rules.edit().seats[town].as_mut().unwrap().ruler = owner;
    for (name, case) in [
        ("dead", dead),
        ("away", away),
        ("leads", leads),
        ("rules", rules),
    ] {
        assert_eq!(case.power(), [0, 0], "{name}");
        assert!(!case.sides()[0].contains(&owner), "{name}");
    }
}

#[test]
fn those_undeclared_follow_the_group_of_the_day() {
    let mut case = risen();
    let [declared, undeclared] = [0, 1].map(|nth| case.plain(PEOPLE)[nth]);
    case.take(declared, Stance::Rebels);
    for id in [declared, undeclared] {
        assert!(case.sides()[0].contains(&id));
        case.edit().lives[id].values[3] = 255;
    }
    assert!([declared, undeclared]
        .iter()
        .all(|id| case.groups()[2].contains(id)));
    let [rebels, loyal] = case.sides();
    assert!(rebels.contains(&declared) && loyal.contains(&undeclared));
}
