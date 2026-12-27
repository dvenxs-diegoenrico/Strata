//! The same lives lived under simple plans, to see whether what the player picks each year matters
//! and whether one answer beats the rest (`strata-report --choices --live N`). Read-only from the
//! simulation's side: it plays as a player would, with the same orders.
use crate::campaign::{CampaignOptions, Difficulty};
use crate::demo_world::World;

const FOUNDERS: u32 = 1_100;
const START_AGE: u32 = 16;
/// What the chronicle calls a friendship: someone who thinks this well of the person.
const FRIEND: i8 = 50;

/// What a program picks at every birthday, in order, while the days last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    Study,
    Work,
    People,
    Balanced,
    Character,
}

impl Plan {
    pub const ALL: [Self; 5] = [
        Self::Study,
        Self::Work,
        Self::People,
        Self::Balanced,
        Self::Character,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Study => "Siempre estudiar",
            Self::Work => "Siempre trabajar",
            Self::People => "Siempre la gente",
            Self::Balanced => "Equilibrado",
            Self::Character => "Decide su carácter",
        }
    }

    /// Leanings by their place in `data/people/years.json`.
    fn picks(self) -> &'static [usize] {
        match self {
            Self::Study => &[2],
            Self::Work => &[0],
            Self::People => &[3],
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
    /// Average mood since sixteen, in percent.
    pub mood: u32,
    pub moments: u32,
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
        while world.moment(person).is_some() {
            lived.last.moments += 1;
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
        }
        world.advance_day();
    }
    count_friends(&world, person, &mut lived.last);
    lived.planned_weeks = world
        .campaign()
        .map_or(0, |campaign| campaign.choice_totals().planned_weeks);
    lived
}

/// Whoever is alive and thinks of the person as a friend.
fn count_friends(world: &World, person: usize, day: &mut Day) {
    let Some(campaign) = world.campaign() else {
        return;
    };
    let fond = |id: usize| {
        let life = campaign.life(id)?;
        let opinion = life.opinions.iter().find(|(peer, _)| *peer == person)?;
        (opinion.1 >= FRIEND).then_some(())
    };
    day.friends = world
        .people()
        .filter(|&(id, other)| other.died.is_none() && fond(id).is_some())
        .count();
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
/// five of each person reached, since a long life has more of everything.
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
    for (index, plan) in Plan::ALL.into_iter().enumerate() {
        let of = lives.iter().skip(index).step_by(plans);
        let planned: u32 = of.map(|life| life.planned_weeks).sum();
        out += &format!("{}: {planned} semanas planeadas\n", plan.name());
    }
    out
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
