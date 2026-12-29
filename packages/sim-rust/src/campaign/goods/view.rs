//! What the panels tell of the way from the field to the table. Nothing here writes state.
use super::*;

/// How a home gets its bread.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BreadWay {
    /// Grain boiled at home, without bread.
    Boiled,
    OwnOven,
    /// In the oven of family or friends.
    LentOven,
    /// From a neighbour who bakes for the street.
    Neighbour,
    TownOven,
}

/// Something being built: a workshop of the town, or an oven or a hand mill for a home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Raising {
    /// Days of work left, of how many.
    pub left: u32,
    pub of: u32,
    /// Whoever knows how, and those who help.
    pub builder: usize,
    pub helpers: Vec<usize>,
}

/// How the homes of a town get their bread this month, in homes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BreadWays {
    /// Grain boiled at home, without bread.
    pub boiled: u32,
    pub own_oven: u32,
    /// In the oven of family or friends.
    pub lent_oven: u32,
    /// From a neighbour who bakes for the street.
    pub neighbour: u32,
    pub town_oven: u32,
}

impl Campaign {
    /// How a home gets its bread this month.
    pub fn bread_way(&self, home: usize) -> BreadWay {
        if self.order(home) == Order::Bread {
            return if self.bought_in_shop(home) {
                BreadWay::TownOven
            } else {
                BreadWay::Neighbour
            };
        }
        match self.bakes_in(home) {
            Some(host) if host == home => BreadWay::OwnOven,
            Some(_) => BreadWay::LentOven,
            None => BreadWay::Boiled,
        }
    }

    /// The homes that bake in this one's oven, in ascending order.
    pub fn oven_guests(&self, household: usize) -> Vec<usize> {
        let guests = self.goods.homes.guests.keys().copied();
        guests
            .filter(|&guest| guest != household && self.bakes_in(guest) == Some(household))
            .collect()
    }

    pub fn bread_ways(&self, town: usize) -> BreadWays {
        let mut ways = BreadWays::default();
        for &home in &self.active_homes {
            if self.homes[home].town != town || self.homes[home].members.is_empty() {
                continue;
            }
            let way = match self.bread_way(home) {
                BreadWay::Boiled => &mut ways.boiled,
                BreadWay::OwnOven => &mut ways.own_oven,
                BreadWay::LentOven => &mut ways.lent_oven,
                BreadWay::Neighbour => &mut ways.neighbour,
                BreadWay::TownOven => &mut ways.town_oven,
            };
            *way += 1;
        }
        ways
    }

    /// Spanish names of what a town must still learn for its next step; empty on the last.
    pub fn goods_needs(&self, town: usize) -> Vec<&'static str> {
        let held = self.techniques(town);
        let next = self.goods.places[town].step as usize + 1;
        let needs = rules().steps.iter().take(next + 1).flat_map(|s| &s.needs);
        needs
            .filter(|id| !held.contains(&id.as_str()))
            .filter_map(|id| discovery_view::technique_label(id))
            .collect()
    }

    /// The news of a town's first oven and of the first neighbour who baked for others.
    pub fn goods_firsts(&self, town: usize) -> [Option<usize>; 2] {
        [
            self.goods.homes.first_told[town],
            self.goods.neighbours.first[town],
        ]
    }

    /// Whether a town is building a workshop of a kind.
    pub fn building_shop(&self, town: usize, kind: WorkshopKind) -> bool {
        let mut sites = self.goods.shops.sites.iter();
        sites.any(|site| site.town == town && site.kind == kind)
    }

    /// Whether a workshop is at work today: open, allowed and with somebody in it.
    pub fn shop_works(&self, town: usize, kind: WorkshopKind) -> bool {
        self.working(town, kind).is_some()
    }
}
