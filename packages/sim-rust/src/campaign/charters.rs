//! Town charters (`data/world/charters.json`): a hamlet becomes a town. A town may found only so
//! many hamlets; once it has them all and stays crowded, its oldest hamlet takes a free town slot
//! (`MAX_TOWNS`) and governs itself from then on.
//!
//! What goes with it, so nothing is made or lost:
//! - its people: `sharePermille` of the parent's, the households that founded it first and then
//!   one in every few from each level of wealth (a town of only the poor cannot pay wages);
//! - by head, a share of the parent's market grain, firm coins, treasury and granary reserve;
//! - its land: the tiles of the parent's territory nearer to it than to the parent's centre
//!   (`Terrain::split_town`), and with them the harvest the hamlet used to add to the parent;
//! - the hamlet's housing places leave the parent, and the new town has room for
//!   `capacityPercent` of the people who went: it can lay out streets a hamlet could not;
//! - what the parent knows (techniques, readers' milestones), its trait, its island and its sky.
//!
//! The new town starts without a ruler, council or guilds; the layers that give a town those
//! find it empty and fill it as they did for the founding towns. No dice are rolled.
//!
//! Switched on per game (`CampaignOptions::charters`, layout-2 extra flag 17, needs hamlets), so
//! earlier saves replay as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    min_hamlet_years: u32,
    min_parent_people: u32,
    share_permille: u32,
    capacity_percent: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../data/world/charters.json"))
                .expect("Strata charter data");
        assert!(
            rules.capacity_percent >= 100 && (1..=500).contains(&rules.share_permille),
            "charter data out of range"
        );
        let _ = &rules.note;
        rules
    })
}

/// A hamlet that became a town.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Charter {
    /// The new town's number and the town it left.
    pub town: usize,
    pub parent: usize,
    pub day: u32,
    /// The name it had as a hamlet; as a town it is `TOWN_NAMES[town]`.
    pub hamlet: &'static str,
    pub tile: usize,
    /// People who went with it.
    pub people: u32,
    pub event: usize,
}

/// Totals over the game.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CharterTotals {
    pub chartered: u32,
    pub people: u32,
    /// Coins (firm and treasury) and grain that left the parents with them.
    pub coins: u64,
    pub grain: u64,
}

impl Campaign {
    pub fn charters_enabled(&self) -> bool {
        self.charters_on
    }

    /// The hamlets that became towns, in order.
    pub fn charters(&self) -> &[Charter] {
        &self.charters
    }

    pub fn charter_totals(&self) -> CharterTotals {
        self.charter_totals
    }

    /// The town a promoted town left, `None` for a founding town.
    pub fn parent_town(&self, town: usize) -> Option<usize> {
        self.town_parent[town]
    }

    /// The founding town a town descends from (itself, for a founding town). A town and the
    /// towns chartered out of it form one district.
    pub fn district(&self, town: usize) -> usize {
        let mut root = town;
        while let Some(parent) = self.town_parent[root] {
            root = parent;
        }
        root
    }

    pub(super) fn monthly_charters(&mut self, world: &mut World) {
        if !self.charters_on {
            return;
        }
        let rule = rules();
        let (max_hamlets, crowded_months) = hamlets::limits();
        // Towns chartered this month wait for next month to be parents themselves.
        for parent in 0..self.town_count {
            if self.town_count == MAX_TOWNS {
                return;
            }
            let own: Vec<usize> = (0..self.hamlets.len())
                .filter(|&i| self.hamlets[i].town == parent)
                .collect();
            let Some(&oldest) = own.first() else { continue };
            let old_enough = self.day
                >= self.hamlets[oldest].founded_day + rule.min_hamlet_years * DAYS_PER_YEAR;
            if own.len() < max_hamlets
                || self.crowded_months[parent] < crowded_months
                || !old_enough
                || world.towns[parent].population < rule.min_parent_people
            {
                continue;
            }
            self.charter(world, parent, oldest);
        }
    }

    /// Moves a household to another town, as a migration does, without a chronicle entry.
    pub(super) fn rehome(&mut self, world: &mut World, home: usize, destination: usize) -> u32 {
        let origin = self.homes[home].town;
        let members = self.homes[home].members.clone();
        self.homes[home].town = destination;
        self.moments.left_town(home);
        self.leave_shops(home, origin);
        world.towns[origin].population -= members.len() as u32;
        world.towns[destination].population += members.len() as u32;
        for &id in &members {
            world.people[id].town = destination;
            self.leave_field(id);
            if self.lives[id].practitioner {
                self.practitioners[origin] -= 1;
                self.practitioners[destination] += 1;
            }
        }
        members.len() as u32
    }

    fn charter(&mut self, world: &mut World, parent: usize, hamlet_index: usize) {
        let rule = rules();
        let hamlet = self.hamlets.remove(hamlet_index);
        let place = 1 + self.hamlets[..hamlet_index]
            .iter()
            .filter(|h| h.town == parent)
            .count() as u8;
        let before = world.towns[parent].population;

        // The land and the slot.
        let town = self.terrain.split_town(parent, hamlet.tile);
        debug_assert_eq!(town, self.town_count);
        self.town_count += 1;
        self.town_parent[town] = Some(parent);
        self.town_island[town] = self.town_island[parent];
        self.trait_ids[town] = self.trait_ids[parent];
        let water = self.terrain.water_access(hamlet.tile).unwrap_or_default();
        self.weather.found_town(parent, town, water);
        if let Some(discovery) = self.discovery.as_mut() {
            discovery.found_town(parent, town);
        }
        let places = hamlet.places.min(world.towns[parent].capacity);
        world.towns[parent].capacity -= places;
        world.towns[town].weather = world.towns[parent].weather;
        world.towns[town].order = None;
        world.towns[town].shortage = 0;

        // The people: the founders' households first, then one household in every few from
        // each level of wealth, never the ruler's own. A town of only the poor cannot pay wages.
        let ruler_home = self
            .seat(parent)
            .map(|seat| self.lives[seat.ruler].household);
        let target = (u64::from(before) * u64::from(rule.share_permille) / 1_000) as u32;
        let mut leaving: Vec<usize> = self
            .event(hamlet.event)
            .map(|event| event.actors.clone())
            .unwrap_or_default()
            .into_iter()
            .filter(|&head| world.people[head].died.is_none())
            .map(|head| self.lives[head].household)
            .collect();
        let mut by_wealth: Vec<usize> = self
            .active_homes
            .iter()
            .copied()
            .filter(|&home| self.homes[home].town == parent && !self.homes[home].members.is_empty())
            .collect();
        by_wealth.sort_by_key(|&home| (self.homes[home].coins, home));
        let step = (1_000 / rule.share_permille.max(1)).max(1) as usize;
        // Every `step`th household, then the ones between them if more are needed.
        for offset in 0..step {
            leaving.extend(by_wealth.iter().copied().skip(offset).step_by(step));
        }
        let mut gone = std::collections::BTreeSet::new();
        let mut people = 0;
        for home in leaving {
            if people >= target {
                break;
            }
            let household = &self.homes[home];
            if household.town != parent
                || household.members.is_empty()
                || Some(home) == ruler_home
                || !gone.insert(home)
            {
                continue;
            }
            people += self.rehome(world, home, town);
        }
        world.towns[town].capacity = (people * rule.capacity_percent / 100).max(hamlet.places);

        // By head, what the town held in common.
        let share = |amount: u64| amount * u64::from(people) / u64::from(before.max(1));
        let grain = share(u64::from(self.markets[parent].grain)) as u32;
        let firm = share(self.markets[parent].firm);
        let treasury = share(self.treasury[parent]);
        let reserve = share(u64::from(self.posito[parent])).min(u64::from(grain)) as u32;
        self.markets[parent].grain -= grain;
        self.markets[parent].firm -= firm;
        self.treasury[parent] -= treasury;
        self.posito[parent] -= reserve;
        let price = self.markets[parent].price;
        let market = &mut self.markets[town];
        market.grain += grain;
        market.firm += firm;
        market.price = price;
        market.previous_stock = grain;
        self.treasury[town] += treasury;
        self.posito[town] += reserve;
        world.towns[town].grain = grain;

        let permille = u64::from(people) * 1_000 / u64::from(before.max(1));
        self.scene_charter(parent, place, town, permille);
        if self.holdings.on {
            self.holdings_charter();
        }
        self.crowded_months[parent] = 0;

        let text = format!(
            "La aldea de {} recibió carta de pueblo: desde hoy es {}, con {people} vecinos salidos de {}.",
            hamlet.name, TOWN_NAMES[town], TOWN_NAMES[parent]
        );
        let event = self.event_add(
            EventKind::Charter,
            Some(town),
            &[],
            Some(hamlet.event),
            text.clone(),
        );
        world.log(text);
        self.charters.push(Charter {
            town,
            parent,
            day: self.day,
            hamlet: hamlet.name,
            tile: hamlet.tile,
            people,
            event,
        });
        self.charter_totals.chartered += 1;
        self.charter_totals.people += people;
        self.charter_totals.coins += firm + treasury;
        self.charter_totals.grain += u64::from(grain);
    }
}

impl World {
    /// Whether the player may grant a charter to `town`'s oldest hamlet now. Unlike the towns'
    /// own rule, an order does not wait for the town to be crowded or to hold every hamlet.
    pub fn can_grant_charter(&self, town: usize) -> Result<(), &'static str> {
        let campaign = self
            .campaign()
            .ok_or("La carta de pueblo requiere una campaña diaria.")?;
        if !campaign.charters_enabled() {
            return Err("Esta partida no da cartas de pueblo.");
        }
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        if self.finished() {
            return Err("La partida ha terminado.");
        }
        if campaign.town_count == MAX_TOWNS {
            return Err("No caben más pueblos en la isla.");
        }
        if !campaign.hamlets.iter().any(|hamlet| hamlet.town == town) {
            return Err("El pueblo no tiene aldeas.");
        }
        if place.population < rules().min_parent_people {
            return Err("El pueblo es demasiado pequeño para partirse.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(())
    }

    /// The player grants `town`'s oldest hamlet its charter: it becomes a town today.
    pub fn grant_charter(&mut self, town: usize) -> Result<(), &'static str> {
        self.can_grant_charter(town)?;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated charter");
        let oldest = (0..campaign.hamlets.len())
            .find(|&i| campaign.hamlets[i].town == town)
            .expect("validated hamlet");
        campaign.charter(self, town, oldest);
        // Whoever left with the hamlet leaves their post today.
        campaign.end_posts(self);
        campaign.inputs.push(Input::Charter { tick, town });
        self.campaign = Some(campaign);
        Ok(())
    }
}
