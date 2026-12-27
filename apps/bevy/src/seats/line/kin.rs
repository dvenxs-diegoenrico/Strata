//! A family as its scenes ask for it: everyone who comes from one person, generation by
//! generation, and where each stands on the hill.
use std::cmp::Reverse;

use strata_sim::campaign::Campaign;
use strata_sim::demo_world::World;
use strata_sim::reports;

use super::super::life::{Seen, FRESH};
use super::Scene;

/// How many of a generation are seen on its step.
pub const ACROSS: usize = 9;
/// Between one person and the next.
const APART: f32 = 0.125;

/// Someone on the hill.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub id: usize,
    pub x: f32,
    /// Their father or mother among those of the step above.
    pub parent: Option<usize>,
}

pub struct Kin<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub root: usize,
    /// Who the player follows, if they are of the family.
    pub own: Option<usize>,
    /// Those seen of each generation, the first one first.
    pub rows: Vec<Vec<Spot>>,
    /// How many each generation has had, and how many of them live.
    pub counts: Vec<(usize, usize)>,
    /// The living from the oldest to the youngest.
    pub living: Vec<usize>,
    /// The dead, the last to go first.
    pub dead: Vec<usize>,
    /// Everybody, each after whoever they come from, with that one's place in this list.
    line: Vec<(usize, usize)>,
    /// How the island is now: its season and its era.
    pub host: Seen<'a>,
}

impl<'a> Kin<'a> {
    pub fn of(world: &'a World, root: usize) -> Option<Self> {
        let campaign = world.campaign()?;
        world.try_person(root)?;
        let index = reports::children_index(world);
        // Whoever is reached twice, a child of cousins, belongs to the older generation.
        let mut found = vec![false; index.len()];
        found[root] = true;
        let mut line = vec![(root, 0)];
        let mut starts = vec![0];
        let mut from = 0;
        while from < line.len() {
            let to = line.len();
            for at in from..to {
                for &child in &index[line[at].0] {
                    if !std::mem::replace(&mut found[child], true) {
                        line.push((child, at));
                    }
                }
            }
            from = to;
            starts.push(to);
        }
        let alive = |id: usize| world.person(id).died.is_none();
        // What of the family goes through each: whoever is followed, how far down it reaches, how
        // many live, how many there were.
        let mut weight: Vec<(bool, u32, u32, u32)> = line
            .iter()
            .map(|&(id, _)| (Some(id) == campaign.followed(), 0, u32::from(alive(id)), 1))
            .collect();
        for at in (1..line.len()).rev() {
            let (own, deep, live, all) = weight[at];
            let above = &mut weight[line[at].1];
            *above = (
                above.0 | own,
                above.1.max(deep + 1),
                above.2 + live,
                above.3 + all,
            );
        }
        let mut rows: Vec<Vec<Spot>> = Vec::new();
        let mut counts = Vec::new();
        // The places in `line` of those seen in the row above.
        let mut above: Vec<usize> = Vec::new();
        for bounds in starts.windows(2) {
            let row = bounds[0]..bounds[1];
            let ids = line[row.clone()].iter();
            counts.push((row.len(), ids.filter(|(id, _)| alive(*id)).count()));
            let parent = |at: usize| above.iter().position(|&up| up == line[at].1);
            let mut seen: Vec<usize> = row
                .filter(|&at| rows.is_empty() || parent(at).is_some())
                .collect();
            // The first child of each before anybody's second, so that every branch goes on.
            seen.sort_by_key(|&at| (line[at].1, Reverse(weight[at]), line[at].0));
            let mut ranked: Vec<(bool, usize, usize)> = Vec::new();
            for (n, &at) in seen.iter().enumerate() {
                let next = n > 0 && line[seen[n - 1]].1 == line[at].1;
                let rank = if next { ranked[n - 1].1 + 1 } else { 0 };
                ranked.push((!weight[at].0, rank, at));
            }
            ranked.sort_by_key(|&(other, rank, at)| (other, rank, Reverse(weight[at]), at));
            ranked.truncate(ACROSS);
            let mut seen: Vec<usize> = ranked.into_iter().map(|(.., at)| at).collect();
            // Brothers and sisters together, under the one they come from: no two paths cross.
            seen.sort_by_key(|&at| (parent(at), world.person(line[at].0).born, line[at].0));
            let middle = seen.len().saturating_sub(1) as f32 / 2.0;
            let first = rows.is_empty();
            rows.push(
                seen.iter()
                    .enumerate()
                    .map(|(n, &at)| Spot {
                        id: line[at].0,
                        x: (n as f32 - middle) * APART,
                        parent: parent(at).filter(|_| !first),
                    })
                    .collect(),
            );
            above = seen;
        }
        let mut living: Vec<usize> = line.iter().map(|&(id, _)| id).collect();
        let mut dead = living.clone();
        living.retain(|&id| alive(id));
        living.sort_by_key(|&id| (world.person(id).born, id));
        dead.retain(|&id| !alive(id));
        let gone = |id: usize| campaign.life(id).and_then(|life| life.died_day);
        dead.sort_by_key(|&id| (Reverse(gone(id)), id));
        let host = Seen::of(world, living.first().copied().unwrap_or(root))?;
        Some(Self {
            world,
            campaign,
            root,
            own: campaign.followed().filter(|&id| found[id]),
            rows,
            counts,
            living,
            dead,
            line,
            host,
        })
    }

    pub fn age(&self, id: usize) -> u32 {
        self.world.person(id).age(self.world.month())
    }

    pub fn alive(&self, id: usize) -> bool {
        self.world.person(id).died.is_none()
    }

    /// The newest generation with someone alive, or the last there was.
    pub fn newest(&self) -> usize {
        let living = self.counts.iter().rposition(|&(_, alive)| alive > 0);
        living.unwrap_or(self.rows.len() - 1)
    }

    /// Whether they died in the last year.
    pub fn lately(&self, id: usize) -> bool {
        self.world
            .person(id)
            .died
            .is_some_and(|month| self.world.month().saturating_sub(month) < 12)
    }

    /// The households with someone of the family, the richest first, each with the oldest of
    /// the family who lives there.
    pub fn households(&self) -> Vec<(usize, usize)> {
        let mut homes: Vec<(usize, usize)> = Vec::new();
        for &id in &self.living {
            if let Some(life) = self.campaign.life(id) {
                if homes.iter().all(|(home, _)| *home != life.household) {
                    homes.push((life.household, id));
                }
            }
        }
        let coins = |home: usize| self.campaign.household(home).map_or(0, |home| home.coins);
        homes.sort_by_key(|&(home, id)| (Reverse(coins(home)), id));
        homes
    }

    /// Whoever of the family a scene of these days is about, if there is one.
    pub fn news(&self, scene: Scene) -> Option<Seen<'a>> {
        let today = self.campaign.day() as i32;
        let life = |id: usize| self.campaign.life(id);
        let id = match scene {
            Scene::Farewell => self.dead.first().copied().filter(|&id| {
                life(id)
                    .and_then(|life| life.died_day)
                    .is_some_and(|day| today - day as i32 <= FRESH as i32)
            })?,
            Scene::Birth => {
                let &child = self.living.last()?;
                if today - life(child)?.born_day > FRESH as i32 {
                    return None;
                }
                let &(_, above) = self.line.iter().find(|(id, _)| *id == child)?;
                Some(self.line[above].0).filter(|&id| id != child && self.alive(id))?
            }
            Scene::Wedding => {
                let fits = |id: &usize| self.world.person(*id).partner.is_some();
                let wed =
                    |&id: &usize| Seen::of(self.world, id).is_some_and(|seen| seen.just_married());
                self.living.iter().copied().filter(fits).find(wed)?
            }
            _ => return None,
        };
        let seen = Seen::of(self.world, id)?;
        // A mother can have a younger one still: the scene is about the one it says.
        (scene != Scene::Birth || seen.newborn().is_some()).then_some(seen)
    }
}
