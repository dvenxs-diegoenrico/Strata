//! What the panels tell of the way from the field to the table. Nothing here writes state.
use super::*;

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
    pub fn bread_ways(&self, town: usize) -> BreadWays {
        let mut ways = BreadWays::default();
        for &home in &self.active_homes {
            if self.homes[home].town != town || self.homes[home].members.is_empty() {
                continue;
            }
            let way = if self.order(home) == Order::Bread {
                if self.bought_in_shop(home) {
                    &mut ways.town_oven
                } else {
                    &mut ways.neighbour
                }
            } else {
                match self.bakes_in(home) {
                    Some(host) if host == home => &mut ways.own_oven,
                    Some(_) => &mut ways.lent_oven,
                    None => &mut ways.boiled,
                }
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
