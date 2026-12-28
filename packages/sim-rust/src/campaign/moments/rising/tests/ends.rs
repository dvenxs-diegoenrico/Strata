//! How a rising ends, and what is left of the sides.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Road {
    RebelsWin,
    GovernmentWins,
    LeaderDies,
    Stalemate,
}
use Road::*;
const ROADS: [Road; 4] = [RebelsWin, GovernmentWins, LeaderDies, Stalemate];

/// The round that ends the war this way.
fn end(case: &mut Case, road: Road) {
    let town = case.town;
    let leader = case.war().organizer;
    let war = case.edit().rebellions[town].as_mut().unwrap();
    match road {
        RebelsWin => war.momentum = 9_000,
        GovernmentWins => war.momentum = -9_000,
        LeaderDies => {
            case.with(|campaign, world| campaign.die(world, leader, DeathCause::Illness, None));
        }
        Stalemate => (war.momentum, war.rounds) = (0, 11),
    }
    case.edit().day += DAYS_PER_MONTH;
    case.month();
    assert!(case.campaign().rebellion(town).is_none(), "{road:?}");
}

/// A war with one rebel, one of the government, one who keeps out and one undeclared, all known
/// to a witness on each side and to the leader.
struct Sides {
    case: Case,
    /// Rebel, government, out, undeclared.
    known: [usize; 4],
    /// Of the people, of the owners, and the leader.
    witnesses: [usize; 3],
}

fn sides() -> Sides {
    let mut case = risen();
    // The last of each group: the dead of a round are picked by day, and are others.
    let people: Vec<usize> = case.plain(PEOPLE).into_iter().rev().collect();
    let owners: Vec<usize> = case.plain(0).into_iter().rev().collect();
    let known = [people[0], people[1], people[2], people[3]];
    let witnesses = [people[4], owners[0], case.war().organizer];
    case.take(known[0], Stance::Rebels);
    case.take(known[1], Stance::Government);
    case.take(known[2], Stance::Out);
    for &id in &witnesses {
        let met = [
            (known[0], 10),
            (known[1], 0),
            (known[2], 10),
            (known[3], 10),
        ];
        case.edit().lives[id].opinions = met.to_vec();
    }
    Sides {
        case,
        known,
        witnesses,
    }
}

#[test]
fn winners_remember_who_stood_where() {
    for road in ROADS {
        let Sides {
            mut case,
            known,
            witnesses,
        } = sides();
        end(&mut case, road);
        for id in known.iter().chain(&witnesses[..2]) {
            assert!(case.world.people[*id].died.is_none(), "{road:?} {id}");
        }
        let think = |of: usize| known.map(|id| opinion(&case.world, of, id));
        let same = [10, 0, 10, 10];
        let rebels = [18, -8, 10, 10];
        let loyal = [2, 8, 10, 10];
        let expected = match road {
            RebelsWin => [rebels, same, rebels],
            GovernmentWins | LeaderDies => [same, loyal, same],
            Stalemate => [same; 3],
        };
        assert_eq!(witnesses.map(think), expected, "{road:?}");
    }
}

#[test]
fn only_opinions_there_already_change_and_within_bounds() {
    let Sides {
        mut case,
        known,
        witnesses,
    } = sides();
    let [rebel, loyal, ..] = known;
    case.edit().lives[witnesses[0]].opinions = vec![(rebel, 97), (loyal, -97)];
    case.edit().lives[witnesses[2]].opinions = vec![(loyal, 5)];
    end(&mut case, RebelsWin);
    let opinions = |id: usize| &case.campaign().lives[id].opinions;
    assert_eq!(*opinions(witnesses[0]), [(rebel, 100), (loyal, -100)]);
    assert_eq!(*opinions(witnesses[2]), [(loyal, -3)]);
    // It is what the winners think of them, not the other way round.
    let whoever = case.campaign().lives[loyal].opinions.iter();
    assert_eq!(whoever.filter(|(id, _)| *id == witnesses[0]).count(), 0);
}

/// The leader follows no council group: rich by now, they still win with the rebels.
#[test]
fn a_leader_whose_group_changed_remembers_as_a_rebel() {
    for (road, thinks) in [(RebelsWin, [18, -8]), (GovernmentWins, [10, 0])] {
        let Sides {
            mut case,
            known,
            witnesses,
        } = sides();
        case.edit().lives[witnesses[2]].values[3] = 255;
        end(&mut case, road);
        let think = [0, 1].map(|nth| opinion(&case.world, witnesses[2], known[nth]));
        assert_eq!(think, thinks, "{road:?}");
    }
}

/// Rounds count a ruler of the people among them, but a ruler who falls or stays remembers as the
/// government does, unless they led the rising.
#[test]
fn a_ruler_of_the_people_remembers_as_the_government() {
    let same = [10, 0, 10, 10];
    for (leads, road, thinks) in [
        (false, RebelsWin, same),
        (false, GovernmentWins, [2, 8, 10, 10]),
        (true, RebelsWin, [18, -8, 10, 10]),
        (true, GovernmentWins, same),
    ] {
        let Sides {
            mut case,
            known,
            witnesses,
        } = sides();
        let town = case.town;
        let ruler = if leads { witnesses[2] } else { witnesses[0] };
        case.edit().seats[town].as_mut().unwrap().ruler = ruler;
        assert!(case.sides()[0].contains(&ruler));
        end(&mut case, road);
        assert!(leads || case.world.people[ruler].died.is_none());
        let think = known.map(|id| opinion(&case.world, ruler, id));
        assert_eq!(think, thinks, "leads {leads}, {road:?}");
    }
}

#[test]
fn a_rising_that_ends_withdraws_the_question_and_clears_the_sides() {
    for road in ROADS {
        let mut case = risen();
        let friend = case.plain(PEOPLE)[5];
        case.take(friend, Stance::Rebels);
        case.edit().moments.waiting[0].usual = JOIN;
        end(&mut case, road);
        assert!(case.stances().is_empty(), "{road:?}");
        assert!(!case.asked(), "{road:?}");
        assert_eq!(case.answer(JOIN), Err("La ocasión ya pasó."));
        // The question of one rising is not that of the next.
        let town = case.town;
        let next = case.plain_leader();
        let event = case.campaign().events.len();
        case.edit().rebellions[town] = Some(rising(next, event));
        assert!(!case.asked(), "{road:?}");
        case.dawn();
        assert!(case.stances().is_empty(), "{road:?}");
        assert!(case.campaign().moments.waiting.is_empty());
    }
}

impl Case {
    /// Someone alive who could lead the next rising.
    fn plain_leader(&self) -> usize {
        let groups = self.groups();
        let mut people = groups[PEOPLE].iter().copied();
        people
            .find(|&id| id != self.who && id != self.ruler())
            .unwrap()
    }
}

#[test]
fn whoever_dies_leaves_leads_or_rules_is_not_asked_any_more() {
    let base = risen();
    let (who, town) = (base.who, base.town);
    for change in ["none", "dies", "leaves", "leads", "rules", "leader dies"] {
        let mut case = base.clone();
        case.edit().moments.waiting[0].usual = JOIN;
        let leader = case.war().organizer;
        match change {
            "dies" => {
                case.with(|campaign, world| campaign.die(world, who, DeathCause::Illness, None));
            }
            "leaves" => case.world.people[who].town = town + 1,
            "leads" => case.edit().rebellions[town].as_mut().unwrap().organizer = who,
            "rules" => case.edit().seats[town].as_mut().unwrap().ruler = who,
            "leader dies" => {
                case.with(|campaign, world| campaign.die(world, leader, DeathCause::Illness, None));
            }
            _ => {}
        }
        let stands = change == "none";
        assert_eq!(case.asked(), stands, "{change}");
        case.dawn();
        assert_eq!(case.stances().contains_key(&who), stands, "{change}");
    }
}
