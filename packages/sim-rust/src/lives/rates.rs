//! How often the followed life is asked something, about what, and for how much
//! (`strata-report --choices --live N --islands M`). Each life leaves everything to its character and
//! plans no year, so what is counted is what the island brings. Read-only: it only gives a player's
//! orders.
use super::{FOUNDERS, GROWN_UNTIL, KINDS, KIND_NAMES, START_AGE};
use crate::campaign::{Answers, CampaignOptions, Difficulty, MomentKind, Stakes};
use crate::demo_world::World;

/// Lives come of age in the first year of the island and in this one.
const LATER: u32 = 40;
/// Kinds of option `surprises`, from here on.
const NEW: usize = MomentKind::Accusation as usize;

/// What was asked of one life between sixteen and sixty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub person: usize,
    /// The year of the island in which they were chosen.
    pub from: u32,
    /// Moments by kind in each whole year between two birthdays.
    pub years: Vec<[u32; KINDS]>,
    /// The coins of those that are about an amount.
    pub stakes: Vec<(MomentKind, Stakes)>,
}

/// One island: the lives followed in it, one at a time, and what its residents answered with
/// nobody followed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Island {
    pub lives: Vec<Asked>,
    pub residents: Answers,
}

/// Follows up to `count` people who come of age in the first year of the island and as many forty
/// years later, each in a copy of the island.
pub fn island(seed: u32, count: usize, years: u32, options: CampaignOptions) -> Island {
    let mut world = World::new_seeded_campaign(seed, FOUNDERS, Difficulty::Gentle, options);
    let mut lives = Vec::new();
    while !world.finished() && world.month() < years * 12 {
        let days = world.tick() / 24;
        if days == 0 || days == LATER * 336 {
            for person in coming_of_age(&world, count) {
                lives.push(follow(world.clone(), person, years));
            }
        }
        world.advance_day();
    }
    let campaign = world.campaign().expect("a campaign");
    Island {
        lives,
        residents: *campaign.resident_answers(),
    }
}

/// Up to `count` people about to turn sixteen, spread over the island: ids run town by town.
fn coming_of_age(world: &World, count: usize) -> Vec<usize> {
    let young: Vec<usize> = world
        .people()
        .filter(|(_, one)| one.died.is_none() && one.age(world.month()) == START_AGE - 1)
        .map(|(id, _)| id)
        .collect();
    let count = count.min(young.len());
    (0..count).map(|n| young[n * young.len() / count]).collect()
}

fn follow(mut world: World, person: usize, years: u32) -> Asked {
    let mut asked = Asked {
        person,
        from: world.month() / 12,
        ..Asked::default()
    };
    while world.alive(person) && world.person(person).age(world.month()) < START_AGE {
        world.advance_day();
    }
    if !world.alive(person) || world.follow(person).is_err() {
        return asked;
    }
    // The first page opens on the day they are followed; what comes before it is no whole year.
    let mut year: Option<[u32; KINDS]> = None;
    let mut stakes = Vec::new();
    while !world.finished() && world.month() < years * 12 && world.alive(person) {
        while let Some(kind) = world.moment_kind(person) {
            // The first trade is no surprise, and the only kind without a place here.
            if let Some(count) = year.as_mut().and_then(|year| year.get_mut(kind as usize)) {
                *count += 1;
            }
            stakes.extend(world.moment_stakes(person).map(|coins| (kind, coins)));
            world.answer(person, None).expect("it waits");
        }
        if world.year_due(person) {
            if let Some(year) = year.replace([0; KINDS]) {
                asked.years.push(year);
                asked.stakes.append(&mut stakes);
            }
            stakes.clear();
            if world.person(person).age(world.month()) >= GROWN_UNTIL {
                break;
            }
            world.begin_year(person).expect("it is due");
        }
        world.advance_day();
    }
    asked
}

/// The value below which `percent` of these sorted ones are.
fn at<T: Copy + Default>(sorted: &[T], percent: usize) -> T {
    let last = sorted.len().saturating_sub(1);
    sorted
        .get(last * percent / 100)
        .copied()
        .unwrap_or_default()
}

/// `part` of `all` in tenths of a percent, written as a percentage.
fn share(part: u64, all: u64) -> String {
    let tenths = (part * 1_000 + all / 2) / all.max(1);
    format!("{},{} %", tenths / 10, tenths % 10)
}

/// `total` over `of`, to the hundredth.
fn mean(total: u64, of: u64) -> String {
    let hundredths = (total * 100 + of / 2) / of.max(1);
    format!("{},{:02}", hundredths / 100, hundredths % 100)
}

/// The tables of these islands.
pub fn table(islands: &[Island]) -> String {
    let lives: Vec<&Asked> = islands.iter().flat_map(|island| &island.lives).collect();
    let years: Vec<&[u32; KINDS]> = lives.iter().flat_map(|life| &life.years).collect();
    let mut out = format!(
        "{} islas · {} vidas · {} años enteros de {START_AGE} a {GROWN_UNTIL}\n",
        islands.len(),
        lives.len(),
        years.len()
    );
    out += &a_year("Al año, todas", &years, 0);
    out += &a_year("Al año, las cinco nuevas", &years, NEW);
    out += &a_life(&lives);
    out += &by_kind(&lives, &years);
    out += &amounts(&lives);
    out += &answers(islands);
    out
}

/// How many a year, counting the kinds from `first` on.
fn a_year(title: &str, years: &[&[u32; KINDS]], first: usize) -> String {
    let mut counts: Vec<u32> = years.iter().map(|y| y[first..].iter().sum()).collect();
    counts.sort_unstable();
    let total: u64 = counts.iter().copied().map(u64::from).sum();
    let all = counts.len() as u64;
    let with = |n: fn(u32) -> bool| counts.iter().filter(|&&count| n(count)).count() as u64;
    format!(
        "{title}: mediana {}, cuartiles {} y {}, media {}, la que más {} · ninguna {}, una {}, dos {}, más {}\n",
        at(&counts, 50),
        at(&counts, 25),
        at(&counts, 75),
        mean(total, all),
        at(&counts, 100),
        share(with(|n| n == 0), all),
        share(with(|n| n == 1), all),
        share(with(|n| n == 2), all),
        share(with(|n| n > 2), all),
    )
}

/// How many a year each life gets, of those with five whole years or more.
fn a_life(lives: &[&Asked]) -> String {
    let long = lives.iter().filter(|life| life.years.len() >= 5);
    let mut rates: Vec<u64> = long
        .map(|life| {
            let all: u32 = life.years.iter().flatten().sum();
            u64::from(all) * 100 / life.years.len() as u64
        })
        .collect();
    rates.sort_unstable();
    let one = rates.iter().filter(|&&rate| rate >= 100).count() as u64;
    let told = |percent| mean(at(&rates, percent), 100);
    format!(
        "Por vida ({} de 5 años o más): mediana {} al año, cuartiles {} y {}; llegan a una al año {}\n",
        rates.len(),
        told(50),
        told(25),
        told(75),
        share(one, rates.len() as u64)
    )
}

fn by_kind(lives: &[&Asked], years: &[&[u32; KINDS]]) -> String {
    let all: u64 = years
        .iter()
        .copied()
        .flatten()
        .copied()
        .map(u64::from)
        .sum();
    let mut out = format!(
        "{:<12}{:>10}{:>11}{:>11}{:>12}{:>17}\n",
        "Clase", "preguntas", "de todas", "por vida", "al año", "vidas con alguna"
    );
    for (kind, name) in KIND_NAMES.iter().enumerate() {
        let total: u64 = years.iter().map(|year| u64::from(year[kind])).sum();
        let met = lives
            .iter()
            .filter(|life| life.years.iter().any(|year| year[kind] > 0));
        out += &format!(
            "{name:<12}{total:>10}{:>11}{:>11}{:>12}{:>17}\n",
            share(total, all),
            mean(total, lives.len() as u64),
            mean(total, years.len() as u64),
            share(met.count() as u64, lives.len() as u64)
        );
    }
    out
}

/// The coins at stake: how many, how many days of the home's bread, and what part of what it holds.
fn amounts(lives: &[&Asked]) -> String {
    const PERCENTS: [usize; 5] = [10, 25, 50, 75, 90];
    let mut out = format!("{:<12}{:>10}", "En juego", "tarjetas");
    for percent in PERCENTS {
        out += &format!("{:>24}", format!("p{percent}"));
    }
    out.push('\n');
    for kind in [MomentKind::Accusation, MomentKind::Levy, MomentKind::Plea] {
        let of: Vec<Stakes> = lives
            .iter()
            .flat_map(|life| &life.stakes)
            .filter(|(about, _)| *about == kind)
            .map(|(_, stakes)| *stakes)
            .collect();
        let sorted = |value: fn(&Stakes) -> u64| {
            let mut values: Vec<u64> = of.iter().map(value).collect();
            values.sort_unstable();
            values
        };
        let coins = sorted(|s| s.coins);
        let days = sorted(|s| s.coins * 100 / s.bread.max(1));
        let part = sorted(|s| s.coins * 1_000 / s.means.max(1));
        out += &format!("{:<12}{:>10}", KIND_NAMES[kind as usize], of.len());
        for percent in PERCENTS {
            let text = format!(
                "{} · {} d · {} ‰",
                at(&coins, percent),
                mean(at(&days, percent), 100),
                at(&part, percent)
            );
            out += &format!("{text:>24}");
        }
        out.push('\n');
    }
    out += "(monedas · días de pan de la casa · tanto por mil de lo que tiene)\n";
    out
}

/// What residents did with nobody followed.
fn answers(islands: &[Island]) -> String {
    let mut out = String::new();
    for (kind, options) in [
        (MomentKind::Accusation, &["calla", "lo niega", "paga"][..]),
        (MomentKind::Plea, &["da", "presta", "se niega"]),
    ] {
        let of = |option: usize| -> u64 {
            let each = islands
                .iter()
                .map(|island| island.residents[kind as usize][option]);
            each.map(u64::from).sum()
        };
        let all: u64 = (0..3).map(of).sum();
        let told: Vec<String> = options
            .iter()
            .enumerate()
            .map(|(option, name)| format!("{name} {}", share(of(option), all)))
            .collect();
        out += &format!(
            "Vecinos, {}: {} por isla · {}\n",
            KIND_NAMES[kind as usize],
            all / islands.len().max(1) as u64,
            told.join(", ")
        );
    }
    out
}
