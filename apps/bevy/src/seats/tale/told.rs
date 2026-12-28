//! A story and the day it happened, as its scenes ask for them.
use std::collections::BTreeSet;

use strata_sim::calendar::DAYS_PER_MONTH;
use strata_sim::campaign::{Campaign, Event, EventKind};
use strata_sim::demo_world::World;
use strata_sim::stories::Story;

use super::super::life::Seen;
use super::super::set::{round, toward, Actor, Eye, Gesture, Prop, Set};
use super::Scene;
use crate::people::Kit;
use crate::relief::scatter;
use crate::renewal::Eras;
use crate::scenery::{preview, Point};
use crate::seasons::Season;

const YEAR: i32 = 336;

pub struct Told<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub story: &'a Story,
    pub day: u32,
    pub town: usize,
    /// How the island built and what season it was that day.
    pub host: Seen<'a>,
}

impl<'a> Told<'a> {
    pub fn of(world: &'a World, story: &'a Story) -> Option<Self> {
        let campaign = world.campaign()?;
        let gone = |id: usize| campaign.life(id).and_then(|life| life.died_day);
        // What is told of today may be of someone who has died since: they are seen in their
        // last days, but for a family, which is told by those who are here now.
        let family = story.pattern == Scene::Trunk.title();
        let present = story.day == campaign.day() && !story.cast.is_empty() && !family;
        let last = story.cast.first().and_then(|&lead| gone(lead));
        let day = match last {
            Some(last) if present => last.saturating_sub(1),
            _ => story.day,
        };
        let events = story.events.iter().rev();
        let place = events.filter_map(|&id| campaign.event(id)?.town).next();
        let town = place.or_else(|| Some(world.person(*story.cast.first()?).town))?;
        Self::at(world, story, day, town)
    }

    pub fn at(world: &'a World, story: &'a Story, day: u32, town: usize) -> Option<Self> {
        let campaign = world.campaign()?;
        let someone = (0..world.people().len()).find(|&id| world.person(id).town == town)?;
        let mut host = Seen::of(world, someone)?;
        host.look = look(campaign, day);
        host.season = Season::at(day / DAYS_PER_MONTH);
        Some(Self {
            world,
            campaign,
            story,
            day,
            town,
            host,
        })
    }

    /// The events of the story, oldest first.
    pub fn events(&self) -> impl Iterator<Item = &'a Event> + '_ {
        let ids = self.story.events.iter();
        ids.filter_map(|&id| self.campaign.event(id))
    }

    pub fn first(&self, kind: EventKind) -> Option<&'a Event> {
        self.events().find(|event| event.kind == kind)
    }

    pub fn name(&self, id: usize) -> String {
        self.world.person(id).name(id)
    }

    /// Their age on a day.
    pub fn age_on(&self, id: usize, day: u32) -> u32 {
        let born = self.campaign.life(id).map_or(0, |life| life.born_day);
        ((day as i32 - born) / YEAR).max(0) as u32
    }

    pub fn age(&self, id: usize) -> u32 {
        self.age_on(id, self.day)
    }

    pub fn died(&self, id: usize) -> Option<u32> {
        self.campaign.life(id)?.died_day
    }

    /// Whether they lived that day: born already and not yet dead.
    pub fn lived(&self, id: usize) -> bool {
        self.campaign.life(id).is_some_and(|life| {
            life.born_day <= self.day as i32 && life.died_day.is_none_or(|died| died > self.day)
        })
    }

    /// Someone as they were on the day of the story, with nothing in their hands.
    pub fn person(&self, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
        self.person_on(id, self.day, gesture, at, yaw)
    }

    /// Someone as they were on another day.
    pub fn person_on(&self, id: usize, day: u32, gesture: Gesture, at: Point, yaw: f32) -> Actor {
        let kit = Kit::on(self.world, id, day);
        Actor::new(id, kit.villager(false), gesture, at, yaw).bare()
    }

    /// Whoever rules, with the signs of it.
    pub fn ruler(&self, id: usize, gesture: Gesture, at: Point, yaw: f32) -> Actor {
        crowned(self.person(id, gesture, at, yaw))
    }

    pub fn parents(&self, id: usize) -> Vec<usize> {
        self.world
            .person(id)
            .parents
            .into_iter()
            .flatten()
            .collect()
    }

    /// Their children who lived that day and could stand, the oldest first.
    pub fn children(&self, id: usize) -> Vec<usize> {
        let children = self.campaign.life(id).map(|life| life.children.clone());
        let mut children = children.unwrap_or_default();
        children.retain(|&id| self.lived(id) && self.age(id) >= 3);
        children
    }

    /// Everyone born of them who lived that day and could stand, the oldest generation first.
    pub fn descendants(&self, root: usize, most: usize) -> Vec<usize> {
        let mut seen = BTreeSet::from([root]);
        let mut line = vec![root];
        let mut out = Vec::new();
        let mut at = 0;
        while at < line.len() && out.len() < most {
            for &child in self
                .campaign
                .life(line[at])
                .into_iter()
                .flat_map(|life| &life.children)
            {
                if seen.insert(child) {
                    line.push(child);
                    if self.lived(child) && self.age(child) >= 3 {
                        out.push(child);
                    }
                }
            }
            at += 1;
        }
        out.truncate(most);
        out
    }

    /// Grown neighbours of a town that day, but those named, in an order that mixes them and
    /// does not change. Who came to live there later is not among them.
    pub fn folk_of(&self, town: usize, count: usize, but: &[usize]) -> Vec<usize> {
        let mut ids: Vec<usize> = (0..self.world.people().len())
            .filter(|&id| self.world.person(id).town == town && !but.contains(&id))
            .filter(|&id| self.lived(id) && self.age(id) >= 16)
            .collect();
        ids.sort_by_key(|&id| (scatter(id * 31 + 7), id));
        let came_later = |id: usize| {
            let history = self.campaign.life(id).map(|life| &life.history);
            let mut events = history.into_iter().flatten().rev();
            events.any(|&event| {
                self.campaign
                    .event(event)
                    .is_some_and(|e| e.kind == EventKind::Relocation && e.day > self.day)
            })
        };
        let there = ids.into_iter().filter(|&id| !came_later(id));
        there.take(count).collect()
    }

    pub fn folk(&self, count: usize, but: &[usize]) -> Vec<usize> {
        self.folk_of(self.town, count, but)
    }
}

/// The look of the island on a day, unless a preview asks for another.
pub fn look(campaign: &Campaign, day: u32) -> u8 {
    preview().unwrap_or_else(|| Eras::of(campaign).asked(day))
}

pub fn crowned(mut actor: Actor) -> Actor {
    actor.who.rules = true;
    actor
}

/// People at both sides of `centre`, in rows that bend round it and look at it, with the middle
/// free so that whoever is there is seen.
pub fn wings(
    told: &Told,
    ids: &[usize],
    centre: Point,
    near: f32,
    gestures: &[Gesture],
) -> Vec<Actor> {
    let stand = |(n, &id): (usize, &usize)| {
        let (row, place) = (n / 6, n % 6);
        let side = if place % 2 == 0 { 1.0 } else { -1.0 };
        let luck = (scatter(id) % 100) as f32 / 100.0 - 0.5;
        // The rows behind look between the heads of the one before.
        let between = 0.037 * (row % 2) as f32;
        let turn = side * (0.14 + 0.075 * (place / 2) as f32 + between + 0.012 * luck);
        let far = near + 0.055 * row as f32 + 0.01 * luck;
        let at = round(centre, [far * 1.1, far * 0.9], turn);
        told.person(
            id,
            gestures[n % gestures.len()],
            at,
            toward(at, centre) * 0.85,
        )
    };
    ids.iter().enumerate().map(stand).collect()
}

/// A row of graves, as many as were lost, in the middle of `at`.
pub fn graves(at: Point, count: usize, apart: f32) -> Vec<Prop> {
    let places = grave_places(at, count, apart).into_iter().enumerate();
    places
        .map(|(n, place)| {
            let stone = if n % 2 == 0 {
                "prop_grave_cross"
            } else {
                "prop_grave"
            };
            Prop::kit(stone, place, 0.06 * ((n % 3) as f32 - 1.0))
        })
        .collect()
}

pub fn grave_places(at: Point, count: usize, apart: f32) -> Vec<Point> {
    let middle = count.saturating_sub(1) as f32 / 2.0;
    (0..count)
        .map(|n| [at[0] + (n as f32 - middle) * apart, at[1], at[2]])
        .collect()
}

pub fn eye(at: Point, wide: f32, pitch: f32) -> Eye {
    Eye {
        // The free part of the window is almost square: raised, the houses fill it and not the
        // bare ground in front.
        at: [at[0], at[1] + 0.13 * wide, at[2]],
        wide,
        tall: wide * 0.52,
        pitch: pitch * 0.86,
        yaw: 0.0,
    }
}

pub fn scene(
    props: Vec<Prop>,
    actors: Vec<Actor>,
    names: Vec<(Point, String)>,
    eye: Eye,
    indoors: bool,
) -> Set {
    Set {
        props,
        actors,
        eye,
        indoors,
        names,
    }
}

/// The place a name hangs from, a little before someone's feet.
pub fn under(at: Point) -> Point {
    [at[0], 0.0, at[2] + 0.022]
}

/// The year of a day, as the panels count them.
pub fn year(day: u32) -> String {
    format!("año {}", day / YEAR as u32 + 1)
}
