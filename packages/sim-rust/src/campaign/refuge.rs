//! Shelter (`data/world/refuge.json`). Homes where nobody can earn were left alone when their
//! eldest was 13, or handed out in turns to any home at all, with bread or without. With this layer
//! each month the island looks for who takes them in: a parent alive, family near and far, then a
//! neighbour; the head of that home decides, by how close they are, what they think of whoever comes
//! and how greedy they are, and only takes in whom the home can feed. A child old enough may be able
//! to go on alone, and one who can find food and loves being free prefers it (`survival.rs`). A town
//! that writes its laws, on an island with some medicine, opens a house that pays the bread of those
//! nobody took in, with the coin of whoever its ruler's group makes pay; it closes if that knowledge
//! is lost.
//!
//! No dice, and every coin changes hands. Switched on per game (`CampaignOptions::refuge`, needs
//! `state` and `polity`; bit 19 of the save's second flag word), so earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

mod house;
#[cfg(test)]
mod tests;

/// Places in `Life::values`.
const FREEDOM: usize = 4;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    adult_age: u32,
    care_until: u32,
    keep_days: u64,
    kin_near: i64,
    kin_far: i64,
    kin_from: i64,
    neighbour_from: i64,
    own_from: u32,
    proud_from: u32,
    proud_odds: u32,
    pride_from: u8,
    elder_age: u32,
    elder_days: u64,
    thanks: i8,
    law: String,
    medicine: usize,
    firm_permille: u64,
    rich_permille: u64,
    faith_from: u8,
    giver_days: u64,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/refuge.json"))
            .expect("Strata refuge data");
        assert!(
            rules.own_from <= rules.proud_from
                && rules.proud_from < rules.adult_age
                && rules.elder_age <= rules.care_until
                && rules.firm_permille <= 1_000
                && rules.rich_permille <= 1_000
                && rules.thanks >= 0
                && discoveries::technique_ids().contains(&rules.law.as_str()),
            "refuge data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefugeTotals {
    /// People taken in by a parent, by family and by a neighbour, and those nobody wanted who
    /// were sent to the home with the most.
    pub parents: u32,
    pub family: u32,
    pub neighbours: u32,
    pub sent: u32,
    /// Homes of children that went on alone: because they chose to, or because nobody could.
    pub proud: u32,
    pub alone: u32,
    /// Coins the houses paid for bread, and homes they kept at least once.
    pub paid: u64,
    pub kept: u32,
}

/// Who takes in whom, and the houses of the towns.
#[derive(Clone, Debug, Default)]
pub(super) struct Refuge {
    pub on: bool,
    /// Where each town's house was told of, while it is open.
    houses: [Option<usize>; MAX_TOWNS],
    /// Homes without anyone to keep them whose story was told, until somebody does.
    told: BTreeMap<usize, usize>,
    /// Homes the house of their town has kept at least once.
    kept: Vec<usize>,
    /// Homes the house of their town pays for this month.
    wards: Vec<usize>,
    /// What the player decided for the followed life, should it be left alone.
    alone: Option<(usize, bool)>,
    totals: RefugeTotals,
}

impl Campaign {
    pub fn refuge_enabled(&self) -> bool {
        self.refuge.on
    }

    pub(super) fn refuge_turn_on(&mut self) {
        rules();
        self.refuge.on = self.state && self.polity;
    }

    pub fn refuge_totals(&self) -> RefugeTotals {
        self.refuge.totals
    }

    /// Whether this town keeps a house for those nobody took in.
    pub fn refuge_house(&self, town: usize) -> bool {
        self.refuge.houses[town].is_some()
    }

    /// Homes whose bread the house of their town paid this month.
    pub fn refuge_wards(&self) -> &[usize] {
        &self.refuge.wards
    }

    /// What the player decided for this person, if left alone: to go on by themselves or to be
    /// taken in.
    pub fn would_live_alone(&self, person: usize) -> Option<bool> {
        let choice = self.refuge.alone.filter(|&(of, _)| of == person);
        choice.map(|(_, alone)| alone)
    }

    pub(super) fn choose_alone(&mut self, person: usize, alone: Option<bool>) {
        self.refuge.alone = alone.map(|alone| (person, alone));
    }

    /// The oldest who can keep a home, who decides for it.
    fn keeper(&self, world: &World, home: usize) -> Option<usize> {
        let rule = rules();
        let grown = |&&id: &&usize| {
            (rule.adult_age..=rule.care_until).contains(&world.people[id].age(world.month))
        };
        let members = self.homes[home].members.iter().filter(grown);
        members
            .copied()
            .min_by_key(|&id| (world.people[id].born, id))
    }

    /// Whether everyone of a home is old and it cannot pay the bread of the week.
    fn poor_elders(&self, world: &World, home: usize) -> bool {
        let rule = rules();
        let members = &self.homes[home].members;
        members
            .iter()
            .all(|&id| world.people[id].age(world.month) >= rule.elder_age)
            && self.homes[home].coins < self.bread_cost(home) * rule.elder_days
    }

    /// Finds a home for those with nobody to keep them: all, or only the homes of `left`.
    pub(super) fn shelter(&mut self, world: &World, left: Option<[usize; 2]>) {
        let of = |home: &usize| left.is_none_or(|homes| homes.contains(home));
        let homes: Vec<usize> = self.active_homes.iter().copied().filter(of).collect();
        let mut alone = Vec::new();
        for home in homes {
            // Someone may have come to it since the list was made; no home of the list empties
            // but by its own turn.
            if self.keeper(world, home).is_some() {
                if self.poor_elders(world, home) {
                    let group = self.homes[home].members.clone();
                    match self.host(world, home, &group, true) {
                        Some(found) => self.take_in(world, home, &group, found, true),
                        None => alone.push(home),
                    }
                } else {
                    self.refuge.told.remove(&home);
                }
                continue;
            }
            // The very old who can pay their bread live as they please.
            let old = |&id: &usize| world.people[id].age(world.month) > rules().care_until;
            if self.homes[home].members.iter().all(old) && !self.poor_elders(world, home) {
                continue;
            }
            self.find_place(world, home);
            if !self.homes[home].members.is_empty() {
                alone.push(home);
            }
        }
        if left.is_none() {
            self.keep_houses(world, alone);
        }
    }

    /// A home of children, or of the very old, with nobody to earn for them.
    fn find_place(&mut self, world: &World, home: usize) {
        let group = self.homes[home].members.clone();
        let eldest = *group
            .iter()
            .min_by_key(|&&id| (world.people[id].born, id))
            .expect("a home has members");
        let age = world.people[eldest].age(world.month);
        if self.parent_home(world, home, &group).is_none() && self.goes_alone(world, eldest, age) {
            self.tell_alone(world, home, eldest, true);
            return;
        }
        if let Some(found) = self.host(world, home, &group, false) {
            self.take_in(world, home, &group, found, true);
            return;
        }
        // Nobody can keep them all: whoever finds a place goes.
        if group.len() > 1 {
            for &id in &group {
                if let Some(found) = self.host(world, home, &[id], false) {
                    self.take_in(world, home, &[id], found, true);
                }
            }
        }
        let left = self.homes[home].members.clone();
        let oldest = left.iter().map(|&id| world.people[id].age(world.month));
        let Some(oldest) = oldest.max() else {
            return;
        };
        let town = self.homes[home].town;
        if oldest >= rules().own_from || self.refuge_house(town) {
            let eldest = *left
                .iter()
                .min_by_key(|&&id| (world.people[id].born, id))
                .expect("somebody is left");
            self.tell_alone(world, home, eldest, false);
            return;
        }
        // Too small to be left alone: the home with the most for each takes them, willing or not.
        let most = self.active_homes.iter().copied().filter(|&other| {
            other != home && self.homes[other].town == town && self.keeper(world, other).is_some()
        });
        let most = most.max_by_key(|&other| {
            let mouths = (self.homes[other].members.len() + left.len()) as u64;
            (self.homes[other].coins / mouths, std::cmp::Reverse(other))
        });
        if let Some(other) = most {
            self.take_in(world, home, &left, (other, Bond::None), false);
        }
    }

    /// Whether a child on their own would rather stay so.
    fn goes_alone(&self, world: &World, eldest: usize, age: u32) -> bool {
        let rule = rules();
        if age < rule.own_from || age > rule.adult_age {
            return false;
        }
        if let Some(chosen) = self.would_live_alone(eldest) {
            if self.followed == Some(eldest) {
                return chosen;
            }
        }
        self.survival_enabled()
            && age >= rule.proud_from
            && self.lives[eldest].values[FREEDOM] >= rule.pride_from
            && self.best_way(world, eldest).permille >= rule.proud_odds
    }

    fn parent_home(&self, world: &World, home: usize, group: &[usize]) -> Option<usize> {
        let parents = group.iter().filter_map(|&id| world.people[id].parents);
        parents
            .flatten()
            .filter(|&parent| world.people[parent].died.is_none())
            .map(|parent| self.lives[parent].household)
            .find(|&other| {
                other != home
                    && self.homes[other].town == self.homes[home].town
                    && self.keeper(world, other).is_some()
            })
    }

    /// The home that takes this group in, and what they are to it.
    fn host(
        &self,
        world: &World,
        home: usize,
        group: &[usize],
        only_family: bool,
    ) -> Option<(usize, Bond)> {
        if let Some(parent) = self.parent_home(world, home, group) {
            return Some((parent, Bond::Parent));
        }
        let rule = rules();
        let town = self.homes[home].town;
        let price = u64::from(self.markets[town].price);
        let mut best: Option<(i64, usize, Bond)> = None;
        for &other in &self.active_homes {
            let host = &self.homes[other];
            let mouths = (host.members.len() + group.len()) as u64;
            if other == home || host.town != town || host.coins < price * mouths * rule.keep_days {
                continue;
            }
            let Some(keeper) = self.keeper(world, other) else {
                continue;
            };
            let bond = host
                .members
                .iter()
                .flat_map(|&member| group.iter().map(move |&id| kinship(world, member, id)))
                .max()
                .unwrap_or(Bond::None);
            let fond = group.iter().map(|&id| self.opinion_of(keeper, id)).max();
            let (close, from) = match bond {
                Bond::Near | Bond::Parent => (rule.kin_near, rule.kin_from),
                Bond::Far => (rule.kin_far, rule.kin_from),
                Bond::None if only_family => continue,
                Bond::None => (0, rule.neighbour_from),
            };
            let will = close + i64::from(fond.unwrap_or(0)) / 2 + 100 - self.greed(keeper) as i64;
            // Family comes first however kind a neighbour is.
            let better = best.is_none_or(|(most, _, known)| {
                (bond > Bond::None, will) > (known > Bond::None, most)
            });
            if will >= from && better {
                best = Some((will, other, bond));
            }
        }
        best.map(|(_, other, bond)| (other, bond))
    }

    fn take_in(
        &mut self,
        world: &World,
        home: usize,
        group: &[usize],
        (to, bond): (usize, Bond),
        willing: bool,
    ) {
        let keeper = self.keeper(world, to).expect("only kept homes take in");
        let cause = self.last_loss(world, home, group);
        let count = group.len() as u32;
        let totals = &mut self.refuge.totals;
        *match bond {
            Bond::Parent => &mut totals.parents,
            Bond::Near | Bond::Far => &mut totals.family,
            Bond::None if willing => &mut totals.neighbours,
            Bond::None => &mut totals.sent,
        } += count;
        for &id in group {
            self.move_home(id, to);
            if bond != Bond::Parent && willing {
                self.move_opinion(id, keeper, rules().thanks);
            }
        }
        self.refuge.told.remove(&home);
        let who = names(world, group);
        let host = world.people[keeper].name(keeper);
        let text = match bond {
            Bond::Parent => format!("{who}: a casa de {host}, con quien le queda de sus padres."),
            Bond::Near | Bond::Far => format!("{host} acoge en su casa a {who}: son familia."),
            Bond::None if willing => format!("{host} abre su casa a {who} sin ser familia."),
            Bond::None => format!("El pueblo manda a {who} a casa de {host}: nadie más quiso."),
        };
        let mut actors = vec![keeper];
        actors.extend(group);
        let town = Some(self.homes[to].town);
        let event = self.event_add(EventKind::Refuge, town, &actors, cause, text);
        // Going to their own father or mother is a comfort, and nobody's favour.
        let tone = match bond {
            Bond::Parent => 4,
            _ if willing => 1,
            _ => -2,
        };
        self.psyche_tone(event, tone);
        // Only that parent's own go to theirs: whoever comes along is taken in.
        let own = |id: &usize| {
            let mut parents = world.people[*id].parents.into_iter().flatten();
            bond != Bond::Parent || parents.any(|parent| self.homes[to].members.contains(&parent))
        };
        let (own, mut others): (Vec<usize>, Vec<usize>) = group.iter().partition(|id| own(id));
        if bond != Bond::Parent {
            others.push(keeper);
        }
        self.psyche_between(event, own, others);
    }

    /// The death that left them alone, if it is recent.
    fn last_loss(&self, world: &World, home: usize, group: &[usize]) -> Option<usize> {
        if let Some(&event) = self.refuge.told.get(&home) {
            return Some(event);
        }
        let parents = group.iter().filter_map(|&id| world.people[id].parents);
        let parents: Vec<usize> = parents.flatten().collect();
        let mut recent = self.events.iter().rev().take(2_000);
        recent
            .find(|event| {
                event.kind == EventKind::Death
                    && event.actors.first().is_some_and(|id| parents.contains(id))
            })
            .map(|event| event.id)
    }

    /// Once for each home that is left alone.
    fn tell_alone(&mut self, world: &World, home: usize, eldest: usize, chose: bool) {
        if self.refuge.told.contains_key(&home) {
            return;
        }
        let group = self.homes[home].members.clone();
        let cause = self.last_loss(world, home, &group);
        let person = &world.people[eldest];
        let (name, age) = (person.name(eldest), person.age(world.month));
        let elder = age > rules().care_until;
        let text = if chose {
            self.refuge.totals.proud += 1;
            format!("{name}, de {age} años, prefiere salir adelante por su cuenta.")
        } else {
            self.refuge.totals.alone += u32::from(!elder);
            format!("Nadie puede acoger a {}.", names(world, &group))
        };
        let town = Some(self.homes[home].town);
        let event = self.event_add(EventKind::Refuge, town, &group, cause, text);
        self.psyche_tone(event, if chose { 3 } else { -1 });
        if chose {
            self.psyche_befell(event, vec![eldest]);
        }
        self.refuge.told.insert(home, event);
    }
}

/// What someone is to whoever they take in, from least to most.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Bond {
    None,
    Far,
    Near,
    Parent,
}

pub(super) fn kinship(world: &World, a: usize, b: usize) -> Bond {
    let of = |id: usize| world.people[id].parents.unwrap_or([usize::MAX; 2]);
    let known = |id: &usize| *id != usize::MAX;
    let share = |one: [usize; 2], other: [usize; 2]| {
        one.iter()
            .filter(|id| known(id))
            .any(|id| other.contains(id))
    };
    let above = |old: usize, young: usize| {
        let parents = of(young);
        let mut parents = parents.iter().filter(|id| known(id));
        parents.any(|&parent| parent == old || of(parent).contains(&old))
    };
    let uncle = |old: usize, young: usize| {
        let parents = of(young);
        let mut parents = parents.iter().filter(|id| known(id));
        parents.any(|&parent| share(of(parent), of(old)))
    };
    if above(a, b) || above(b, a) || share(of(a), of(b)) {
        Bond::Near
    } else if uncle(a, b) || uncle(b, a) {
        Bond::Far
    } else {
        Bond::None
    }
}

fn names(world: &World, group: &[usize]) -> String {
    let names: Vec<String> = group
        .iter()
        .map(|&id| world.people[id].name(id).to_string())
        .collect();
    match names.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} y {last}", rest.join(", ")),
        None => String::new(),
    }
}
