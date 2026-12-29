//! Childhood (`data/people/childhood.json`, option `childhood`): a followed life can begin at
//! birth. The seat waits for a home's child, passes to it when it is born, and when someone small
//! dies goes on as the family's next child, or as whoever is left. Who children play with is in
//! `childhood/play.rs`,
//! and what growing up leaves for later in `childhood/upbringing.rs`.
use super::lineage::Relation;
use super::*;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

mod play;
mod upbringing;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    note: String,
    from_age: u32,
    to_age: u32,
    ages_apart: u32,
    familiar_percent: u32,
    opinion: i8,
    fight_permille: i32,
    fight_per_point: i32,
    fight_limit: i32,
    fight_opinion: i8,
    wait_days: u32,
    learn_from_age: u32,
    read_permille_per_week: u64,
    read_limit: u64,
    along_from_age: u32,
    along_permille: u32,
    along_skill: u16,
    along_skill_limit: u16,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/people/childhood.json"))
                .expect("Strata childhood data");
        assert!(rules.note.len() < 2_000 && rules.from_age <= rules.to_age);
        assert!(rules.opinion > 0 && rules.fight_opinion < 0 && rules.familiar_percent <= 100);
        assert!((0..=1_000).contains(&rules.fight_limit) && rules.fight_per_point >= 0);
        assert!(rules.along_permille <= 1_000 && rules.along_from_age < lineage::adult_age());
        rules
    })
}

/// Whether somebody of this age is near enough to any child who plays.
pub(super) fn can_be_a_playmate(age: u32) -> bool {
    let rule = rules();
    (rule.from_age..=rule.to_age + rule.ages_apart).contains(&age)
}

/// The life the player waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expecting {
    /// Whose child it will be; `None` when it is the next one born in the town.
    pub mother: Option<usize>,
    pub town: usize,
    /// The last day the family has to be expecting it.
    pub until: u32,
    /// Who died small before it.
    pub after: Option<usize>,
}

/// A home that expects a child.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cradle {
    pub mother: usize,
    pub father: usize,
    /// Living children of the mother.
    pub siblings: usize,
    pub coins: u64,
    /// The day it is due.
    pub due: u32,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Childhood {
    pub(super) on: bool,
    expecting: Option<Expecting>,
    /// Pairs whose friendship, and whose rivalry, the chronicle has told.
    told: [BTreeSet<[usize; 2]>; 2],
    upbringing: upbringing::Upbringing,
}

impl Campaign {
    pub fn childhood_enabled(&self) -> bool {
        self.childhood.on
    }

    /// Nobody is waited for any more: the seat is taken.
    pub(super) fn stop_waiting(&mut self) {
        self.childhood.expecting = None;
    }

    /// The seat is given up for whoever is to be born.
    fn wait_for(&mut self, expecting: Expecting) {
        self.childhood.expecting = Some(expecting);
        self.followed = None;
        self.year = None;
    }

    /// A child is born: it takes the seat if it is the one waited for.
    pub(super) fn seat_newborn(&mut self, world: &World, mother: usize, child: usize) {
        let Some(expecting) = self.childhood.expecting else {
            return;
        };
        let awaited = match expecting.mother {
            Some(id) => id == mother,
            None => world.people[child].town == expecting.town,
        };
        if awaited {
            self.take_seat(world, child, expecting.after);
        }
    }

    /// The end of a day: a birth that can no longer come passes the seat on, or leaves the player
    /// to choose again when nobody had died before it.
    pub(super) fn watch_cradle(&mut self, world: &World) {
        let Some(expecting) = self.childhood.expecting else {
            return;
        };
        let Some(mother) = expecting.mother else {
            return;
        };
        if self.may_bear(world, mother, expecting.until) {
            return;
        }
        match expecting.after {
            Some(dead) => self.go_on_without_siblings(world, dead),
            None => self.childhood.expecting = None,
        }
    }

    /// Whether `mother` is expecting, or still can be before `until`.
    fn may_bear(&self, world: &World, mother: usize, until: u32) -> bool {
        let person = &world.people[mother];
        let paired = person
            .partner
            .is_some_and(|peer| world.people[peer].died.is_none());
        person.died.is_none()
            && (self.lives[mother].due().is_some()
                || (self.day < until
                    && paired
                    && rules::life().fertility(person.age(world.month)) > 0))
    }

    /// The youngest living relative takes the seat, or it waits for the town's next birth.
    fn go_on_without_siblings(&mut self, world: &World, dead: usize) {
        let kin = [Relation::Sibling, Relation::NieceNephew, Relation::House]
            .into_iter()
            .flat_map(|relation| world.kin(self, dead, relation))
            .filter(|&id| id != dead && world.alive(id))
            .max_by_key(|&id| (world.people[id].born, std::cmp::Reverse(id)));
        match kin {
            Some(id) => self.take_seat(world, id, Some(dead)),
            None => self.wait_for(Expecting {
                mother: None,
                town: world.people[dead].town,
                until: u32::MAX,
                after: Some(dead),
            }),
        }
    }

    fn expect(&mut self, world: &World, mother: usize) -> Result<(), &'static str> {
        self.childhood_order()?;
        let due = world
            .people
            .get(mother)
            .filter(|person| person.died.is_none())
            .and_then(|_| self.lives[mother].due())
            .ok_or("En esa casa no se espera a nadie.")?;
        self.wait_for(Expecting {
            mother: Some(mother),
            town: world.people[mother].town,
            until: due,
            after: None,
        });
        self.inputs.push(Input::Expect {
            tick: self.day * HOURS_PER_DAY,
            mother,
        });
        Ok(())
    }

    fn expect_next(&mut self, world: &World, town: usize) -> Result<(), &'static str> {
        self.childhood_order()?;
        if town >= self.town_count || world.residents(town).next().is_none() {
            return Err("En ese pueblo no vive nadie.");
        }
        self.wait_for(Expecting {
            mother: None,
            town,
            until: u32::MAX,
            after: None,
        });
        self.inputs.push(Input::ExpectNext {
            tick: self.day * HOURS_PER_DAY,
            town,
        });
        Ok(())
    }

    fn childhood_order(&self) -> Result<(), &'static str> {
        if !self.childhood.on {
            return Err("Esta partida no empieza vidas desde la cuna.");
        }
        self.room_for_order()
    }

    fn carry_on(&mut self, world: &World) -> Result<(), &'static str> {
        self.childhood_order()?;
        let dead = self
            .followed
            .filter(|&id| world.died_small(id))
            .ok_or("Solo se sigue así tras perder a alguien pequeño.")?;
        self.inputs.push(Input::CarryOn {
            tick: self.day * HOURS_PER_DAY,
            person: dead,
        });
        let younger = world
            .kin(self, dead, Relation::Sibling)
            .into_iter()
            .filter(|&id| id > dead && world.alive(id))
            .min();
        if let Some(id) = younger {
            self.take_seat(world, id, Some(dead));
            return Ok(());
        }
        let until = self.day + rules().wait_days;
        let mother = world.people[dead].parents.map(|parents| parents[0]);
        match mother.filter(|&mother| self.may_bear(world, mother, until)) {
            Some(mother) => self.wait_for(Expecting {
                mother: Some(mother),
                town: world.people[mother].town,
                until,
                after: Some(dead),
            }),
            None => self.go_on_without_siblings(world, dead),
        }
        Ok(())
    }
}

impl World {
    /// The homes of a town that expect a child, soonest first; none without the layer.
    pub fn cradles(&self, town: usize) -> Vec<Cradle> {
        let Some(campaign) = self.campaign().filter(|campaign| campaign.childhood.on) else {
            return Vec::new();
        };
        let mut cradles: Vec<Cradle> = self
            .living
            .iter()
            .filter(|&&id| self.people[id].town == town)
            .filter_map(|&mother| {
                let life = &campaign.lives[mother];
                let (due, father) = life.bearing()?;
                Some(Cradle {
                    mother,
                    father,
                    siblings: life.children.iter().filter(|&&id| self.alive(id)).count(),
                    coins: campaign.homes[life.household].coins,
                    due,
                })
            })
            .collect();
        cradles.sort_by_key(|cradle| (cradle.due, cradle.mother));
        cradles
    }

    /// The life the player waits for, if they wait.
    pub fn expecting(&self) -> Option<Expecting> {
        self.campaign()?.childhood.expecting
    }

    /// Whether this person died before growing up.
    pub fn died_small(&self, id: usize) -> bool {
        self.people.get(id).is_some_and(|person| {
            person.died.is_some() && person.age(self.month()) < lineage::adult_age()
        })
    }

    /// The player leaves the life they had and waits to be born to `mother`. A command, so it is
    /// replayed.
    pub fn expect(&mut self, mother: usize) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.expect(world, mother))
    }

    /// The player leaves the life they had and waits for the next birth of a town, whoever the
    /// mother: on the first days no home expects a child yet. A command, so it is replayed.
    pub fn expect_next(&mut self, town: usize) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.expect_next(world, town))
    }

    /// Goes on after a followed life that died small: the family's next child, already here or
    /// born within two years; else the youngest relative; else the town's next birth. A command,
    /// so it is replayed.
    pub fn carry_on(&mut self) -> Result<(), &'static str> {
        self.seat_order(|campaign, world| campaign.carry_on(world))
    }
}
