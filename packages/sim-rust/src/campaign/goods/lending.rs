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
        let (hosts, seekers): (Vec<usize>, Vec<usize>) =
            homes.iter().partition(|&&home| self.has(home, Thing::Oven));
        // Kin first, then friends: the homes each could ask, in order. Both ties go both ways, so
        // the side with fewer homes answers for the two.
        let turned = hosts.len() > seekers.len();
        let few = if turned { &seekers } else { &hosts };
        let kin = guest_first(self.kin_of(world, few), turned);
        let friends = guest_first(self.friends_of(world, few), turned);
        for &home in &seekers {
            let lends = |host: &usize| {
                hosts.binary_search(host).is_ok()
                    && taken.get(host).copied().unwrap_or(0) < rules().lending.guests
            };
            let host = hosts_near(&kin, home)
                .find(lends)
                .or_else(|| hosts_near(&friends, home).find(lends));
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
    pub(in super::super) fn kin_homes<'a>(
        &'a self,
        world: &'a World,
        home: usize,
    ) -> impl Iterator<Item = usize> + 'a {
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

    /// Each home with a friend among those who live in one of these, and which one: both think well
    /// of the other.
    fn friends_of(&self, world: &World, of: &[usize]) -> Vec<(usize, usize)> {
        let from = rules().lending.friend_from;
        let mut pairs = Vec::new();
        for &one in of {
            for &id in &self.homes[one].members {
                for &(peer, value) in &self.lives[id].opinions {
                    let mutual = value >= from && world.people[peer].died.is_none() && {
                        let mut theirs = self.lives[peer].opinions.iter();
                        theirs.any(|&(other, value)| other == id && value >= from)
                    };
                    if mutual {
                        pairs.push((self.lives[peer].household, one));
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }
}

/// Pairs of guest and host, from pairs that may stand the other way.
fn guest_first(mut pairs: Vec<(usize, usize)>, turned: bool) -> Vec<(usize, usize)> {
    if turned {
        for pair in &mut pairs {
            *pair = (pair.1, pair.0);
        }
        pairs.sort_unstable();
    }
    pairs
}

/// The hosts paired with a home, ascending.
fn hosts_near(pairs: &[(usize, usize)], home: usize) -> impl Iterator<Item = usize> + '_ {
    let first = pairs.partition_point(|&(guest, _)| guest < home);
    let theirs = pairs[first..].iter();
    theirs
        .take_while(move |&&(guest, _)| guest == home)
        .map(|&(_, host)| host)
}
