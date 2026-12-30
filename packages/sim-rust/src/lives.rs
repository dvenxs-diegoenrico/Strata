//! The same lives lived under simple plans, to see whether what the player picks each year matters
//! and whether one answer beats the rest (`strata-report --choices --live N`). Read-only from the
//! simulation's side: it plays as a player would, with the same orders.
use crate::campaign::{CampaignOptions, Difficulty, MomentKind};
use crate::demo_world::World;

pub mod rates;

const FOUNDERS: u32 = 1_100;
const START_AGE: u32 = 16;
/// What the chronicle calls a friendship: someone who thinks this well of the person.
const FRIEND: i8 = 50;
/// Friendships are averaged over the birthdays of a life's first thirty years here.
const FRIEND_YEARS: usize = 30;
/// Moments a year are counted up to this age.
const GROWN_UNTIL: u32 = 60;
const KINDS: usize = MomentKind::ALL.len();
/// The kinds of moment in the order of [`MomentKind::ALL`].
const KIND_NAMES: [&str; KINDS] = [
    "tentación",
    "boda",
    "ascenso",
    "acusación",
    "gravamen",
    "vecino",
    "marcharse",
    "alzamiento",
    "visita",
    "trato",
    "alquiler",
    "taller",
    "costumbre",
];

/// What a program picks at every birthday, in order, while the days last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Study,
    Work,
    People,
    /// The same, and always to the same three (option `ties`).
    Three,
    Balanced,
    Character,
}

impl Plan {
    pub const ALL: [Self; 6] = [
        Self::Study,
        Self::Work,
        Self::People,
        Self::Three,
        Self::Balanced,
        Self::Character,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Study => "Siempre estudiar",
            Self::Work => "Siempre trabajar",
            Self::People => "Siempre la gente",
            Self::Three => "Siempre los tres",
            Self::Balanced => "Equilibrado",
            Self::Character => "Decide su carácter",
        }
    }

    /// Leanings by their place in `data/people/years.json`.
    fn picks(self) -> &'static [usize] {
        match self {
            Self::Study => &[2],
            Self::Work => &[0],
            Self::People | Self::Three => &[3],
            Self::Balanced => &[2, 3, 6],
            Self::Character => &[],
        }
    }
}

/// How a life went: at its death, or where the measure stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lived {
    pub person: usize,
    pub plan: Plan,
    pub died: bool,
    pub last: Day,
    /// The same at every birthday from the sixteenth, to compare lives at the same age.
    pub birthdays: Vec<Day>,
    pub planned_weeks: u32,
}

/// What a life has come to on a day. Rank and skill are the best so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Day {
    pub age: u32,
    pub coins: u64,
    pub rank: u8,
    pub skill: u16,
    pub children: usize,
    pub friends: usize,
    pub rivals: usize,
    /// Average mood since sixteen, in percent.
    pub mood: u32,
    pub moments: u32,
    /// The same by `MomentKind`.
    pub kinds: [u32; KINDS],
    pub lost_weeks: u32,
}

/// Lives `count` people from the day they turn sixteen, for up to `years` years of the island,
/// once per plan. Those of one person come together, in the order of [`Plan::ALL`].
pub fn measure(seed: u32, count: usize, years: u32, options: CampaignOptions) -> Vec<Lived> {
    let world = World::new_seeded_campaign(seed, FOUNDERS, Difficulty::Gentle, options);
    let young: Vec<usize> = world
        .people()
        .filter(|(_, person)| person.age(0) == START_AGE - 1)
        .map(|(id, _)| id)
        .collect();
    let count = count.min(young.len());
    // Spread over the island: ids run town by town.
    (0..count)
        .map(|n| young[n * young.len() / count])
        .flat_map(|person| Plan::ALL.map(|plan| live(seed, person, plan, years, options)))
        .collect()
}

fn live(seed: u32, person: usize, plan: Plan, years: u32, options: CampaignOptions) -> Lived {
    let mut world = World::new_seeded_campaign(seed, FOUNDERS, Difficulty::Gentle, options);
    let mut lived = Lived {
        person,
        plan,
        died: false,
        last: Day::default(),
        birthdays: Vec::new(),
        planned_weeks: 0,
    };
    let (mut days, mut mood) = (0_u64, 0_u64);
    while !world.finished() && world.month() < years * 12 {
        if world.person(person).died.is_some() {
            lived.died = true;
            break;
        }
        if world.person(person).age(world.month()) < START_AGE {
            world.advance_day();
            continue;
        }
        if days == 0 {
            world.follow(person).expect("alive");
        }
        while let Some(kind) = world.moment_kind(person) {
            lived.last.moments += 1;
            lived.last.kinds[kind as usize] += 1;
            world.answer(person, None).expect("it waits");
        }
        days += 1;
        mood += note(&world, person, &mut lived.last);
        lived.last.mood = (mood * 100 / 255 / days) as u32;
        if world.year_due(person) {
            count_friends(&world, person, &mut lived.last);
            lived.birthdays.push(lived.last);
            for &leaning in plan.picks() {
                // What does not fit or cannot be done is left out, as a player would have to.
                let _ = world.lean(person, leaning, true);
            }
            world.begin_year(person).expect("it is due");
            if plan == Plan::Three {
                see_three(&mut world, person);
            }
        }
        world.advance_day();
    }
    count_friends(&world, person, &mut lived.last);
    lived.planned_weeks = world
        .campaign()
        .map_or(0, |campaign| campaign.choice_totals().planned_weeks);
    lived
}

/// Keeps three people of other homes and families on the list of whom the person sees often: those
/// who matter most to them when there is a place.
fn see_three(world: &mut World, person: usize) {
    for one in world.people_known(person) {
        if ["amistad", "vecino", "vecina"].contains(&one.bond) && !one.picked {
            // Refused once there are three.
            let _ = world.see(person, one.id, true);
        }
    }
}

/// Whoever is alive and thinks of the person as a friend, or as a rival.
fn count_friends(world: &World, person: usize, day: &mut Day) {
    let Some(campaign) = world.campaign() else {
        return;
    };
    let thinks = |id: usize| {
        let life = campaign.life(id)?;
        let opinion = life.opinions.iter().find(|(peer, _)| *peer == person)?;
        Some(opinion.1)
    };
    let alive = world.people().filter(|(_, other)| other.died.is_none());
    let opinions: Vec<i8> = alive.filter_map(|(id, _)| thinks(id)).collect();
    let count = |of: fn(i8) -> bool| opinions.iter().filter(|&&opinion| of(opinion)).count();
    day.friends = count(|opinion| opinion >= FRIEND);
    day.rivals = count(|opinion| opinion <= -FRIEND);
}

/// Writes down what the life has today and returns its mood.
fn note(world: &World, person: usize, day: &mut Day) -> u64 {
    let Some(campaign) = world.campaign() else {
        return 0;
    };
    let Some(life) = campaign.life(person) else {
        return 0;
    };
    day.age = world.person(person).age(world.month());
    day.coins = campaign
        .household(life.household)
        .map_or(0, |home| home.coins);
    if let Some(job) = campaign.job(person) {
        day.rank = day.rank.max(job.rank);
        day.skill = day.skill.max(job.skill);
    }
    day.children = life.children.len();
    day.lost_weeks = campaign.choice_totals().lost_weeks;
    u64::from(life.mood)
}

/// The tables `strata-report --live` prints: averages per plan, and in how many of the lives each
/// plan did better than all the others. First as the lives ended, then at the oldest age that all
/// lives of each person reached, since a long life has more of everything.
pub fn table(lives: &[Lived]) -> String {
    let plans = Plan::ALL.len();
    let ends: Vec<Day> = lives.iter().map(|life| life.last).collect();
    let same: Vec<Day> = lives
        .chunks(plans)
        .flat_map(|life| {
            let shared = life.iter().map(|one| one.birthdays.len()).min();
            let at = shared.unwrap_or(0).saturating_sub(1);
            life.iter()
                .map(move |one| one.birthdays.get(at).copied().unwrap_or(one.last))
        })
        .collect();
    let mut out = format!("{} vidas\n", lives.len() / plans);
    out += &averages("Al final", &ends);
    out += &averages("A la misma edad", &same);
    out += &moments(lives, &ends);
    for (index, plan) in Plan::ALL.into_iter().enumerate() {
        let of = lives.iter().skip(index).step_by(plans);
        let planned: u32 = of.clone().map(|life| life.planned_weeks).sum();
        let years = of.flat_map(|life| life.birthdays.iter().take(FRIEND_YEARS));
        let (count, friends, rivals) = years.fold((0, 0, 0), |(n, friends, rivals), day| {
            (n + 1, friends + day.friends, rivals + day.rivals)
        });
        let [mean, rivals] = [friends, rivals].map(|sum| sum * 100 / count.max(1));
        out += &format!(
            "{}: {planned} semanas planeadas, {}.{:02} amistades y {}.{:02} rivales cada cumpleaños\n",
            plan.name(),
            mean / 100,
            mean % 100,
            rivals / 100,
            rivals % 100
        );
    }
    out
}

/// What the lives were asked about: how many of each kind in a life and what part of them all, and
/// how many in a year of a grown-up.
fn moments(lives: &[Lived], ends: &[Day]) -> String {
    let plans = Plan::ALL.len();
    let people = (ends.len() / plans).max(1) as u64;
    let mut out = format!("{:<20}", "Momentos por vida");
    for name in KIND_NAMES {
        out += &format!("{name:>14}");
    }
    out.push('\n');
    for (index, plan) in Plan::ALL.into_iter().enumerate() {
        out += &format!("{:<20}", plan.name());
        let of = || ends.iter().skip(index).step_by(plans);
        let all: u64 = of().map(|day| u64::from(day.moments)).sum();
        for kind in 0..KINDS {
            let total: u64 = of().map(|day| u64::from(day.kinds[kind])).sum();
            let tenths = total * 10 / people;
            let share = total * 100 / all.max(1);
            let text = format!("{}.{} ({share} %)", tenths / 10, tenths % 10);
            out += &format!("{text:>14}");
        }
        out.push('\n');
    }
    let mut years: Vec<u32> = lives.iter().flat_map(moments_a_year).collect();
    years.sort_unstable();
    let at = |percent: usize| {
        let last = years.len().saturating_sub(1);
        years.get(last * percent / 100).copied().unwrap_or(0)
    };
    out += &format!(
        "Momentos al año hasta los {GROWN_UNTIL}: mediana {}, la mitad de los años de {} a {}, el que más {} ({} años)\n",
        at(50),
        at(25),
        at(75),
        at(100),
        years.len()
    );
    out
}

/// The moments between each two birthdays of a grown-up.
fn moments_a_year(life: &Lived) -> impl Iterator<Item = u32> + '_ {
    let years = life.birthdays.windows(2);
    years
        .filter(|year| year[1].age <= GROWN_UNTIL)
        .map(|year| year[1].moments - year[0].moments)
}

fn averages(title: &str, days: &[Day]) -> String {
    type Column = (&'static str, fn(&Day) -> u64);
    const COLUMNS: [Column; 9] = [
        ("edad", |d| u64::from(d.age)),
        ("monedas", |d| d.coins),
        ("rango", |d| u64::from(d.rank)),
        ("habilidad", |d| u64::from(d.skill)),
        ("hijos", |d| d.children as u64),
        ("amistades", |d| d.friends as u64),
        ("ánimo %", |d| u64::from(d.mood)),
        ("momentos", |d| u64::from(d.moments)),
        ("sem. perdidas", |d| u64::from(d.lost_weeks)),
    ];
    let plans = Plan::ALL.len();
    let people = (days.len() / plans).max(1) as u64;
    let mut out = format!("{title:<20}");
    for (name, _) in COLUMNS {
        out += &format!("{name:>14}");
    }
    out.push('\n');
    for (index, plan) in Plan::ALL.into_iter().enumerate() {
        out += &format!("{:<20}", plan.name());
        for (_, value) in COLUMNS {
            let total: u64 = days.iter().skip(index).step_by(plans).map(value).sum();
            let best = days
                .chunks(plans)
                .filter(|life| {
                    let mine = value(&life[index]);
                    (0..plans).all(|other| other == index || value(&life[other]) < mine)
                })
                .count();
            let tenths = total * 10 / people;
            let text = format!("{}.{} ({best})", tenths / 10, tenths % 10);
            out += &format!("{text:>14}");
        }
        out.push('\n');
    }
    out
}
