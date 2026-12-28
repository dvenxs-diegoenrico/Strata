//! What an island's people are like and what they feel (`strata-report --psyche`): each town's
//! character and strongest feelings, the crises there have been, and the page of the five who have
//! changed the most (`Campaign::mind_lines`). Read-only.
use crate::campaign::{rank_title, Crisis, Disposition, EventKind, Feeling};
use crate::demo_world::{World, TOWN_NAMES};

const ADULT: u32 = 18;
/// How many people are shown in full.
const SHOWN: usize = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TownMinds {
    pub living: usize,
    /// Mean of the living, by `Disposition`.
    pub character: [u32; 12],
    pub adults: usize,
    /// Adults who feel each feeling more than any other, by `Feeling`; whoever feels nothing is in
    /// none.
    pub strongest: [usize; 10],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Minds {
    pub towns: Vec<TownMinds>,
    /// All there have been, by `Crisis`.
    pub crises: [usize; Crisis::ALL.len()],
    /// The living adults the chronicle speaks of the most for what goes on inside them.
    pub shown: Vec<usize>,
}

/// `None` without the layer.
pub fn summary(world: &World) -> Option<Minds> {
    let campaign = world.campaign().filter(|all| all.psyche_enabled())?;
    let month = world.month();
    let towns = (0..world.town_count()).map(|town| {
        let (mut sums, mut strongest) = ([0; 12], [0; 10]);
        let (mut living, mut adults) = (0, 0);
        for id in world.residents(town) {
            let Some(mind) = campaign.mind(id) else {
                continue;
            };
            living += 1;
            for (sum, level) in sums.iter_mut().zip(mind.character) {
                *sum += u32::from(level);
            }
            if world.person(id).age(month) < ADULT {
                continue;
            }
            adults += 1;
            let most = mind.feelings.into_iter().max().unwrap_or(0);
            let first = mind.feelings.iter().position(|&level| level == most);
            if let Some(feeling) = first.filter(|_| most > 0) {
                strongest[feeling] += 1;
            }
        }
        TownMinds {
            living,
            character: sums.map(|sum| sum / living.max(1) as u32),
            adults,
            strongest,
        }
    });
    let mut crises = [0; Crisis::ALL.len()];
    let mut told = vec![0_usize; world.people().len()];
    let inner = campaign
        .events()
        .filter(|event| event.kind == EventKind::Feeling);
    for event in inner {
        if let Some(crisis) = campaign.crisis_told(world, event.id) {
            crises[crisis as usize] += 1;
        }
        told[event.actors[0]] += 1;
    }
    let grown = |id: &usize| world.alive(*id) && world.person(*id).age(month) >= ADULT;
    let mut shown: Vec<usize> = (0..told.len()).filter(grown).collect();
    shown.sort_by_key(|&id| std::cmp::Reverse(told[id]));
    shown.truncate(SHOWN);
    Some(Minds {
        towns: towns.collect(),
        crises,
        shown,
    })
}

/// The summary as the report prints it.
pub fn told(world: &World) -> Option<String> {
    let (minds, campaign) = (summary(world)?, world.campaign()?);
    let mut out = String::from("Mentes · carácter medio de los vivos (128 es lo corriente) y sentimiento más fuerte de los adultos\n");
    for (town, minds) in minds.towns.iter().enumerate() {
        let character = Disposition::ALL.map(|side| {
            let mean = minds.character[side as usize];
            format!("{} {mean}", side.name())
        });
        let feelings = Feeling::ALL.into_iter().filter_map(|feeling| {
            let count = minds.strongest[feeling as usize];
            let share = count * 100 / minds.adults.max(1);
            (count > 0).then(|| format!("{} {share} %", feeling.name()))
        });
        out += &format!("{:>14} {}\n", TOWN_NAMES[town], character.join(" · "));
        let feelings: Vec<String> = feelings.collect();
        out += &format!("{:>14} {}\n", "", feelings.join(" · "));
    }
    let crises = Crisis::ALL.map(|crisis| {
        let count = minds.crises[crisis as usize];
        format!("{} {count}", crisis.name())
    });
    out += &format!("Crisis · {}\n", crises.join(" · "));
    out += "Las cinco personas cuyo carácter más ha dado que contar\n";
    for id in minds.shown {
        let person = world.person(id);
        let job = campaign.job(id).map_or(String::new(), |job| {
            let title = rank_title(usize::from(job.track), usize::from(job.rank));
            format!(" · {}", title.to_lowercase())
        });
        out += &format!(
            "  {} · {} años{job} · {}\n",
            person.name(id),
            person.age(world.month()),
            TOWN_NAMES[person.town]
        );
        for line in campaign.mind_lines(world, id)? {
            out += &format!("      {line}\n");
        }
    }
    Some(out)
}
