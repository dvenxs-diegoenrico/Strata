//! A town and whoever rules it, as the scenes ask for them.
use std::cmp::Reverse;

use strata_sim::campaign::{Campaign, DwellingState, Event, EventKind, Seat, War};
use strata_sim::demo_world::World;

use super::super::life::Seen;
use crate::kit::figures::Trade;

/// Days a turn of the rule is news.
const FRESH: u32 = 28;

pub struct Reign<'a> {
    pub world: &'a World,
    pub campaign: &'a Campaign,
    pub town: usize,
    pub seat: Seat,
    /// Whoever rules, while they live.
    pub ruler: Option<usize>,
    /// Everyone of the town.
    pub living: Vec<usize>,
    /// The grown ones but the ruler, in an order that mixes them and does not change.
    pub grown: Vec<usize>,
    /// The three interest groups of the council: owners, people and faithful, without the ruler.
    pub groups: [Vec<usize>; 3],
    /// How the island builds and what season it is.
    pub host: Seen<'a>,
    /// The minute of the day, by the sky: for the scenes that follow the hours.
    pub minute: u16,
}

impl<'a> Reign<'a> {
    pub fn of(world: &'a World, town: usize) -> Option<Self> {
        let campaign = world.campaign()?;
        let seat = campaign.seat(town)?;
        let living: Vec<usize> = world.residents(town).collect();
        let ruler = Some(seat.ruler).filter(|&id| world.person(id).died.is_none());
        let mix = |ids: &mut Vec<usize>| {
            ids.retain(|&id| Some(id) != ruler);
            ids.sort_by_key(|&id| (crate::relief::scatter(id * 31 + 7), id));
        };
        let mut grown: Vec<usize> = living.clone();
        grown.retain(|&id| world.person(id).age(world.month()) >= 16);
        mix(&mut grown);
        let mut groups = campaign.grouping(world, town);
        groups.iter_mut().for_each(mix);
        Some(Self {
            world,
            campaign,
            town,
            seat,
            ruler,
            grown,
            groups,
            host: Seen::of(world, living.first().copied().unwrap_or(seat.ruler))?,
            living,
            minute: 600,
        })
    }

    pub fn age(&self, id: usize) -> u32 {
        self.world.person(id).age(self.world.month())
    }

    /// How firm the chair is, 0 to 3: over the marks at which the council lets a ruler decree,
    /// asks for a vote or for everyone's.
    pub fn firm(&self) -> u8 {
        match self.seat.legitimacy {
            751.. => 3,
            401.. => 2,
            200.. => 1,
            _ => 0,
        }
    }

    /// Whether the rule has just begun.
    pub fn begun(&self) -> bool {
        self.ruler.is_some() && self.campaign.day().saturating_sub(self.seat.since_day) < FRESH
    }

    /// The last thing of a kind that happened in the town, while it is news.
    pub fn latest(&self, kind: EventKind) -> Option<&'a Event> {
        let today = self.campaign.day();
        self.campaign
            .events()
            .rev()
            .take_while(|event| today.saturating_sub(event.day) < FRESH)
            .find(|event| event.kind == kind && event.town == Some(self.town))
    }

    /// The war the town is in, and with whom.
    pub fn war(&self) -> Option<(War, usize)> {
        self.campaign.wars().iter().find_map(|war| {
            let other = match self.town {
                town if war.attacker == town => war.defender,
                town if war.defender == town => war.attacker,
                _ => return None,
            };
            Some((*war, other))
        })
    }

    /// The towns with someone who rules them, by how much there is between them and this one,
    /// good or bad: the town, who rules it and how they get on.
    pub fn neighbours(&self) -> Vec<(usize, usize, i32)> {
        let mut out: Vec<_> = (0..self.world.town_count())
            .filter(|&other| other != self.town)
            .filter_map(|other| {
                let ruler = self.campaign.seat(other)?.ruler;
                let there = self.world.person(ruler).died.is_none() && Some(ruler) != self.ruler;
                there.then(|| (other, ruler, self.campaign.relation(self.town, other)))
            })
            .collect();
        out.sort_by_key(|&(other, _, relation)| (Reverse(relation.abs()), other));
        out
    }

    /// The houses that are not whole: how each is and in how many days it will be done.
    pub fn works(&self) -> Vec<(DwellingState, u32)> {
        let today = self.campaign.day();
        let mut out: Vec<_> = self
            .campaign
            .dwellings(self.town)
            .iter()
            .map(|home| (home.state(today), home.finished.saturating_sub(today)))
            .filter(|(state, _)| matches!(state, DwellingState::Works { .. } | DwellingState::Ruin))
            .collect();
        // What is going up first, the nearest to done before the rest.
        out.sort_by_key(|&(state, left)| (matches!(state, DwellingState::Ruin), left));
        out
    }

    /// The island's last month of trade, where it is kept.
    fn eaten(&self) -> Option<u64> {
        let month = self.campaign.economy_series().last()?;
        Some(month.demand[self.town]).filter(|&eaten| eaten > 0)
    }

    /// The days the town's grain lasts.
    pub fn grain_days(&self) -> Option<u64> {
        let grain = u64::from(self.world.towns()[self.town].grain);
        Some(grain * 28 / self.eaten()?)
    }

    /// The days the part held back for a bad year lasts.
    pub fn reserve_days(&self) -> Option<u64> {
        let held = u64::from(self.campaign.posito_grain(self.town));
        let eaten = self.eaten()?;
        self.campaign.posito_enabled().then_some(held * 28 / eaten)
    }

    /// How full the town's chest is, 0 to 3, by the coins there are for each neighbour.
    pub fn chest(&self) -> u8 {
        let coins = self.campaign.treasury(self.town);
        match (coins, coins / self.living.len().max(1) as u64) {
            (0, _) => 0,
            (_, 0..=4) => 1,
            (_, 5..=19) => 2,
            _ => 3,
        }
    }

    /// What has pushed the street against the ruler the most.
    pub fn grudge(&self) -> Option<&'static str> {
        let parts = self.campaign.unrest_parts(self.town);
        [
            (parts.hunger, "el hambre"),
            (parts.levy, "los gravámenes"),
            (parts.gap, "la distancia entre ricos y pobres"),
            (parts.grievance, "los agravios"),
            (parts.debt, "las deudas"),
            (parts.era, "los cambios de la época"),
        ]
        .into_iter()
        .filter(|&(push, _)| push > 0)
        .max_by_key(|&(push, _)| push)
        .map(|(_, name)| name)
    }

    /// The grown ones of a trade first and then the rest.
    pub fn best_at(&self, trade: Trade) -> impl Iterator<Item = usize> + '_ {
        let of = move |fits: bool| {
            let ids = self.grown.iter().copied();
            ids.filter(move |&id| (self.host.trade(id) == trade) == fits)
        };
        of(true).chain(of(false))
    }
}
