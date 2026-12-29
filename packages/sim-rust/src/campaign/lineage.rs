//! Continuing the lineage (DESIGN §6): when the followed life ends the player always gets up to
//! three living candidates, ranked by kinship (the order lives in `data/people/lineage.json`),
//! with a deterministic townsperson as the last resort so the game never stalls. Following
//! someone is a replay command (`Input::Follow`), so a saved game remembers whose life the
//! player was living. Queries are read-only and use no random stream: the stranger is picked
//! from a hash of the seed, the day and the deceased.
use super::*;
use crate::hash::Hasher;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Relation {
    Child,
    Descendant,
    Partner,
    PartnerKin,
    Sibling,
    NieceNephew,
    House,
    Bond,
    Stranger,
}

impl Relation {
    const ALL: [Relation; 9] = [
        Relation::Child,
        Relation::Descendant,
        Relation::Partner,
        Relation::PartnerKin,
        Relation::Sibling,
        Relation::NieceNephew,
        Relation::House,
        Relation::Bond,
        Relation::Stranger,
    ];

    fn key(self) -> &'static str {
        match self {
            Relation::Child => "child",
            Relation::Descendant => "descendant",
            Relation::Partner => "partner",
            Relation::PartnerKin => "partnerKin",
            Relation::Sibling => "sibling",
            Relation::NieceNephew => "nieceNephew",
            Relation::House => "house",
            Relation::Bond => "bond",
            Relation::Stranger => "stranger",
        }
    }

    /// Spanish label for the candidate card, by the candidate's sex.
    pub fn label(self, female: bool) -> &'static str {
        let labels = &rules().labels[self.key()];
        &labels[usize::from(female)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Candidate {
    pub id: usize,
    pub relation: Relation,
}

/// An old person with nobody to take over their life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineageRisk {
    pub age: u32,
    pub had_children: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    slots: usize,
    adult_age: u32,
    risk_age: u32,
    bond_opinion: i8,
    order: Vec<String>,
    labels: BTreeMap<String, [String; 2]>,
    #[serde(skip)]
    tiers: Vec<Relation>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let mut rules: Rules =
            serde_json::from_str(include_str!("../../../../data/people/lineage.json"))
                .expect("Strata lineage data");
        assert!((1..=9).contains(&rules.slots));
        rules.tiers = rules
            .order
            .iter()
            .map(|key| {
                Relation::ALL
                    .into_iter()
                    .find(|relation| relation.key() == key)
                    .expect("known lineage relation")
            })
            .collect();
        let unique: BTreeSet<_> = rules.tiers.iter().collect();
        assert_eq!(unique.len(), rules.tiers.len(), "duplicate lineage tier");
        assert_eq!(rules.tiers.last(), Some(&Relation::Stranger));
        for relation in Relation::ALL {
            assert!(rules.labels.contains_key(relation.key()), "label missing");
        }
        rules
    })
}

impl Campaign {
    /// The life the player is living, as set by the last `Follow` command.
    pub fn followed(&self) -> Option<usize> {
        self.followed
    }

    /// Every life the player has followed, in order, each once. Read from the orders of the game.
    pub fn followed_lives(&self) -> Vec<usize> {
        let mut lives = Vec::new();
        for input in &self.inputs {
            if let Input::Follow { person, .. } = input {
                if !lives.contains(person) {
                    lives.push(*person);
                }
            }
        }
        lives
    }
}

/// The age from which a life counts as grown.
pub(super) fn adult_age() -> u32 {
    rules().adult_age
}

impl World {
    pub fn alive(&self, id: usize) -> bool {
        self.people
            .get(id)
            .is_some_and(|person| person.died.is_none())
    }

    /// Up to `slots` living people who can carry on after `deceased`, best claim first.
    pub fn lineage_candidates(&self, deceased: usize) -> Vec<Candidate> {
        let (Some(campaign), true) = (self.campaign(), deceased < self.people.len()) else {
            return Vec::new();
        };
        let rule = rules();
        let mut seen = BTreeSet::from([deceased]);
        let mut chosen = Vec::new();
        for &relation in &rule.tiers {
            let pool = if relation == Relation::Stranger {
                self.strangers(
                    campaign,
                    deceased,
                    &seen,
                    rule.slots - chosen.len().min(rule.slots),
                )
            } else {
                self.ranked(self.kin(campaign, deceased, relation), rule.adult_age)
            };
            for id in pool {
                if chosen.len() >= rule.slots {
                    break;
                }
                if self.alive(id) && seen.insert(id) {
                    chosen.push(Candidate { id, relation });
                }
            }
        }
        // A baby cannot decide anything for years: adults are offered first, kinship order
        // kept inside each group.
        let month = self.month();
        chosen.sort_by_key(|c| self.people[c.id].age(month) < rule.adult_age);
        chosen
    }

    /// Adults first, then eldest first, then lowest id: stable and meaningful.
    fn ranked(&self, ids: Vec<usize>, adult_age: u32) -> Vec<usize> {
        let month = self.month();
        let mut ids: Vec<usize> = ids.into_iter().filter(|&id| self.alive(id)).collect();
        ids.sort_by_key(|&id| {
            let person = &self.people[id];
            (person.age(month) < adult_age, person.born, id)
        });
        ids.dedup();
        ids
    }

    pub(super) fn kin(
        &self,
        campaign: &Campaign,
        deceased: usize,
        relation: Relation,
    ) -> Vec<usize> {
        let children_of = |id: usize| -> Vec<usize> {
            campaign
                .life(id)
                .map_or_else(Vec::new, |life| life.children.clone())
        };
        let parents_of = |id: usize| -> Vec<usize> {
            self.people
                .get(id)
                .and_then(|person| person.parents)
                .map_or_else(Vec::new, |parents| parents.to_vec())
        };
        let siblings = |id: usize| -> Vec<usize> {
            parents_of(id)
                .into_iter()
                .flat_map(&children_of)
                .filter(|&other| other != id)
                .collect()
        };
        match relation {
            Relation::Child => children_of(deceased),
            Relation::Descendant => {
                let mut seen: BTreeSet<usize> = BTreeSet::from([deceased]);
                let mut generation = children_of(deceased);
                seen.extend(generation.iter().copied());
                let mut found = Vec::new();
                while !generation.is_empty() {
                    let next: Vec<usize> = generation
                        .iter()
                        .flat_map(|&id| children_of(id))
                        .filter(|id| seen.insert(*id))
                        .collect();
                    found.extend(next.iter().copied());
                    generation = next;
                }
                found
            }
            Relation::Partner => self.people[deceased].partner.into_iter().collect(),
            Relation::PartnerKin => {
                let Some(partner) = self.people[deceased].partner else {
                    return Vec::new();
                };
                let mut kin = children_of(partner);
                kin.extend(parents_of(partner));
                kin.extend(siblings(partner));
                kin.retain(|&id| id != deceased);
                kin
            }
            Relation::Sibling => siblings(deceased),
            Relation::NieceNephew => siblings(deceased)
                .into_iter()
                .flat_map(&children_of)
                .collect(),
            Relation::House => {
                let house = campaign.life(deceased).map(|life| life.house);
                self.living
                    .iter()
                    .copied()
                    .filter(|&id| campaign.life(id).map(|life| life.house) == house)
                    .collect()
            }
            Relation::Bond => {
                let mut bonds: Vec<(i8, usize)> = campaign
                    .life(deceased)
                    .map_or_else(Vec::new, |life| life.opinions.clone())
                    .into_iter()
                    .filter(|&(_, opinion)| opinion >= rules().bond_opinion)
                    .map(|(id, opinion)| (opinion, id))
                    .collect();
                bonds.sort_by_key(|&(opinion, id)| (std::cmp::Reverse(opinion), id));
                bonds.into_iter().map(|(_, id)| id).collect()
            }
            Relation::Stranger => Vec::new(),
        }
    }

    /// `count` townspeople picked by hash, never by a random stream.
    fn strangers(
        &self,
        campaign: &Campaign,
        deceased: usize,
        seen: &BTreeSet<usize>,
        count: usize,
    ) -> Vec<usize> {
        let town = self.people[deceased].town;
        let mut pool: Vec<usize> = self
            .living
            .iter()
            .copied()
            .filter(|id| !seen.contains(id) && self.people[*id].town == town)
            .collect();
        let month = self.month();
        let adults: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|&id| self.people[id].age(month) >= rules().adult_age)
            .collect();
        if !adults.is_empty() {
            pool = adults;
        }
        if pool.is_empty() {
            pool = self
                .living
                .iter()
                .copied()
                .filter(|id| !seen.contains(id))
                .collect();
        }
        let mut picked = Vec::new();
        for round in 0..count {
            if pool.is_empty() {
                break;
            }
            let [h, _] = Hasher::default()
                .u32(self.seed())
                .u32(campaign.day)
                .u32(deceased as u32)
                .u32(round as u32)
                .digest_parts();
            picked.push(pool.remove(h as usize % pool.len()));
        }
        picked
    }

    /// Set when `person` is old and nobody alive descends from them.
    pub fn lineage_risk(&self, person: usize) -> Option<LineageRisk> {
        let campaign = self.campaign()?;
        if !self.alive(person) {
            return None;
        }
        let age = self.people[person].age(self.month());
        if age < rules().risk_age {
            return None;
        }
        let life = campaign.life(person)?;
        let mut seen = BTreeSet::from([person]);
        let mut generation = life.children.clone();
        while !generation.is_empty() {
            if generation.iter().any(|&id| self.alive(id)) {
                return None;
            }
            generation = generation
                .iter()
                .flat_map(|&id| {
                    campaign
                        .life(id)
                        .map_or_else(Vec::new, |l| l.children.clone())
                })
                .filter(|id| seen.insert(*id))
                .collect();
        }
        Some(LineageRisk {
            age,
            had_children: !life.children.is_empty(),
        })
    }

    /// The player starts living `person`'s life. A command, so it is replayed.
    pub fn follow(&mut self, person: usize) -> Result<(), &'static str> {
        if self.finished() {
            return Err("La partida terminó.");
        }
        let resident = self.people.get(person).ok_or("Habitante desconocido.")?;
        if resident.died.is_some() {
            return Err("Esta persona ya falleció.");
        }
        let tick = self.tick();
        let previous = self
            .campaign()
            .ok_or("Esta partida usa las reglas mensuales.")?
            .followed;
        if previous == Some(person) {
            return Ok(());
        }
        let predecessor = previous.filter(|&id| !self.alive(id));
        let campaign = self.campaign.as_mut().expect("checked above");
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes de la partida.");
        }
        campaign.inputs.push(Input::Follow { tick, person });
        let mut campaign = self.campaign.take().expect("checked above");
        campaign.take_seat(self, person, predecessor);
        self.campaign = Some(campaign);
        Ok(())
    }
}

impl Campaign {
    /// The player's seat passes to `person`, who carries on after `predecessor` if someone died.
    pub(super) fn take_seat(&mut self, world: &World, person: usize, predecessor: Option<usize>) {
        self.stop_waiting();
        self.followed = Some(person);
        if let Some(old) = predecessor {
            let death = self.lives[old]
                .history
                .iter()
                .rev()
                .copied()
                .find(|&id| self.events[id].kind == EventKind::Death);
            let name = world.people[person].name(person);
            let old_name = world.people[old].name(old);
            self.event_add(
                EventKind::Succession,
                Some(world.people[person].town),
                &[person, old],
                death,
                format!("{name} continúa el linaje de {old_name}."),
            );
        }
        self.ties.new_seat();
        self.first_year(world, person);
        self.moments.new_seat();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world_with_deaths() -> World {
        let mut world = World::new_campaign(42, 1_100, Difficulty::Gentle);
        for _ in 0..(DAYS_PER_MONTH * 12 * 10) {
            world.advance_day();
        }
        world
    }

    /// Cuts every tie the deceased has: no kin, no Casa, no bonds.
    fn isolate(world: &mut World, id: usize) {
        world.people[id].partner = None;
        world.people[id].parents = None;
        let campaign = world.campaign.as_mut().unwrap();
        campaign.lives[id].children.clear();
        campaign.lives[id].opinions.clear();
        campaign.lives[id].house = usize::MAX;
    }

    #[test]
    fn a_life_without_kin_falls_back_to_townspeople() {
        let mut world = world_with_deaths();
        let id = (0..world.people.len())
            .find(|&id| world.people[id].died.is_some())
            .expect("someone has died");
        isolate(&mut world, id);
        let candidates = world.lineage_candidates(id);
        assert_eq!(candidates.len(), 3);
        for candidate in &candidates {
            assert_eq!(candidate.relation, Relation::Stranger);
            assert!(world.alive(candidate.id));
            assert_eq!(world.people[candidate.id].town, world.people[id].town);
        }
        assert_eq!(candidates, world.lineage_candidates(id), "deterministic");
    }

    #[test]
    fn strangers_depend_on_the_day_not_on_a_random_stream() {
        let mut world = world_with_deaths();
        let id = (0..world.people.len())
            .find(|&id| world.people[id].died.is_some())
            .unwrap();
        isolate(&mut world, id);
        let today = world.lineage_candidates(id);
        let mut found_different = false;
        for _ in 0..10 {
            world.advance_day();
            isolate(&mut world, id);
            found_different |= world.lineage_candidates(id) != today;
        }
        assert!(found_different, "the pick never changes with the day");
    }

    #[test]
    fn every_relation_has_a_spanish_label_for_both_sexes() {
        for relation in Relation::ALL {
            for female in [false, true] {
                assert!(!relation.label(female).is_empty());
            }
        }
        assert_eq!(Relation::Child.label(true), "Hija");
        assert_eq!(Relation::Child.label(false), "Hijo");
    }

    #[test]
    fn an_extinct_island_has_no_candidates() {
        let mut world = world_with_deaths();
        let id = (0..world.people.len())
            .find(|&id| world.people[id].died.is_some())
            .unwrap();
        world.living.clear();
        for person in &mut world.people {
            person.died.get_or_insert(0);
        }
        assert!(world.lineage_candidates(id).is_empty());
    }
}
