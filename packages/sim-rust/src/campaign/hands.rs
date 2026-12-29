//! Hands (`data/world/hands.json`, option `hands`): a town's workers are shared among five areas,
//! fields, sea, woods, works and watch. The shares become multipliers on rules that exist: the
//! harvest, the catch, the wood cut, the relief that works give and the watch. With the default
//! shares every multiplier is one, so a town nobody touches lives as it did.
//!
//! Shares are permille of the town's working weight and add up to 1 000. No dice.
use super::{careers::track_by_id, *};
use serde::Deserialize;
use std::sync::OnceLock;

mod orders;
#[cfg(test)]
mod tests;
pub(super) use orders::approach;
pub use orders::HandOrders;

/// Where a town's workers can be, in a stable order (saves record it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Area {
    Fields,
    Sea,
    Woods,
    Works,
    Watch,
}

impl Area {
    pub const ALL: [Self; 5] = [
        Self::Fields,
        Self::Sea,
        Self::Woods,
        Self::Works,
        Self::Watch,
    ];
}

/// Who chooses first when a town's people are told off to their areas; the fields take the rest.
const ROLL_CALL: [Area; 4] = [Area::Watch, Area::Works, Area::Woods, Area::Sea];

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Defaults {
    woods: u32,
    works: u32,
    watch: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Soil {
    tire_divisor: u32,
    rest_permille: u32,
    floor_permille: u32,
    tired_permille: u32,
    rested_permille: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Woods {
    comfort_per_100: i64,
    house_wood_permille: u64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Orders {
    moved_permille_a_month: u32,
    least_fields: u32,
    hire_bread_days: u64,
    forced_per_unrest: u32,
    forced_per_legitimacy: u32,
    forced_comfort: i32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    defaults: Defaults,
    soil: Soil,
    woods: Woods,
    orders: Orders,
    other_fit: u32,
    fits: BTreeMap<String, [u32; 5]>,
    #[serde(skip)]
    by_track: BTreeMap<usize, [u32; 5]>,
}

fn compile(text: &str) -> Result<Rules, String> {
    let mut rules: Rules = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &rules.note;
    let Defaults {
        woods,
        works,
        watch,
    } = rules.defaults;
    if [woods, works, watch].iter().any(|share| share % 2 != 0) || woods + works + watch > 200 {
        return Err("default shares must be even and leave the fields their hands".into());
    }
    let soil = &rules.soil;
    if soil.tire_divisor == 0
        || soil.floor_permille == 0
        || !(soil.floor_permille < soil.tired_permille
            && soil.tired_permille < soil.rested_permille
            && soil.rested_permille <= 1_000)
    {
        return Err("soil out of range".into());
    }
    let orders = &rules.orders;
    if orders.moved_permille_a_month < 10
        || orders.least_fields > 700
        || orders.forced_per_unrest == 0
        || orders.forced_per_legitimacy == 0
    {
        return Err("orders out of range".into());
    }
    for (id, fits) in &rules.fits {
        let track = track_by_id(id).ok_or_else(|| format!("unknown trade {id}"))?;
        if fits.iter().any(|&fit| fit > 1_000) {
            return Err(format!("{id}: fit over 1000"));
        }
        rules.by_track.insert(track, *fits);
    }
    Ok(rules)
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        compile(include_str!("../../../../data/world/hands.json")).expect("Strata hands data")
    })
}

/// The layer's state, per town slot.
#[derive(Debug, Clone, Default)]
pub(super) struct Hands {
    /// `None` while the town works as it always did.
    pub(super) shares: [Option<[u32; 5]>; MAX_TOWNS],
    /// What overwork has taken from the fields, in permille.
    tired: [u32; MAX_TOWNS],
    /// The event that said the fields were tired, until they rest.
    tired_event: [Option<usize>; MAX_TOWNS],
    /// What the ruler asked for, `None` once it is so, and the event that says so.
    targets: [Option<[u32; 5]>; MAX_TOWNS],
    order_event: [Option<usize>; MAX_TOWNS],
    /// Extra public hands work without pay.
    forced: [bool; MAX_TOWNS],
    /// Extra public hands this month: people, permille of the town and what they were paid.
    extra: [Extra; MAX_TOWNS],
    /// Who gives the forced labour of the month, ascending.
    drafted: [Vec<usize>; MAX_TOWNS],
}

#[derive(Debug, Clone, Copy, Default)]
struct Extra {
    people: u32,
    permille: u32,
    cost: u64,
}

/// What an area gives, in permille, with `r` permille of its default hands: each hand adds less
/// than the last.
fn curve(r: u64) -> u64 {
    let r = r.min(1_500);
    r * (3_000 - r) / 2_000
}

impl Campaign {
    /// The share of the town's workers in each area, in permille.
    pub fn shares(&self, town: usize) -> [u32; 5] {
        self.hands
            .shares
            .get(town)
            .copied()
            .flatten()
            .unwrap_or_else(|| self.default_shares(town))
    }

    /// The shares of a town left to itself: the sea takes what its grounds call for, as `feed`
    /// reckons it, and the fields what is left.
    pub fn default_shares(&self, town: usize) -> [u32; 5] {
        let Defaults {
            woods,
            works,
            watch,
        } = rules().defaults;
        let sea = (self.fishing_grounds(town) as u32 / 45).min(15) * 10;
        [
            1_000 - sea - woods - works - watch,
            sea,
            woods,
            works,
            watch,
        ]
    }

    /// The fields' strength, in permille; 1000 when rested.
    pub fn field_rest(&self, town: usize) -> u32 {
        if self.holdings.on {
            return self.ground_state(town);
        }
        1_000 - self.hands.tired.get(town).copied().unwrap_or(0)
    }

    /// Hands in an area against its default, in permille; 0 where nobody would go.
    fn effort(&self, town: usize, area: Area) -> u64 {
        let default = u64::from(self.default_shares(town)[area as usize]);
        (u64::from(self.shares(town)[area as usize]) * 1_000)
            .checked_div(default)
            .unwrap_or(0)
    }

    /// What an area gives, in permille of what the default hands would: its hands, and whoever
    /// is at the head of it.
    pub fn area_yield(&self, town: usize, area: Area) -> u64 {
        curve(self.effort(town, area)) * self.post_permille(town, Post::ALL[area as usize]) / 1_000
    }

    /// `amount` as this area's hands make it; unchanged without the layer.
    pub(super) fn worked(&self, town: usize, area: Area, amount: u64) -> u64 {
        if self.hands_on {
            amount * self.area_yield(town, area) / 1_000
        } else {
            amount
        }
    }

    /// The harvest's multiplier: the hands in the fields and how tired the soil is.
    pub(super) fn field_permille(&self, town: usize) -> u64 {
        self.worked(town, Area::Fields, u64::from(self.field_rest(town)))
    }

    /// Comfort a week for everyone in a town, from the wood that was or was not cut.
    pub(super) fn wood_warmth(&self, town: usize) -> i32 {
        if !self.hands_on {
            return 0;
        }
        let cut = self.area_yield(town, Area::Woods) as i64;
        ((cut - 1_000) * rules().woods.comfort_per_100 / 100) as i32
    }

    /// Comfort a week that forced labour takes from a resident.
    pub(super) fn forced_toll(&self, town: usize, person: usize) -> i32 {
        if self.hands.drafted[town].binary_search(&person).is_ok() {
            rules().orders.forced_comfort
        } else {
            0
        }
    }

    /// Whether enough wood is cut to begin a house.
    pub(super) fn wood_for_houses(&self, town: usize) -> bool {
        !self.hands_on || self.area_yield(town, Area::Woods) >= rules().woods.house_wood_permille
    }

    /// Month's end: the fields tire or rest, and the next month opens with its hands in place.
    pub(super) fn monthly_hands(&mut self, world: &World) {
        if !self.hands_on {
            return;
        }
        // Each field bears its own work (property rules); without them, the town's land as one.
        let overwork = std::array::from_fn(|town| self.monthly_soil(town));
        if self.holdings.on {
            self.monthly_fields(world, overwork);
        }
        for town in 0..self.town_count {
            self.tell_soil(town);
            self.open_month(world, town);
        }
    }

    /// The fields of a town tire or rest. Returns what overwork cost them this month.
    fn monthly_soil(&mut self, town: usize) -> u32 {
        let rule = &rules().soil;
        let effort = self.effort(town, Area::Fields) as u32;
        let tired = self.hands.tired[town];
        let overwork = effort.saturating_sub(1_000).div_ceil(rule.tire_divisor);
        self.hands.tired[town] = if overwork > 0 {
            (tired + overwork).min(1_000 - rule.floor_permille)
        } else {
            tired.saturating_sub(rule.rest_permille)
        };
        overwork
    }

    fn tell_soil(&mut self, town: usize) {
        let rule = &rules().soil;
        let soil = self.field_rest(town);
        let name = TOWN_NAMES[town];
        if self.hands.tired_event[town].is_none() && soil < rule.tired_permille {
            let text =
                format!("La tierra de {name} está cansada: demasiados brazos y ningún descanso.");
            let event = self.event_add(EventKind::Ecology, Some(town), &[], None, text);
            self.hands.tired_event[town] = Some(event);
        } else if soil > rule.rested_permille {
            if let Some(cause) = self.hands.tired_event[town].take() {
                let text = format!("La tierra de {name} vuelve a dar lo que daba, ya descansada.");
                self.event_add(EventKind::Ecology, Some(town), &[], Some(cause), text);
            }
        }
    }

    /// How well a person's trade suits each area.
    pub(super) fn fits(&self, person: usize) -> [u32; 5] {
        let rules = rules();
        self.job(person)
            .and_then(|job| rules.by_track.get(&usize::from(job.track)).copied())
            .unwrap_or([rules.other_fit; 5])
    }

    /// How many of a town's people are of an age to work.
    pub fn hand_count(&self, world: &World, town: usize) -> u32 {
        self.workers(world, town).len() as u32
    }

    /// Everyone of an age to work in a town, ascending.
    fn workers(&self, world: &World, town: usize) -> Vec<usize> {
        world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town && !self.lives_off_shop(id))
            .filter(|&id| {
                let stage = life().stage(world.people[id].age(world.month));
                life().stages[stage].work_permille > 0
            })
            .collect()
    }

    /// Where each working adult of a town is, by headcount: the watch, the works, the woods and
    /// the sea take in turn those whose trade suits them best, and the fields the rest. Read-only.
    pub fn area_roster(&self, world: &World, town: usize) -> Vec<(usize, Area)> {
        let mut roster: Vec<(usize, Area)> = self
            .workers(world, town)
            .into_iter()
            .map(|id| (id, Area::Fields))
            .collect();
        let shares = self.shares(town);
        let people = roster.len();
        for area in ROLL_CALL {
            let places = people * shares[area as usize] as usize / 1_000;
            let mut free: Vec<usize> = (0..people)
                .filter(|&i| roster[i].1 == Area::Fields)
                .collect();
            free.sort_by_cached_key(|&i| {
                let id = roster[i].0;
                let fit = std::cmp::Reverse(self.fits(id)[area as usize]);
                (self.rooted(id), fit)
            });
            for i in free.into_iter().take(places) {
                roster[i].1 = area;
            }
        }
        roster
    }

    /// Where a person works; `None` for children, the dead and games without the layer.
    pub fn area_of(&self, world: &World, person: usize) -> Option<Area> {
        if !self.hands_on || self.life(person).is_none_or(|life| life.death.is_some()) {
            return None;
        }
        let town = world.people.get(person)?.town;
        self.area_roster(world, town)
            .into_iter()
            .find(|&(id, _)| id == person)
            .map(|(_, area)| area)
    }
}
