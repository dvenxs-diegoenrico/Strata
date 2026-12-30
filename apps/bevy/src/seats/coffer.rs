//! What is lent and what is saved: two neighbours over a loan, the bank and its safe, and its
//! doors shut after a run. A life and a town share these scenes: each sees them from its seat.
//! Who owes whom, how much, how the town lends and what is in the safe are read from the world.
use std::collections::BTreeMap;

use strata_sim::campaign::{Lender, Purpose};
use strata_sim::demo_world::TOWN_NAMES;

use super::choice::board::Board;
use super::furniture::{Thing, DEEDS, TALLIES};
use super::ground::Ground;
use super::life::Seen;
use super::line::many;
use super::pantry::callers;
use super::room::Use;
use super::set::{round, toward, Gesture, Prop, Set};
use crate::kit::figures::Trade;
use crate::scenery::Point;

/// What one home owes one lender, however many loans it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Debt {
    pub borrower: usize,
    pub lender: Lender,
    pub owed: u64,
    /// What most of it was for.
    pub purpose: Purpose,
    /// It was not paid when it came due.
    pub failed: bool,
}

/// How a town agrees a loan.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// By word, at the door of a house.
    Word,
    /// With notched sticks.
    Sticks,
    /// On paper.
    Paper,
}

pub fn way(seen: &Seen) -> Way {
    match seen.campaign.credit_stage(seen.town()).0 {
        "favor" => Way::Word,
        "tally" => Way::Sticks,
        _ => Way::Paper,
    }
}

/// The open debts that `fits`, the greatest first.
fn debts(seen: &Seen, fits: impl Fn(usize, Lender) -> bool) -> Vec<Debt> {
    let mut found: BTreeMap<(usize, u8, usize), (Debt, u64)> = BTreeMap::new();
    for loan in seen.campaign.loans() {
        if loan.owed == 0 || !fits(loan.borrower, loan.lender) {
            continue;
        }
        let (kind, whose) = match loan.lender {
            Lender::Home(home) => (0, home),
            Lender::Treasury(town) => (1, town),
            Lender::Bank(town) => (2, town),
        };
        let new = Debt {
            borrower: loan.borrower,
            lender: loan.lender,
            owed: 0,
            purpose: loan.purpose,
            failed: false,
        };
        let (debt, most) = found
            .entry((loan.borrower, kind, whose))
            .or_insert((new, 0));
        debt.owed += loan.owed;
        debt.failed |= loan.defaulted.is_some();
        if loan.owed > *most {
            (debt.purpose, *most) = (loan.purpose, loan.owed);
        }
    }
    let mut out: Vec<Debt> = found.into_values().map(|(debt, _)| debt).collect();
    out.sort_by_key(|debt| (std::cmp::Reverse(debt.owed), debt.borrower));
    out
}

/// What the homes of the town owe.
pub fn of_town(seen: &Seen) -> Vec<Debt> {
    let town = seen.town();
    debts(seen, |home, _| {
        seen.campaign
            .household(home)
            .is_some_and(|home| home.town == town)
    })
}

/// What the home of the followed person owes, and what it is owed.
pub fn of_home(seen: &Seen) -> (Vec<Debt>, Vec<Debt>) {
    let mine = seen.life.household;
    (
        debts(seen, |home, _| home == mine),
        debts(seen, |_, lender| lender == Lender::Home(mine)),
    )
}

/// Whoever speaks for a home: the first grown one alive.
fn head(seen: &Seen, home: usize) -> Option<usize> {
    let members = &seen.campaign.household(home)?.members;
    let alive = || members.iter().copied().filter(|&id| seen.alive(id));
    alive()
        .find(|&id| seen.age(id) >= 16)
        .or_else(|| alive().find(|&id| seen.age(id) >= 3))
}

/// Whether the followed person's home has anything to do with loans or a bank.
pub fn has_accounts(seen: &Seen) -> bool {
    let (campaign, home) = (seen.campaign, seen.life.household);
    campaign.credit_enabled()
        && (campaign.household_debt(home) > 0
            || campaign.household_claims(home) > 0
            || campaign.household_deposit(home) > 0)
}

/// Whoever keeps the books of the town: the best at trade of those who are not `but`.
fn keeper(seen: &Seen, but: &[usize]) -> Option<usize> {
    let grown = seen.others(usize::MAX, |age| age >= 18);
    let mut free = grown.iter().copied().filter(|id| !but.contains(id));
    let first = free.clone().next();
    free.find(|&id| seen.trade(id) == Trade::Commerce).or(first)
}

/// Two people over a loan, as the town agrees them. `mine` is the followed person, who stands by
/// whoever speaks for their home; `homes` is how many owe.
struct Deal {
    lender: Option<usize>,
    borrower: Option<usize>,
    lends: String,
    owes: String,
    purpose: Purpose,
    homes: usize,
}

const DESK: Point = [-0.02, 0.0, -0.02];

fn deal<'a, 'w>(seen: &'a Seen<'w>, deal: &Deal, mine: Option<usize>) -> Board<'a, 'w> {
    let way = way(seen);
    let mut board = match way {
        Way::Word => Board::outdoors(seen, Ground::Yard),
        _ => Board::room(seen, Use::Shop),
    };
    let (from, to, by) = if way == Way::Word {
        board.house([-0.09, 0.0, -0.27], 0.18);
        board.thing(Thing::Form, [-0.2, 0.0, -0.075], 0.35);
        board.put(Prop::kit("animal_hen", [0.165, 0.0, 0.05], 0.7));
        ([-0.052, 0.0, 0.0], [0.046, 0.0, 0.006], [0.1, 0.0, -0.022])
    } else {
        let behind = [DESK[0], 0.0, DESK[2] - 0.036];
        board.thing(Thing::Rug, [0.0, 0.0, 0.035], 0.0);
        board.thing(Thing::Loans(way == Way::Paper), DESK, 0.0);
        board.thing(Thing::Stool, behind, 0.0);
        let homes = deal.homes;
        if way == Way::Paper {
            let count = homes.min(usize::from(DEEDS)) as u8;
            board.thing(Thing::Deeds(count), [0.105, 0.0, -0.142], -0.05);
            board.thing(Thing::Shelf(false), [-0.19, 0.0, -0.148], 0.0);
        } else {
            let count = homes.min(usize::from(TALLIES)) as u8;
            board.thing(Thing::Tallies(count), [0.105, 0.0, -0.13], -0.08);
            board.thing(Thing::Shelf(true), [-0.19, 0.0, -0.148], 0.0);
        }
        board.thing(Thing::Stool, [0.066, 0.0, 0.012], 0.0);
        (behind, [0.066, 0.0, 0.012], [0.125, 0.0, 0.002])
    };
    let seated = way != Way::Word;
    // What changes hands: grain when it is for bread, coin for anything else.
    if !seated {
        let given = match deal.purpose {
            Purpose::Bread => Thing::Sacks(2),
            Purpose::House | Purpose::Cargo => Thing::Chest(1),
        };
        board.thing(given, [-0.003, 0.0, 0.03], 0.2);
    }
    if let Some(id) = deal.lender {
        let (gesture, yaw) = if seated {
            (Gesture::SitTalk, 0.35)
        } else {
            (Gesture::Buy, toward(from, to) * 0.75)
        };
        if board.who(id, gesture, from, yaw) {
            let at = if seated {
                [-0.085, 0.0, 0.03]
            } else {
                [-0.085, 0.0, 0.022]
            };
            board.name(id, at, &deal.lends);
        }
    }
    if let Some(id) = deal.borrower {
        let gesture = if seated { Gesture::Sit } else { Gesture::Talk };
        if board.who(id, gesture, to, toward(to, from) * 0.6) {
            let at = [0.082, 0.0, 0.03];
            board.name(id, at, &deal.owes);
        }
    }
    if let Some(id) = mine.filter(|&id| seen.age(id) >= 3) {
        let at = if deal.lender.and_then(|id| home(seen, id)) == Some(seen.life.household) {
            [from[0] - 0.052, 0.0, from[2] - 0.004]
        } else {
            by
        };
        board.who(id, Gesture::Listen, at, toward(at, [0.0, 0.0, 0.02]) * 0.6);
    }
    board
}

fn home(seen: &Seen, id: usize) -> Option<usize> {
    seen.campaign.life(id).map(|life| life.household)
}

fn coins(count: u64) -> String {
    many(count as usize, "moneda")
}

/// Who lends, in the words that go under them.
fn lends(lender: Lender) -> &'static str {
    match lender {
        Lender::Home(_) => "fía",
        Lender::Treasury(_) => "lleva la tesorería",
        Lender::Bank(_) => "lleva el banco",
    }
}

/// How the town lends: its greatest loan between two of its people, how many homes owe, and one
/// whose goods have been taken if there is any.
pub fn lending(seen: &Seen) -> Set {
    let all = of_town(seen);
    let town = seen.town();
    let here = |id: &usize| seen.world.person(*id).town == town;
    let homes = seen.campaign.town_credit(town).debtors as usize;
    let of = |debt: &Debt| {
        let borrower = head(seen, debt.borrower).filter(here)?;
        let lender = match debt.lender {
            Lender::Home(home) => head(seen, home).filter(here),
            _ => keeper(seen, &[borrower]),
        }?;
        Some((lender, borrower))
    };
    let shown = all.iter().find_map(|debt| Some((debt, of(debt)?)));
    let mut board = match shown {
        Some((debt, (lender, borrower))) => {
            let words = Deal {
                lender: Some(lender),
                borrower: Some(borrower),
                lends: lends(debt.lender).into(),
                owes: format!("debe {}", coins(debt.owed)),
                purpose: debt.purpose,
                homes,
            };
            deal(seen, &words, None)
        }
        None => {
            let nobody = Deal {
                lender: None,
                borrower: None,
                lends: String::new(),
                owes: String::new(),
                purpose: Purpose::Bread,
                homes,
            };
            deal(seen, &nobody, None)
        }
    };
    let indoors = way(seen) != Way::Word;
    // Those who wait their turn owe too.
    let waiting: Vec<usize> = all
        .iter()
        .filter(|debt| !debt.failed)
        .filter_map(|debt| head(seen, debt.borrower).filter(here))
        .collect();
    let line: &[Point] = if indoors {
        &[[-0.135, 0.0, 0.0], [-0.185, 0.0, 0.02]]
    } else {
        &[[-0.155, 0.0, -0.02], [-0.2, 0.0, 0.005]]
    };
    let mut ids = waiting;
    ids.dedup();
    board.group(&ids, line, DESK, &[Gesture::Idle, Gesture::Talk]);
    let failed = all.iter().filter(|debt| debt.failed);
    let failed = failed.filter_map(|debt| head(seen, debt.borrower).filter(here));
    if let Some(id) = failed.into_iter().next() {
        let at = [0.186, 0.0, 0.01];
        if board.who(id, Gesture::Grieve, at, -0.35) {
            board.thing(Thing::Chest(0), [0.222, 0.0, -0.03], -0.5);
            board.name(id, [0.188, 0.0, 0.066], "no pudo pagar");
        }
    }
    board.finish(0.5)
}

pub fn lending_caption(seen: &Seen) -> String {
    let (campaign, town) = (seen.campaign, seen.town());
    let place = TOWN_NAMES[town];
    let (_, how) = campaign.credit_stage(town);
    let credit = campaign.town_credit(town);
    let owe = match credit.debtors {
        0 => "Hoy nadie debe nada.".to_owned(),
        1 => format!("Una casa debe {}.", coins(credit.outstanding)),
        n => format!("{n} casas deben {}.", coins(credit.outstanding)),
    };
    let failed = match credit.in_default {
        0 => String::new(),
        1 => " Una está embargada.".to_owned(),
        n => format!(" {n} están embargadas."),
    };
    format!("En {place} {how}. {owe}{failed}")
}

/// How full the safe is, 0 to 3, by the part of what was entrusted to it that is there.
pub fn safe(vault: u64, deposits: u64) -> u8 {
    match (vault, vault * 100 / deposits.max(1)) {
        (0, _) => 0,
        (_, 0..=24) => 1,
        (_, 25..=44) => 2,
        _ => 3,
    }
}

/// Inside the bank: whoever is at the counter, those who save there and the safe.
pub fn bank(seen: &Seen, first: Option<usize>) -> Set {
    let campaign = seen.campaign;
    let view = campaign.bank(seen.town());
    if !view.open {
        return shut(seen, false, first);
    }
    let mut board = Board::room(seen, Use::Shop);
    let counter = [0.022, 0.0, -0.045];
    let safe_at = [0.14, 0.0, -0.118];
    board.thing(Thing::Counter, counter, 0.0);
    board.thing(Thing::Vault(safe(view.vault, view.deposits)), safe_at, -0.3);
    board.thing(Thing::Shelf(false), [-0.14, 0.0, -0.148], 0.0);
    board.thing(Thing::Rug, [-0.02, 0.0, 0.035], 0.0);
    // A little to the side, so whoever serves is seen through the window.
    let window = [counter[0] - 0.03, 0.0, counter[2] + 0.05];
    if let Some(id) = first.filter(|&id| seen.age(id) >= 3) {
        board.who(id, Gesture::Buy, window, 2.45);
    }
    let savers = callers(seen, 4, |home| campaign.household_deposit(home) > 0);
    // Whoever serves is not one of those who came.
    let mut there = savers.clone();
    there.extend(first);
    if let Some(id) = keeper(seen, &there) {
        board.who(
            id,
            Gesture::Talk,
            [counter[0] + 0.004, 0.0, counter[2] - 0.034],
            -0.3,
        );
    }
    let line: [Point; 4] = [
        window,
        [-0.066, 0.0, 0.018],
        [-0.118, 0.0, 0.028],
        [-0.17, 0.0, 0.036],
    ];
    let line = if first.is_some() { &line[1..] } else { &line };
    let gestures = [Gesture::Buy, Gesture::Idle, Gesture::Talk, Gesture::Idle];
    let gestures = &gestures[usize::from(first.is_some())..];
    board.group(&savers, line, window, gestures);
    board.sign(
        [safe_at[0] - 0.005, 0.0, 0.0],
        format!("la caja\n{}", coins(view.vault)),
    );
    board.sign(
        [-0.1, 0.0, 0.066],
        format!(
            "los ahorros\n{} de {}",
            coins(view.deposits),
            many(view.depositors as usize, "casa")
        ),
    );
    board.finish(0.56)
}

pub fn bank_caption(seen: &Seen) -> String {
    let place = TOWN_NAMES[seen.town()];
    let view = seen.campaign.bank(seen.town());
    if !view.open {
        return if view.runs > 0 {
            format!("El banco de {place} quebró y sigue cerrado.")
        } else {
            format!("En {place} no hay banco.")
        };
    }
    if view.deposits == 0 {
        return format!("El banco de {place} está abierto y nadie ha llevado aún sus ahorros.");
    }
    format!(
        "El banco de {place} guarda {} de los {} que le confiaron; el resto está prestado: le deben {}.",
        view.vault,
        view.deposits,
        coins(view.loans)
    )
}

/// The bank shut: with the town at its doors while the run is news, and later with hardly
/// anybody passing.
pub fn shut(seen: &Seen, news: bool, first: Option<usize>) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    let doors = [0.0, 0.0, -0.17];
    board.thing(Thing::BankFront(true), doors, 0.0);
    if let Some(id) = first.filter(|&id| seen.age(id) >= 3) {
        board.who(id, Gesture::Grieve, [0.03, 0.0, 0.01], 0.35);
    }
    if !news {
        board.onlookers(2, [0.0, 0.0, -0.06], [0.14, 0.1]);
        return board.finish(0.5);
    }
    let crowd = callers(seen, 14, |_| true);
    let places: Vec<Point> = (0..14)
        .map(|n| {
            let (row, place) = (n / 5, n % 5);
            let turn = -0.2 + 0.1 * place as f32 + 0.028 * (row % 2) as f32;
            let far = 0.115 + 0.052 * row as f32;
            round([0.0, 0.0, -0.095], [far, far], turn)
        })
        .collect();
    let gestures = [
        Gesture::Argue,
        Gesture::Cheer,
        Gesture::Grieve,
        Gesture::Argue,
        Gesture::Talk,
    ];
    // They turn to the doors and to each other: enough of each face is seen to know it.
    for (n, (&id, &at)) in crowd.iter().zip(&places).enumerate() {
        let to = toward(at, [0.0, 0.0, -0.1]);
        let yaw = to.signum() * to.abs().min(2.3);
        board.who(id, gestures[n % gestures.len()], at, yaw);
    }
    board.finish(0.52)
}

/// What the home of the followed person owes, is owed or has saved: the most of the three.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Account {
    Owes(Debt),
    Owed(Debt),
    Saves(u64),
}

fn account(seen: &Seen) -> Option<Account> {
    let (owes, owed) = of_home(seen);
    let saved = seen.campaign.household_deposit(seen.life.household);
    let owes = owes.first().map(|debt| (debt.owed, Account::Owes(*debt)));
    let owed = owed.first().map(|debt| (debt.owed, Account::Owed(*debt)));
    let saved = (saved > 0).then_some((saved, Account::Saves(saved)));
    // A debt weighs more on a home than what it has put by.
    owes.or_else(|| {
        let rest = [owed, saved];
        rest.into_iter().flatten().max_by_key(|&(much, _)| much)
    })
    .map(|(_, account)| account)
}

/// The accounts of the followed person's home, with whoever is at the other side of them.
pub fn accounts(seen: &Seen) -> Set {
    let me = seen.id;
    let debt = match account(seen) {
        Some(Account::Saves(_)) => return bank(seen, Some(me)),
        Some(Account::Owes(debt)) => {
            if matches!(debt.lender, Lender::Bank(town) if town == seen.town())
                && seen.campaign.bank(seen.town()).open
            {
                return bank(seen, Some(me));
            }
            debt
        }
        Some(Account::Owed(debt)) => debt,
        None => {
            let nobody = Deal {
                lender: None,
                borrower: Some(me),
                lends: String::new(),
                owes: "no debe nada".into(),
                purpose: Purpose::Bread,
                homes: 0,
            };
            return deal(seen, &nobody, Some(me)).finish(0.5);
        }
    };
    let borrower = head(seen, debt.borrower);
    let lender = match debt.lender {
        Lender::Home(home) => head(seen, home),
        _ => keeper(seen, &[me, borrower.unwrap_or(me)]),
    };
    let (owes, owed) = of_home(seen);
    let homes = if debt.borrower == seen.life.household {
        owes.len()
    } else {
        owed.len()
    };
    let words = Deal {
        lender,
        borrower,
        lends: lends(debt.lender).into(),
        owes: format!("debe {}", coins(debt.owed)),
        purpose: debt.purpose,
        homes,
    };
    deal(seen, &words, Some(me)).finish(0.5)
}

pub fn accounts_caption(seen: &Seen) -> String {
    let name = |id: Option<usize>| {
        id.map_or("alguien".to_owned(), |id| {
            seen.world.person(id).name(id).to_string()
        })
    };
    let me = name(Some(seen.id));
    let why = |purpose| match purpose {
        Purpose::Bread => "por pan",
        Purpose::House => "por su casa",
        Purpose::Cargo => "por un cargamento",
    };
    let late = |debt: &Debt| {
        if debt.failed {
            " No pudo pagar a tiempo."
        } else {
            ""
        }
    };
    let more = |count: usize, words: &str| match count {
        0 | 1 => String::new(),
        n => format!(" Y {words} {} más.", n - 1),
    };
    match account(seen) {
        Some(Account::Owes(debt)) => {
            let to = match debt.lender {
                Lender::Home(home) => name(head(seen, home)),
                Lender::Treasury(town) => format!("la tesorería de {}", TOWN_NAMES[town]),
                Lender::Bank(town) => format!("al banco de {}", TOWN_NAMES[town]),
            };
            let to = match debt.lender {
                Lender::Bank(_) => to,
                _ => format!("a {to}"),
            };
            let rest = more(of_home(seen).0.len(), "tiene deudas con");
            format!(
                "La casa de {me} debe {} {to}, {}.{}{rest}",
                coins(debt.owed),
                why(debt.purpose),
                late(&debt)
            )
        }
        Some(Account::Owed(debt)) => {
            let who = name(head(seen, debt.borrower));
            let rest = more(of_home(seen).1.len(), "le deben");
            format!(
                "{who} debe {} a la casa de {me}, {}.{}{rest}",
                coins(debt.owed),
                why(debt.purpose),
                late(&debt)
            )
        }
        Some(Account::Saves(saved)) => {
            format!("La casa de {me} tiene {} en el banco.", coins(saved))
        }
        None => format!("La casa de {me} no debe nada ni le deben."),
    }
}

#[cfg(test)]
mod tests;
