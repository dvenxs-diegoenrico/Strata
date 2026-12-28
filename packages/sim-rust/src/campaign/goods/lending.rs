//! Whose oven a home without one bakes in: its kin's first, then a friend's.
use super::homes::Thing;
use super::*;
use std::collections::BTreeMap;

impl Campaign {
    /// Homes without an oven ask kin first, then friends.
    pub(super) fn lend_ovens(&mut self, world: &World, town: usize) {
        let here = |home: &usize| self.homes[*home].town == town;
        let homes: Vec<usize> = self.active_homes.iter().copied().filter(here).collect();
        let mut guests: BTreeMap<usize, usize> = BTreeMap::new();
        let mut taken: BTreeMap<usize, usize> = BTreeMap::new();
        let hosts = homes.iter().copied();
        let hosts: Vec<usize> = hosts.filter(|&home| self.has(home, Thing::Oven)).collect();
        let kin = self.kin_of(world, &hosts);
        for &home in homes.iter().filter(|_| !hosts.is_empty()) {
            if self.has(home, Thing::Oven) {
                continue;
            }
            let lends = |host: usize| {
                host != home
                    && self.homes[host].town == town
                    && self.has(host, Thing::Oven)
                    && taken.get(&host).copied().unwrap_or(0) < rules().lending.guests
            };
            let first = kin.partition_point(|&(guest, _)| guest < home);
            let theirs = kin[first..].iter().take_while(|&&(guest, _)| guest == home);
            let host = theirs
                .map(|&(_, host)| host)
                .find(|&host| lends(host))
                .or_else(|| self.friend_who_lends(world, home, lends));
            if let Some(host) = host {
                guests.insert(home, host);
                *taken.entry(host).or_default() += 1;
            }
        }
        let all = &mut self.goods.homes.guests;
        all.retain(|&guest, _| self.homes[guest].town != town);
        all.extend(guests);
    }

    /// Each home with somebody of the family of those who live in one of these, and which one. Family
    /// goes both ways, so asking the few saves asking everybody.
    pub(super) fn kin_of(&self, world: &World, of: &[usize]) -> Vec<(usize, usize)> {
        let pairs = of.iter();
        let mut pairs: Vec<(usize, usize)> = pairs
            .flat_map(|&one| self.kin_homes(world, one).map(move |kin| (kin, one)))
            .collect();
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }

    /// Homes of the parents, children, brothers and sisters of those who live in one. The same home
    /// can come more than once.
    fn kin_homes<'a>(&'a self, world: &'a World, home: usize) -> impl Iterator<Item = usize> + 'a {
        let members = self.homes[home].members.iter();
        let kin = members.flat_map(|&id| {
            let parents = world.people[id].parents.into_iter().flatten();
            let theirs = parents.flat_map(|parent| {
                std::iter::once(parent).chain(self.lives[parent].children.iter().copied())
            });
            self.lives[id].children.iter().copied().chain(theirs)
        });
        kin.filter(|&id| world.people[id].died.is_none())
            .map(|id| self.lives[id].household)
    }

    /// The first home that lends its oven among those of friends, who both think well of the other.
    fn friend_who_lends(
        &self,
        world: &World,
        home: usize,
        lends: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let from = rules().lending.friend_from;
        let likes = |a: usize, b: usize| {
            let mut opinions = self.lives[a].opinions.iter();
            opinions.any(|&(id, value)| id == b && value >= from)
        };
        let members = self.homes[home].members.iter();
        members
            .flat_map(|&id| self.lives[id].opinions.iter().map(move |one| (id, *one)))
            .filter(|&(_, (_, value))| value >= from)
            .filter(|&(_, (peer, _))| {
                world.people[peer].died.is_none() && lends(self.lives[peer].household)
            })
            .filter(|&(id, (peer, _))| likes(peer, id))
            .map(|(_, (peer, _))| self.lives[peer].household)
            .min()
    }
}
