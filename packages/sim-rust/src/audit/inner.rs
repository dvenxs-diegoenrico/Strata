//! What people do with their weeks and what goes on inside them, over a whole run: how far adults
//! differ in what they give their time to, the friendships and enmities made and, with the `psyche`
//! layer, their feelings, their load and how their character moves. Read-only.
use crate::campaign::MADE_FRIENDS;
use crate::campaign::{Activity, Campaign, Crisis, Disposition, EventKind};
use crate::demo_world::World;
use serde::Serialize;

const ADULT: u32 = 18;
/// Someone counted for less than a year of weeks says little of how they live.
const WEEKS_TO_COUNT: u32 = 48;
/// What the limits of the layer are set for (`tests/psyche_century.rs`).
const GROWN_YEAR: u32 = 60;
/// The opinion at which the chronicle tells a friendship, and below zero an enmity.
const BOND: i8 = 50;

/// The share of an adult's weeks an activity takes, in permille: the mean over adults and how far
/// they are from it (the standard deviation).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Share {
    pub mean: u32,
    pub spread: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Inner {
    /// By `Activity`.
    pub weeks: [Share; Activity::ALL.len()],
    /// Those the chronicle tells.
    pub friendships: u32,
    pub rivalries: u32,
    /// Those there are at the end, told or not: how many of the living each of the living thinks
    /// that well or that ill of, summed.
    pub friends: u32,
    pub foes: u32,
    /// Adults alive at each year's end, summed.
    pub adult_years: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minds: Option<Minds>,
}

/// With the `psyche` layer.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Minds {
    /// Of `adult_years`, those with each feeling the strongest, by `Feeling`: up to year 60, and
    /// all.
    pub strongest: [[u32; 10]; 2],
    /// By `Disposition`, how far from birth the most fallen and the most risen of all who had lived
    /// by year 60, and by the end.
    pub moved: [[[i16; 2]; 12]; 2],
    /// Mean character of the adults alive at the end, in tenths.
    pub character: [u32; 12],
    /// Devotion and doubt of the living, on the first day and the last: the mean in tenths, and the
    /// permille at 0 and at 255.
    pub faith: [[[u32; 3]; 2]; 2],
    /// By `Crisis`, and how old each was, rising.
    pub crises: [u32; Crisis::ALL.len()],
    pub crisis_ages: Vec<u32>,
    /// Weeks lived by adults, and those spent coping with a load.
    pub adult_weeks: u32,
    pub coping_weeks: u32,
}

/// Built day by day while a seed runs.
pub(super) struct Watch {
    /// By person, the weeks they have given to each activity as adults.
    weeks: Vec<[u32; Activity::ALL.len()]>,
    adult_years: u32,
    minds: Option<Minds>,
}

fn adults(world: &World) -> impl Iterator<Item = usize> + '_ {
    let month = world.month();
    let of = move |&(id, _): &(usize, _)| world.alive(id) && world.person(id).age(month) >= ADULT;
    world.people().filter(of).map(|(id, _)| id)
}

impl Watch {
    pub(super) fn new(world: &World) -> Self {
        let minds = world.campaign().filter(|all| all.psyche_enabled());
        Self {
            weeks: Vec::new(),
            adult_years: 0,
            minds: minds.map(|campaign| Minds {
                faith: [faith(world, campaign), Default::default()],
                ..Minds::default()
            }),
        }
    }

    /// The end of a week: what each adult has been doing since their own day.
    pub(super) fn week(&mut self, world: &World) {
        let Some(campaign) = world.campaign() else {
            return;
        };
        self.weeks
            .resize_with(world.people().len(), Default::default);
        for id in adults(world) {
            let Some(life) = campaign.life(id) else {
                continue;
            };
            self.weeks[id][life.activity as usize] += 1;
            if let Some((minds, mind)) = self.minds.as_mut().zip(campaign.mind(id)) {
                minds.adult_weeks += 1;
                minds.coping_weeks += u32::from(mind.coping.is_some());
            }
        }
    }

    pub(super) fn year(&mut self, world: &World, year: u32) {
        self.adult_years += adults(world).count() as u32;
        let Some((minds, campaign)) = self.minds.as_mut().zip(world.campaign()) else {
            return;
        };
        for mind in adults(world).filter_map(|id| campaign.mind(id)) {
            let most = mind.feelings.into_iter().max().unwrap_or(0);
            let first = mind.feelings.iter().position(|&level| level == most);
            if let Some(feeling) = first.filter(|_| most > 0) {
                minds.strongest[0][feeling] += u32::from(year <= GROWN_YEAR);
                minds.strongest[1][feeling] += 1;
            }
        }
        if year == GROWN_YEAR {
            minds.moved[0] = moved(campaign);
        }
    }

    pub(super) fn finish(self, world: &World) -> Inner {
        let Some(campaign) = world.campaign() else {
            return Inner::default();
        };
        let bonds = |friends: bool| {
            let of = campaign.events().filter(|event| {
                event.kind == EventKind::Bond && event.text.contains(MADE_FRIENDS) == friends
            });
            of.count() as u32
        };
        Inner {
            weeks: shares(&self.weeks),
            friendships: bonds(true),
            rivalries: bonds(false),
            friends: held(world, campaign, |opinion| opinion >= BOND),
            foes: held(world, campaign, |opinion| opinion <= -BOND),
            adult_years: self.adult_years,
            minds: self.minds.map(|minds| at_the_end(minds, world, campaign)),
        }
    }
}

fn held(world: &World, campaign: &Campaign, counts: impl Fn(i8) -> bool) -> u32 {
    let living = world.people().filter(|&(id, _)| world.alive(id));
    let opinions = living.filter_map(|(id, _)| campaign.life(id));
    let of = opinions.flat_map(|life| &life.opinions);
    of.filter(|&&(peer, opinion)| world.alive(peer) && counts(opinion))
        .count() as u32
}

fn at_the_end(mut minds: Minds, world: &World, campaign: &Campaign) -> Minds {
    minds.moved[1] = moved(campaign);
    minds.faith[1] = faith(world, campaign);
    let grown: Vec<_> = adults(world).filter_map(|id| campaign.mind(id)).collect();
    minds.character = std::array::from_fn(|side| {
        let sum: u32 = grown.iter().map(|m| u32::from(m.character[side])).sum();
        sum * 10 / grown.len().max(1) as u32
    });
    for event in campaign.events() {
        if let Some(crisis) = campaign.crisis_told(world, event.id) {
            minds.crises[crisis as usize] += 1;
            let month = event.day / super::DAYS_PER_MONTH;
            let born = world.person(event.actors[0]).born;
            minds.crisis_ages.push((month as i32 - born) as u32 / 12);
        }
    }
    minds.crisis_ages.sort_unstable();
    minds
}

/// How far from birth the most fallen and the most risen of everyone who ever lived.
fn moved(campaign: &Campaign) -> [[i16; 2]; 12] {
    Disposition::ALL.map(|side| {
        let of = (0..).map_while(|id| campaign.mind(id)).map(|mind| {
            i16::from(mind.character[side as usize]) - i16::from(mind.born[side as usize])
        });
        of.fold([0, 0], |[least, most], by| [least.min(by), most.max(by)])
    })
}

fn faith(world: &World, campaign: &Campaign) -> [[u32; 3]; 2] {
    [Disposition::Devotion, Disposition::Doubt].map(|side| {
        let living = world.people().filter(|&(id, _)| world.alive(id));
        let levels: Vec<u32> = living
            .filter_map(|(id, _)| campaign.mind(id))
            .map(|mind| mind.character[side as usize].into())
            .collect();
        let count = levels.len().max(1) as u32;
        let at = |end: u32| levels.iter().filter(|&&level| level == end).count() as u32;
        let mean = levels.iter().sum::<u32>() * 10 / count;
        [mean, at(0) * 1_000 / count, at(255) * 1_000 / count]
    })
}

fn shares(weeks: &[[u32; Activity::ALL.len()]]) -> [Share; Activity::ALL.len()] {
    let lived = weeks.iter().filter_map(|weeks| {
        let all: u32 = weeks.iter().sum();
        (all >= WEEKS_TO_COUNT).then(|| weeks.map(|of| f64::from(of) * 1_000.0 / f64::from(all)))
    });
    let lived: Vec<[f64; Activity::ALL.len()]> = lived.collect();
    let count = lived.len().max(1) as f64;
    std::array::from_fn(|i| {
        let mean = lived.iter().map(|shares| shares[i]).sum::<f64>() / count;
        let apart = lived
            .iter()
            .map(|shares| (shares[i] - mean) * (shares[i] - mean));
        Share {
            mean: (mean + 0.5) as u32,
            spread: ((apart.sum::<f64>() / count).sqrt() + 0.5) as u32,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn the_spread_is_how_far_people_are_from_the_mean() {
        let of = |work: u32, rest: u32| {
            let mut weeks = [0; Activity::ALL.len()];
            weeks[Activity::Work as usize] = work;
            weeks[Activity::Rest as usize] = rest;
            weeks
        };
        // Six tenths and eight tenths of their weeks at work; the third lived too few to count.
        let shares = shares(&[of(60, 40), of(80, 20), of(10, 0)]);
        let work = shares[Activity::Work as usize];
        assert_eq!((work.mean, work.spread), (700, 100));
        assert_eq!(shares[Activity::Pray as usize], Share::default());
    }

    /// Watching adds nothing up twice, and tells minds only where there are any.
    #[test]
    fn an_audit_counts_the_weeks_and_the_minds_of_a_run() {
        for psyche in [false, true] {
            let options = CampaignOptions {
                psyche,
                ..CampaignOptions::GAME
            };
            let map = super::super::AuditMap::Game;
            let audit = super::super::run_seed_on(3, 12, Difficulty::Gentle, options, 0, map).inner;
            let total: u32 = audit.weeks.iter().map(|share| share.mean).sum();
            assert!((990..=1_010).contains(&total), "{total}");
            assert!(audit.friendships > 0 && audit.friends > 0);
            assert_eq!(audit.minds.is_some(), psyche);
            let Some(minds) = audit.minds else { continue };
            // Most weeks of the year are counted for whoever ends it as an adult.
            assert!(minds.adult_weeks > audit.adult_years * 40);
            assert!(minds.coping_weeks <= minds.adult_weeks);
            let strongest: u32 = minds.strongest[1].iter().sum();
            assert!(strongest > 0 && strongest <= audit.adult_years);
            assert_eq!(minds.strongest[0], minds.strongest[1], "before year 60");
            assert_eq!(
                minds.crises.iter().sum::<u32>() as usize,
                minds.crisis_ages.len()
            );
            assert!(minds.moved[1]
                .iter()
                .all(|[least, most]| *least <= 0 && *most >= 0));
        }
    }
}
