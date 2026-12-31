//! Why a child takes something, and the theft itself. Each child has one throw on their weekly
//! day, whatever the reason; the reason says how likely it is and goes into what is told.
use super::rules::{minors, CHANCE_OF};
use super::*;
use std::cmp::Reverse;

/// Where boldness stands among the traits.
const BOLDNESS: usize = 0;

/// Why a child steals, from the strongest reason to the weakest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    Hunger,
    /// To feed this small one of their home.
    Sibling(usize),
    /// This person of their home was sentenced for theft.
    Example(usize),
    /// Anger or grief (with the inner life on).
    Upset,
    /// This bold friend dared them.
    Dare(usize),
    /// They wanted it.
    Wanting,
}

impl Reason {
    /// Its place in the data and in [`MinorTotals::by_reason`].
    pub fn place(self) -> usize {
        match self {
            Self::Hunger => 0,
            Self::Sibling(_) => 1,
            Self::Example(_) => 2,
            Self::Upset => 3,
            Self::Dare(_) => 4,
            Self::Wanting => 5,
        }
    }

    /// Whether hunger led to it, theirs or a small one's.
    pub fn is_need(self) -> bool {
        matches!(self, Self::Hunger | Self::Sibling(_))
    }

    /// Whom it was about: the small one, whoever was the example, or who dared them.
    pub fn whose(self) -> Option<usize> {
        match self {
            Self::Sibling(id) | Self::Example(id) | Self::Dare(id) => Some(id),
            Self::Hunger | Self::Upset | Self::Wanting => None,
        }
    }
}

/// What children took and what came of it, over the whole game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MinorTotals {
    pub thefts: u32,
    /// In the order of [`Reason`].
    pub by_reason: [u32; 6],
    /// Thefts the guards saw, which took nothing.
    pub seen: u32,
    /// Warnings, those given before the whole town as well.
    pub warnings: u32,
    pub halves: u32,
    /// Weeks worked for whom they went to rob.
    pub work_weeks: u32,
}

/// Whether they are too angry or too sad to mind what they do.
pub(super) fn is_upset(mind: &Mind) -> bool {
    [psyche::Feeling::Anger, psyche::Feeling::Grief]
        .iter()
        .any(|&feeling| mind.feelings[feeling as usize] >= minors().upset_from)
}

impl Campaign {
    pub fn minor_totals(&self) -> MinorTotals {
        self.minors.totals
    }

    /// Why this child would steal now: the strongest reason there is, which is at least wanting
    /// it. `None` for whoever is too small, or old enough to steal as adults do. No dice.
    pub fn reason_to_steal(&self, world: &World, child: usize) -> Option<Reason> {
        let rule = minors();
        let person = world.people.get(child)?;
        let month = self.day / DAYS_PER_MONTH;
        let age = person.age(month);
        if person.died.is_some() || !(rule.from_age..rule.adult_theft_age).contains(&age) {
            return None;
        }
        let life = &self.lives[child];
        if life.hunger >= rule.hunger_from {
            return Some(Reason::Hunger);
        }
        let members = || self.homes[life.household].members.iter().copied();
        let small = members()
            .filter(|&id| {
                world.people[id].age(month) < rule.sibling_under_age
                    && self.lives[id].hunger >= rule.hunger_from
            })
            .max_by_key(|&id| (self.lives[id].hunger, Reverse(id)));
        if let Some(small) = small {
            return Some(Reason::Sibling(small));
        }
        let example = members()
            .filter(|&id| id != child)
            .filter_map(|id| Some((self.late_sentence(id)?, id)))
            .max();
        if let Some((_, example)) = example {
            return Some(Reason::Example(example));
        }
        if self.mind(child).is_some_and(is_upset) {
            return Some(Reason::Upset);
        }
        let dares = |peer: usize| {
            let other = &world.people[peer];
            other.died.is_none()
                && other.town == person.town
                && other.age(month) >= rule.from_age
                && other.age(month).abs_diff(age) <= rule.dare_ages_apart
                && self.lives[peer].traits[BOLDNESS] >= rule.dare_trait
        };
        let friend = (life.opinions.iter())
            .filter(|&&(peer, opinion)| opinion >= rule.dare_opinion && dares(peer))
            .max_by_key(|&&(peer, opinion)| (opinion, Reverse(peer)));
        Some(friend.map_or(Reason::Wanting, |&(peer, _)| Reason::Dare(peer)))
    }

    /// The last sentence of someone for a theft of theirs, while it is still an example at home. One
    /// who was pardoned is an example too: what counts at home is that they were caught.
    fn late_sentence(&self, person: usize) -> Option<usize> {
        let lasts = minors().example_weeks * DAYS_PER_WEEK;
        (self.lives[person].history.iter().rev())
            .map(|&event| &self.events[event])
            .take_while(|event| event.day + lasts >= self.day)
            .find(|event| self.is_sentence(event) && event.actors.first() == Some(&person))
            .map(|event| event.id)
    }

    /// The hunger they are going through, if it was told lately: the last one told stays noted
    /// long after they ate again, and an old one did not lead to this.
    fn late_hunger(&self, person: usize) -> Option<usize> {
        let lasts = minors().hunger_told_days;
        self.present_hunger(person)
            .filter(|&event| self.events[event].day + lasts >= self.day)
    }

    /// Children on their weekly day, after the adults: some take something small.
    pub(in super::super) fn weekly_young_thefts(&mut self, world: &mut World) -> Vec<Offence> {
        let mut offences = Vec::new();
        if !self.minors.on {
            return offences;
        }
        let rule = minors();
        let month = self.day / DAYS_PER_MONTH;
        let weekday = self.day % DAYS_PER_WEEK;
        let children: Vec<usize> = (world.living.iter().copied())
            .filter(|&id| {
                self.lives[id].offset == weekday
                    && (rule.from_age..rule.adult_theft_age).contains(&world.people[id].age(month))
            })
            .collect();
        let likeliest = self.minors.chances.into_iter().max().unwrap_or(0);
        for child in children {
            let rng = world.rng.stream("campaign.minors").expect("minors stream");
            let dice = roll(rng, u64::from(CHANCE_OF));
            // Above every chance there is, the reason makes no difference.
            if dice >= likeliest {
                continue;
            }
            let Some(reason) = self.reason_to_steal(world, child) else {
                continue;
            };
            let chance = u64::from(self.minors.chances[reason.place()]);
            let careless = 255 - justice::morals(&self.lives[child]);
            if u64::from(dice) * 255 >= chance * careless {
                continue;
            }
            let town = world.people[child].town;
            let pool: Vec<usize> = (self.active_homes.iter().copied())
                .filter(|&id| self.homes[id].town == town)
                .collect();
            let home = self.lives[child].household;
            let rng = world.rng.stream("campaign.minors").expect("minors stream");
            let Some(victim) = self.easy_home(&pool, home, rng) else {
                continue;
            };
            let noticed = u64::from(roll(rng, 1_000)) < self.watch[town];
            offences.extend(self.young_theft(world, child, victim, reason, noticed));
        }
        offences
    }

    /// The theft itself, told with the child's age and why.
    pub(super) fn young_theft(
        &mut self,
        world: &World,
        child: usize,
        victim: usize,
        reason: Reason,
        noticed: bool,
    ) -> Option<Offence> {
        let name = |id: usize| world.people[id].name(id);
        let (cause, why) = match reason {
            Reason::Hunger => (self.late_hunger(child), " porque pasaba hambre".to_owned()),
            Reason::Sibling(small) => (
                self.late_hunger(small),
                format!(" para dar de comer a {}", name(small)),
            ),
            Reason::Example(who) => (
                self.late_sentence(who),
                format!(", siguiendo el ejemplo de {}", name(who)),
            ),
            Reason::Upset => (None, " en un mal momento".to_owned()),
            Reason::Dare(friend) => (None, format!(" por un reto de {}", name(friend))),
            Reason::Wanting => (None, " porque se le antojó".to_owned()),
        };
        let age = world.people[child].age(self.day / DAYS_PER_MONTH);
        let offence = self.commit(
            world,
            justice::Attempt {
                thief: child,
                victim,
                noticed,
                cause,
                cap: minors().takes_at(age),
                who: format!("{}, de {age} años,", name(child)),
                why,
                reason: Some(reason),
            },
        )?;
        let totals = &mut self.minors.totals;
        totals.thefts += 1;
        totals.by_reason[reason.place()] += 1;
        totals.seen += u32::from(noticed);
        Some(offence)
    }
}
