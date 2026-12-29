//! The five surprises of childhood (`data/people/childhood_surprises.json`, option
//! `childhood_surprises`): a parent falls ill, the blame for what a sibling did, a dare, someone who
//! bullies them, and a friend whose family leaves. Each comes from something that happened that day
//! to any child; what they do about it is in `young/acts.rs`.
//!
//! They are gathered in the evening and only then lived, so that none hangs from how soon another
//! was answered. Dice come from their own stream, `campaign.young`: three throws for each thing that
//! happened, whoever it happened to.
use super::*;

mod acts;
mod data;
#[cfg(test)]
mod tests;
use self::data::{young, Chance};

/// The kinds, in the order in which their rest is kept.
const KINDS: [MomentKind; 5] = MomentKind::YOUNG;

/// What happened to a child.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Young {
    SickParent {
        parent: usize,
    },
    /// Who fought with whom, and the parent who thinks it was this child.
    Blamed {
        sibling: usize,
        mate: usize,
        parent: usize,
    },
    /// How many days they are hurt if they accept: decided already, and told to nobody.
    Dare {
        mate: usize,
        hurt: Option<u32>,
    },
    /// The same, if they face whoever bullies them.
    Bully {
        rival: usize,
        hurt: Option<u32>,
    },
    /// Who leaves this town, and where to.
    Goodbye {
        friend: usize,
        from: usize,
        to: usize,
    },
}

/// Printing a game does not tell how a dare would end.
impl std::fmt::Debug for Young {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Young")
            .field("kind", &self.kind())
            .field("other", &self.other())
            .finish_non_exhaustive()
    }
}

impl Young {
    pub(super) fn kind(&self) -> MomentKind {
        match self {
            Self::SickParent { .. } => MomentKind::SickParent,
            Self::Blamed { .. } => MomentKind::Blamed,
            Self::Dare { .. } => MomentKind::Dare,
            Self::Bully { .. } => MomentKind::Bully,
            Self::Goodbye { .. } => MomentKind::Goodbye,
        }
    }

    /// What its card says of it.
    pub(super) fn concern(&self) -> Concern {
        match *self {
            Self::SickParent { parent } => Concern::SickParent { parent },
            Self::Blamed {
                sibling, parent, ..
            } => Concern::Blamed { sibling, parent },
            Self::Dare { mate, .. } => Concern::Dare { mate },
            Self::Bully { rival, .. } => Concern::Bully { rival },
            Self::Goodbye { friend, to, .. } => Concern::Goodbye {
                friend,
                destination: to,
            },
        }
    }

    /// Who it is about.
    pub(super) fn other(&self) -> usize {
        match *self {
            Self::SickParent { parent } => parent,
            Self::Blamed { sibling, .. } => sibling,
            Self::Dare { mate, .. } => mate,
            Self::Bully { rival, .. } => rival,
            Self::Goodbye { friend, .. } => friend,
        }
    }
}

/// How often each happened to any child, by [`MomentKind::YOUNG`], and how many were hurt by it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct YoungTotals {
    pub came: [u32; 5],
    pub hurt: u32,
}

/// A home that left a town today.
#[derive(Clone, Debug)]
struct Left {
    members: Vec<usize>,
    from: usize,
    to: usize,
}

#[derive(Clone, Debug, Default)]
pub(super) struct YoungDays {
    on: bool,
    /// Those who played today, and whether it ended in a fight.
    played: Vec<(usize, usize, bool)>,
    left: Vec<Left>,
    /// The day each kind can come to a child again.
    rest: BTreeMap<(usize, u8), u32>,
    totals: YoungTotals,
}

impl Campaign {
    /// Switches the layer on; its data is checked here, before the first day.
    pub(in super::super) fn young_turn_on(&mut self) {
        young();
        self.moments.young.on = true;
    }

    /// Whether childhood brings its own surprises (`CampaignOptions::childhood_surprises`).
    pub fn childhood_surprises_enabled(&self) -> bool {
        self.moments.young.on
    }

    pub fn young_totals(&self) -> YoungTotals {
        self.moments.young.totals
    }

    /// Two children played today.
    pub(in super::super) fn young_played(&mut self, child: usize, mate: usize, fought: bool) {
        if self.moments.young.on {
            self.moments.young.played.push((child, mate, fought));
        }
    }

    /// A home left its town today.
    pub(in super::super) fn young_left(&mut self, members: &[usize], from: usize, to: usize) {
        if self.moments.young.on {
            let members = members.to_vec();
            self.moments.young.left.push(Left { members, from, to });
        }
    }

    /// The evening: what the day brought to children.
    pub(in super::super) fn young_evening(&mut self, world: &mut World) {
        if !self.moments.young.on {
            return;
        }
        let day = self.day;
        self.moments.young.rest.retain(|_, until| day < *until);
        let played = std::mem::take(&mut self.moments.young.played);
        let left = std::mem::take(&mut self.moments.young.left);
        let mut happened = Vec::new();
        self.sick_parents(world, &mut happened);
        for &(child, mate, fought) in &played {
            if fought {
                happened.extend(self.wrongly_blamed(world, child, mate));
                happened.extend(self.wrongly_blamed(world, mate, child));
            } else if self.is_young(world, child) && self.is_young(world, mate) {
                happened.push((child, Young::Dare { mate, hurt: None }));
            }
        }
        self.bullied(world, &mut happened);
        for home in &left {
            self.left_behind(world, home, &mut happened);
        }
        let mut moments = Vec::new();
        for (child, what) in happened {
            moments.extend(self.young_moment(world, child, what));
        }
        for moment in moments {
            // An earlier one can have changed what this was about.
            if self.stands(world, &moment) {
                self.arise(world, moment);
            }
        }
    }

    fn is_young(&self, world: &World, id: usize) -> bool {
        let person = &world.people[id];
        person.died.is_none()
            && (young().from_age..=young().to_age).contains(&person.age(world.month))
    }

    /// Whether what happened becomes a moment, and what character would do. Always three throws.
    fn young_moment(&mut self, world: &mut World, child: usize, what: Young) -> Option<Moment> {
        let own = world.rng.stream("campaign.young").expect("young stream");
        let [arises, answer, luck] = std::array::from_fn(|_| roll(own, 1_000));
        let kind = what.kind();
        let place = kind as usize - KINDS[0] as usize;
        let (arise, rest, chances, _) = young().of(kind);
        let resting = (self.moments.young.rest).contains_key(&(child, place as u8));
        if resting || arises >= arise {
            return None;
        }
        let until = self.day + rest;
        self.moments.young.rest.insert((child, place as u8), until);
        self.moments.young.totals.came[place] += 1;
        let usual = self.usual_young(child, chances, answer);
        let what = self.with_luck(world, child, what, luck);
        Some(Moment {
            person: child,
            usual,
            about: About::Young(what),
        })
    }

    /// The option character takes with this throw.
    fn usual_young(&self, child: usize, chances: &[Chance], dice: u32) -> usize {
        let mut sum = 0;
        for (option, chance) in chances.iter().enumerate() {
            let own = u32::from(self.lives[child].traits[chance.r#trait]);
            sum += chance.permille * own / 50;
            if dice < sum {
                return option;
            }
        }
        chances.len()
    }

    /// How it would end if they took the risk.
    fn with_luck(&self, world: &World, child: usize, what: Young, luck: u32) -> Young {
        let rule = young();
        let risk = self.young_risk(world, child, what);
        let span = rule.max_hurt_days - rule.min_hurt_days + 1;
        let hurt = (luck < risk).then(|| rule.min_hurt_days + luck % span);
        match what {
            Young::Dare { mate, .. } => Young::Dare { mate, hurt },
            Young::Bully { rival, .. } => Young::Bully { rival, hurt },
            other => other,
        }
    }

    /// The chance, in a thousand, of being hurt by a dare or by standing up to someone.
    fn young_risk(&self, world: &World, child: usize, what: Young) -> u32 {
        match what {
            Young::Dare { .. } => young().dare.hurt_permille,
            Young::Bully { rival, .. } => {
                let rule = &young().bully;
                let age = |id: usize| world.people[id].age(world.month) as i32;
                let older = age(rival) - age(child);
                (rule.lose_permille + older * rule.lose_per_year).clamp(0, 1_000) as u32
            }
            _ => 0,
        }
    }

    /// Every child whose parent fell ill today, at home with them.
    fn sick_parents(&self, world: &World, happened: &mut Vec<(usize, Young)>) {
        for &child in &world.living {
            if !self.is_young(world, child) {
                continue;
            }
            let parents = world.people[child].parents.into_iter().flatten();
            let ill = parents
                .filter(|&id| self.at_home_with(world, child, id) && self.fell_ill_today(id))
                .min();
            happened.extend(ill.map(|parent| (child, Young::SickParent { parent })));
        }
    }

    fn at_home_with(&self, world: &World, child: usize, id: usize) -> bool {
        world.people[id].died.is_none() && self.lives[id].household == self.lives[child].household
    }

    fn fell_ill_today(&self, id: usize) -> bool {
        let life = &self.lives[id];
        life.condition.is_some()
            && life
                .illness_event()
                .is_some_and(|event| self.events[event].day == self.day)
    }

    /// The brother or sister nearest in age to whoever fought, when a parent is there to blame them.
    fn wrongly_blamed(&self, world: &World, sibling: usize, mate: usize) -> Option<(usize, Young)> {
        let parents = world.people[sibling].parents?;
        let born = |id: usize| world.people[id].born;
        let home = &self.homes[self.lives[sibling].household];
        let child = home
            .members
            .iter()
            .copied()
            .filter(|&id| id != sibling && id != mate && self.is_young(world, id))
            .filter(|&id| world.people[id].parents == Some(parents))
            .min_by_key(|&id| (born(id).abs_diff(born(sibling)), id))?;
        let parent = parents
            .into_iter()
            .find(|&id| self.at_home_with(world, child, id))?;
        let what = Young::Blamed {
            sibling,
            mate,
            parent,
        };
        Some((child, what))
    }

    /// Once a week for each child: whoever of another home of the town cannot stand them and is no
    /// kinder than they are.
    fn bullied(&self, world: &World, happened: &mut Vec<(usize, Young)>) {
        for &child in &world.living {
            if self.day % DAYS_PER_WEEK != self.lives[child].offset || !self.is_young(world, child)
            {
                continue;
            }
            let kind = |id: usize| self.lives[id].traits[3];
            let peers = self.lives[child].opinions.iter().map(|&(peer, _)| peer);
            let rival = peers
                .filter(|&peer| self.bullies(world, peer, child) && kind(peer) <= kind(child))
                .min_by_key(|&peer| (self.opinion_of(peer, child), peer));
            happened.extend(rival.map(|rival| (child, Young::Bully { rival, hurt: None })));
        }
    }

    fn bullies(&self, world: &World, rival: usize, child: usize) -> bool {
        self.is_young(world, rival)
            && world.people[rival].town == world.people[child].town
            && self.lives[rival].household != self.lives[child].household
            && self.opinion_of(rival, child) <= young().bully.from_opinion
    }

    /// The children of the town who had a friend in the home that left.
    fn left_behind(&self, world: &World, home: &Left, happened: &mut Vec<(usize, Young)>) {
        let (from, to) = (home.from, home.to);
        for &child in &world.living {
            if world.people[child].town != from || !self.is_young(world, child) {
                continue;
            }
            let friends = home.members.iter().copied();
            let best = friends
                .filter(|&id| self.is_young(world, id))
                .map(|id| (self.opinion_of(child, id), std::cmp::Reverse(id)))
                .filter(|(opinion, _)| *opinion >= 50)
                .max();
            happened.extend(best.map(|(_, std::cmp::Reverse(friend))| {
                (child, Young::Goodbye { friend, from, to })
            }));
        }
    }

    /// Whether what happened is still so.
    pub(super) fn young_stands(&self, world: &World, child: usize, what: Young) -> bool {
        let town = |id: usize| world.people[id].town;
        let alive = |id: usize| world.people[id].died.is_none();
        match what {
            Young::SickParent { parent } => {
                self.at_home_with(world, child, parent) && self.lives[parent].condition.is_some()
            }
            Young::Blamed {
                sibling, parent, ..
            } => alive(sibling) && self.at_home_with(world, child, parent),
            Young::Dare { mate, .. } => alive(mate) && town(mate) == town(child),
            Young::Bully { rival, .. } => self.bullies(world, rival, child),
            Young::Goodbye { friend, from, to } => {
                alive(friend) && town(friend) == to && town(child) == from
            }
        }
    }
}
