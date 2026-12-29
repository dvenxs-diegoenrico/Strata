//! Hamlets (aldeas, `data/world/hamlets.json`). A town's housing was fixed at its founding, and a
//! town that reaches it stops having children: the island could never hold more people than its
//! first five towns were laid out for. Villages have always answered crowding the same way: some
//! households clear land a walk away and build there.
//!
//! A town that stays crowded (people at `crowdedPercent` of its housing) for `crowdedMonths`
//! founds a hamlet on the most fertile free tile of its own territory, `minDistance` to
//! `maxDistance` tiles from its centre and at least `minDistance` from its other hamlets. The
//! founders are its poorest households that can pay `costPerHousehold`; they pay the town firm
//! for clearing the land (coins move, none vanish). The hamlet adds `places` to the town's
//! housing and its cleared land adds to the town's harvest (more on a fertile tile). It stays part of the town: same market, treasury and council. No dice are rolled.
//!
//! Switched on per game (`CampaignOptions::hamlets`, layout-2 extra flag 12), so earlier saves
//! replay as they did.
use super::*;
use crate::terrain::{hex_distance, Freshwater};
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    crowded_percent: u32,
    crowded_months: u32,
    max_per_town: usize,
    places: u32,
    min_households: usize,
    max_households: usize,
    cost_per_household: u64,
    harvest_base: u32,
    fertility_per_point: u32,
    min_distance: i32,
    max_distance: i32,
    names: Vec<String>,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/hamlets.json"))
                .expect("Strata hamlet data");
        assert!(
            (1..=100).contains(&rules.crowded_percent)
                && rules.crowded_months > 0
                && rules.places > 0
                && rules.fertility_per_point > 0
                && (1..=rules.max_households).contains(&rules.min_households)
                && (1..=rules.max_distance).contains(&rules.min_distance)
                && rules.names.len() >= TOWN_COUNT * rules.max_per_town,
            "hamlet data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// A hamlet founded by a town.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hamlet {
    /// The town it belongs to.
    pub town: usize,
    /// Its tile on the map.
    pub tile: usize,
    pub founded_day: u32,
    pub name: &'static str,
    /// Households that founded it, and the housing places it added to the town.
    pub households: u32,
    pub places: u32,
    /// Percent its cleared land adds to the town's harvest.
    pub harvest_percent: u32,
    /// Its founding in the chronicle.
    pub event: usize,
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HamletTotals {
    pub founded: u32,
    /// Coins the founders paid the town firms for clearing land.
    pub paid: u64,
    /// Months a crowded town wanted a hamlet and had no free land, or too few who could pay.
    pub no_land: u32,
    pub no_founders: u32,
}

/// A town may found this many hamlets, and must stay crowded this many months to found one.
pub(super) fn limits() -> (usize, u32) {
    (rules().max_per_town, rules().crowded_months)
}

impl Campaign {
    pub fn hamlets_enabled(&self) -> bool {
        self.hamlets_on
    }

    /// Every hamlet, in order of founding.
    pub fn hamlets(&self) -> &[Hamlet] {
        &self.hamlets
    }

    /// Percent the hamlets of a town add to its harvest (0 without the layer).
    pub(super) fn hamlet_harvest(&self, town: usize) -> u32 {
        self.hamlets
            .iter()
            .filter(|hamlet| hamlet.town == town)
            .map(|hamlet| hamlet.harvest_percent)
            .sum()
    }

    pub fn hamlet_totals(&self) -> HamletTotals {
        self.hamlet_totals
    }

    /// The best free tile for a new hamlet of `town`, if its territory has one.
    fn hamlet_site(&self, town: usize) -> Option<usize> {
        let rule = rules();
        let terrain = &self.terrain;
        let centre = terrain.towns.get(town)?.tile;
        let width = terrain.width;
        let taken = |tile: usize| {
            self.works().iter().any(|work| work.tile == tile)
                || terrain.towns.iter().any(|site| site.tile == tile)
                || self
                    .hamlets
                    .iter()
                    .any(|hamlet| hex_distance(hamlet.tile, tile, width) < rule.min_distance)
        };
        (0..terrain.tiles.len())
            .filter(|&index| {
                let tile = &terrain.tiles[index];
                let far = hex_distance(centre, index, width);
                usize::from(tile.town) == town + 1
                    && !tile.is_sea()
                    && tile.biome > 2
                    && tile.freshwater == Freshwater::None
                    && (rule.min_distance..=rule.max_distance).contains(&far)
                    && !taken(index)
            })
            // Most fertile first; the lowest tile number breaks ties, so the choice is stable.
            .max_by_key(|&index| (terrain.tiles[index].fertility, std::cmp::Reverse(index)))
    }

    pub(super) fn monthly_hamlets(&mut self, world: &mut World) {
        if !self.hamlets_on {
            return;
        }
        let rule = rules();
        let cost_per_household = self.indexed(rule.cost_per_household);
        for town in 0..self.town_count {
            let place = &world.towns[town];
            let crowded = place.population > 0
                && u64::from(place.population) * 100
                    >= u64::from(place.capacity) * u64::from(rule.crowded_percent);
            if !crowded {
                self.crowded_months[town] = 0;
                continue;
            }
            self.crowded_months[town] += 1;
            let own = self.hamlets.iter().filter(|h| h.town == town).count();
            if self.crowded_months[town] < rule.crowded_months || own >= rule.max_per_town {
                continue;
            }
            let Some(tile) = self.hamlet_site(town) else {
                self.hamlet_totals.no_land += 1;
                continue;
            };
            // The poorest households that can pay go: those with least to lose in the town.
            let mut founders: Vec<usize> = self
                .active_homes
                .iter()
                .copied()
                .filter(|&id| {
                    let home = &self.homes[id];
                    home.town == town
                        && !home.members.is_empty()
                        && self.purse(id) >= cost_per_household
                })
                .collect();
            founders.sort_by_key(|&home| (self.purse(home), home));
            founders.truncate(rule.max_households);
            if founders.len() < rule.min_households {
                self.hamlet_totals.no_founders += 1;
                continue;
            }
            for &home in &founders {
                self.homes[home].coins -= cost_per_household;
                self.markets[town].firm += cost_per_household;
                self.hamlet_totals.paid += cost_per_household;
            }
            let heads: Vec<usize> = founders
                .iter()
                .filter_map(|&home| self.homes[home].members.first().copied())
                .collect();
            let name = rule.names[self.hamlets.len() % rule.names.len()].as_str();
            let text = format!(
                "{} familias de {} fundaron la aldea de {name}.",
                founders.len(),
                TOWN_NAMES[town]
            );
            let event = self.event_add(EventKind::Hamlet, Some(town), &heads, None, text.clone());
            world.log(text);
            world.towns[town].capacity += rule.places;
            self.hamlets.push(Hamlet {
                town,
                tile,
                founded_day: self.day,
                name,
                households: founders.len() as u32,
                places: rule.places,
                harvest_percent: rule.harvest_base
                    + u32::from(self.terrain.tiles[tile].fertility) / rule.fertility_per_point,
                event,
            });
            self.hamlet_totals.founded += 1;
            self.crowded_months[town] = 0;
            self.scene_hamlet(town, own as u8 + 1, founders.len());
            self.hamlet_houses(world, town, &founders);
        }
    }
}
