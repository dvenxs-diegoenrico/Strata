//! What can be asked about the people a town tells of. Read only.
use super::*;

/// How a story stands among the people of its town, of the age to have heard it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FameSaid {
    pub of: u32,
    pub hold: u32,
    /// Those who lived there then.
    pub lived: u32,
    /// The number in the middle of those they hold.
    pub figure: u32,
    pub least: u32,
    pub most: u32,
}

impl FameSaid {
    pub(super) fn hardly_any(&self) -> bool {
        self.hold * 1_000 < self.of * rules().tells.held_below || self.hold == 0
    }
}

impl Campaign {
    pub fn fame_enabled(&self) -> bool {
        self.fames.on
    }

    pub fn fame_totals(&self) -> FameTotals {
        self.fames.totals
    }

    /// Those a town tells of, in the order it began to.
    pub fn fames(&self, town: usize) -> impl Iterator<Item = &Fame> {
        self.fames.told.iter().filter(move |fame| fame.town == town)
    }

    /// What somebody holds of those stories, lived or told, wherever they live now.
    pub fn fame_told(&self, person: usize) -> impl Iterator<Item = &Heard> {
        let held = self.fames.held.get(&person).into_iter().flatten();
        held.filter(|heard| heard.strength >= rules().tells.least)
    }

    /// What is told of somebody: the first of it if there are several.
    pub fn fame_of(&self, person: usize) -> Option<&Fame> {
        self.fames.told.iter().find(|fame| fame.person == person)
    }

    pub fn fame_said(&self, world: &World, fame: &Fame) -> FameSaid {
        let mut said = FameSaid::default();
        let mut figures = Vec::new();
        for id in world.residents(fame.town) {
            if world.people[id].age(world.month) < rules().tells.from_age {
                continue;
            }
            said.of += 1;
            if let Some(heard) = self.told_of(id, fame.event) {
                said.hold += 1;
                said.lived += u32::from(heard.lived);
                figures.push(heard.figure(&fame.fact));
            }
        }
        figures.sort_unstable();
        if let (Some(&least), Some(&most)) = (figures.first(), figures.last()) {
            (said.least, said.most) = (least, most);
            said.figure = figures[figures.len() / 2];
        }
        said
    }

    /// All of it as numbers, for the digest of a save. Nothing without the layer.
    pub(crate) fn what_is_told(&self) -> Vec<u32> {
        let some = |value: Option<usize>| value.map_or(u32::MAX, |value| value as u32);
        let trade = |rank: Option<(u8, u8)>| {
            rank.map_or(u32::MAX, |(track, rank)| {
                u32::from(track) << 8 | u32::from(rank)
            })
        };
        let mut out = Vec::new();
        for (&(town, person), deeds) in &self.fames.deeds {
            let Deeds {
                master,
                rank,
                meals,
                thefts,
                ruled,
                starved,
                risings,
                behind,
                spent,
            } = deeds;
            out.extend([town as u32, person as u32, *master, *meals, *thefts]);
            out.extend([*ruled, *starved, *risings]);
            out.push(trade(*rank));
            out.extend(behind.iter().map(|&event| some(event)));
            out.extend(spent);
        }
        for fame in &self.fames.told {
            out.extend([fame.town as u32, fame.kind as u32, fame.person as u32]);
            out.extend([fame.event as u32, fame.since, fame.fact.unit as u32]);
            out.extend([fame.fact.number, fame.fact.weight, some(fame.fact.event)]);
            out.push(trade(fame.fact.rank));
        }
        for (&person, list) in &self.fames.held {
            for heard in list {
                out.extend([person as u32, heard.event as u32, u32::from(heard.lived)]);
                out.extend([
                    some(heard.from),
                    u32::from(heard.told),
                    u32::from(heard.strength),
                ]);
            }
        }
        out
    }
}
