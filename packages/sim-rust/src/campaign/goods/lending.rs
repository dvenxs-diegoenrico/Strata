//! Whose oven a home without one bakes in: its kin's first, then a friend's.
use super::homes::Thing;
use super::*;
use std::collections::{BTreeMap, BTreeSet};

impl Campaign {
    /// Homes without an oven ask kin first, then friends.
    pub(super) fn lend_ovens(&mut self, world: &World, town: usize) {
        let here = |home: &usize| self.homes[*home].town == town;
        let homes: Vec<usize> = self.active_homes.iter().copied().filter(here).collect();
        let mut guests: BTreeMap<usize, usize> = BTreeMap::new();
        let mut taken: BTreeMap<usize, usize> = BTreeMap::new();
        for &home in &homes {
            if self.has(home, Thing::Oven) {
                continue;
            }
            let lends = |host: usize| {
                host != home
                    && self.homes[host].town == town
                    && self.has(host, Thing::Oven)
                    && taken.get(&host).copied().unwrap_or(0) < rules().lending.guests
            };
            let host = self
                .kin_homes(world, home)
                .into_iter()
                .find(|&host| lends(host))
                .or_else(|| {
                    self.friend_homes(world, home)
                        .into_iter()
                        .find(|&h| lends(h))
                });
            if let Some(host) = host {
                guests.insert(home, host);
                *taken.entry(host).or_default() += 1;
            }
        }
        let all = &mut self.goods.homes.guests;
        all.retain(|&guest, _| self.homes[guest].town != town);
        all.extend(guests);
    }

    /// Homes of the parents, children, brothers and sisters of those who live in one, ascending.
    pub(super) fn kin_homes(&self, world: &World, home: usize) -> BTreeSet<usize> {
        let mut kin = BTreeSet::new();
        for &id in &self.homes[home].members {
            kin.extend(self.lives[id].children.iter().copied());
            for parent in world.people[id].parents.into_iter().flatten() {
                kin.insert(parent);
                kin.extend(self.lives[parent].children.iter().copied());
            }
        }
        kin.into_iter()
            .filter(|&id| world.people[id].died.is_none())
            .map(|id| self.lives[id].household)
            .collect()
    }

    fn friend_homes(&self, world: &World, home: usize) -> BTreeSet<usize> {
        let from = rules().lending.friend_from;
        let likes = |a: usize, b: usize| {
            let opinions = self.lives[a].opinions.iter();
            opinions
                .into_iter()
                .any(|&(id, value)| id == b && value >= from)
        };
        let members = self.homes[home].members.iter().copied();
        members
            .flat_map(|id| self.lives[id].opinions.iter().map(move |one| (id, *one)))
            .filter(|&(_, (_, value))| value >= from)
            .filter(|&(id, (peer, _))| world.people[peer].died.is_none() && likes(peer, id))
            .map(|(_, (peer, _))| self.lives[peer].household)
            .collect()
    }
}
