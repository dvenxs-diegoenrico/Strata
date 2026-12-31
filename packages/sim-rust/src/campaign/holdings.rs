//! Property (`data/world/holdings.json`, option `holdings`): every field and every house has an
//! owner. A holding is one record, whoever owns it: a person, a town or, for a field, nobody in
//! particular (the commons). Nothing here may assume that an owner is a person.
//!
//! The start is as unequal as the ground: each founding family has its house and the plot it stands
//! on, drawn among those near the centre. That draw is the layer's only dice (`campaign.holdings`).
use super::*;
use crate::rng::Rng;
use crate::terrain::hex_distance;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::sync::OnceLock;

mod asked;
mod choices;
mod estate;
mod felt;
mod fields;
mod homes;
mod landlords;
mod rent;
mod shops;
#[cfg(test)]
mod tests;
mod trade;
mod view;

pub(super) use asked::Ask;
pub use fields::Standing;
pub use homes::Roof;
pub use landlords::Ending;
pub use rent::Mercy;
pub use trade::rent_limits;
pub use view::Owing;

/// Events a holding remembers.
const HISTORY: usize = 12;

/// What can be owned, in a stable order: new kinds go at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HoldingKind {
    Field,
    House,
    /// A town's mill, oven or brewery (option `bosses`).
    Workshop(WorkshopKind),
}

impl HoldingKind {
    /// Its place in lists by kind: fields, houses and workshops.
    pub fn place(self) -> usize {
        match self {
            Self::Field => 0,
            Self::House => 1,
            Self::Workshop(_) => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Owner {
    Person(usize),
    Town(usize),
    /// Nobody has claimed it. Only fields.
    Common,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Part {
    pub owner: Owner,
    pub permille: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holding {
    pub kind: HoldingKind,
    pub town: usize,
    pub tile: usize,
    /// Where it stands: 0 is the town itself, n its nth hamlet.
    pub place: u8,
    /// One to four, the largest first; the first one decides. They add up to 1 000.
    pub parts: Vec<Part>,
    /// How well kept it is, in permille.
    pub condition: u16,
    /// Fields: the owner's part of what the workers earn. Houses: the rent against the custom.
    pub rent_permille: u16,
    /// Houses: coins a month.
    pub rent: u64,
    /// What it gave in each of the last twelve months, whoever used it: what its price counts.
    pub earned: [u32; 12],
    /// The coin its owners were paid for it in each of them.
    paid: [u32; 12],
    /// Its story, as events: twelve at most, and the first is always kept.
    pub history: Vec<usize>,
    /// A house that fell to pieces and is no more. Its record stays, for its history.
    pub gone: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Ground {
    up_to: u32,
    says: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FoundingLines {
    with_land: String,
    without_land: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    plots_per_tile: usize,
    founding_permille: usize,
    owner_permille: u16,
    fields: fields::Fields,
    homes: homes::Homes,
    rents: rent::Rents,
    house_care: rent::HouseCare,
    prices: trade::Prices,
    estates: estate::Estates,
    choices: choices::Choices,
    ground: Vec<Ground>,
    founding: FoundingLines,
}

fn parse(text: &str) -> Result<Rules, String> {
    let rules: Rules = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let _ = &rules.note;
    if rules.plots_per_tile == 0 || rules.founding_permille < 1_000 {
        return Err("every founding family has a plot to draw".into());
    }
    if !rules.fields.valid() {
        return Err("a field has places and never quite dies".into());
    }
    if rules.homes.households == 0 || rules.rents.custom_divisor == 0 || rules.rents.patience == 0 {
        return Err("a house holds somebody, and a rent is asked in time".into());
    }
    if rules.prices.founding_divisor == 0
        || rules.prices.field_months == 0
        || rules.estates.owners == 0
    {
        return Err("things have a price and an owner".into());
    }
    if rules.owner_permille > 1_000 {
        return Err("an owner cannot take more than everything".into());
    }
    let rising = rules
        .ground
        .windows(2)
        .all(|pair| pair[0].up_to < pair[1].up_to);
    if !rising || rules.ground.last().is_none_or(|band| band.up_to < 255) {
        return Err("the ground's bands rise and cover it all".into());
    }
    Ok(rules)
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        parse(include_str!("../../../../data/world/holdings.json")).expect("Strata holdings data")
    })
}

/// The layer's state.
#[derive(Debug, Clone, Default)]
pub(super) struct Holdings {
    pub(super) on: bool,
    /// Whether the followed household is asked about offers and rent (option `deals`).
    deals: bool,
    asked: asked::Asked,
    landlords: landlords::Landlords,
    /// Whoever lodges is counted in the house their hosts move to (option `lodgers`).
    lodgers: bool,
    all: Vec<Holding>,
    /// Where each person works, by id.
    toil: Vec<fields::Toil>,
    /// The state of each town's worked fields.
    state: [u32; MAX_TOWNS],
    /// What each household has over its head, by its number.
    roofs: Vec<homes::Roof>,
    /// Households with lodgers.
    hosts: BTreeSet<usize>,
    /// Households whose house in a hamlet is being built.
    moving: BTreeMap<usize, usize>,
    /// What each household earned this month and the last.
    income: Vec<[u64; 2]>,
    /// What each household was paid for what it owns, less its care, in the last twelve months.
    takings: Vec<[i64; 12]>,
    arrears: BTreeMap<usize, rent::Arrears>,
    /// The house each household was last put out of, where they are not let in again, and the day.
    barred: BTreeMap<usize, (usize, u32)>,
    /// When each owner last put somebody out.
    put_out: BTreeMap<usize, u32>,
    /// A common household's month in each town.
    month: [u64; MAX_TOWNS],
    /// Buyers and sellers lately, in each town.
    wanted: [[u32; 2]; MAX_TOWNS],
    /// What each household owns, at the month's prices.
    worth: Vec<u64>,
    offers: choices::Offers,
    /// What households owe their town for what they inherited, and since when.
    dues: BTreeMap<usize, (u64, u32)>,
    /// Households that look after their own things, since the day of their last order.
    minded: BTreeMap<usize, u32>,
    pub(super) sales: u32,
    /// Families put out of a house so far.
    evictions: u32,
}

impl Holdings {
    /// A house is no more.
    pub(super) fn end(&mut self, holding: usize) {
        self.all[holding].gone = true;
    }
}

impl Holding {
    fn new(kind: HoldingKind, town: usize, tile: usize) -> Self {
        Self {
            kind,
            town,
            tile,
            place: 0,
            parts: vec![Part {
                owner: Owner::Common,
                permille: 1_000,
            }],
            condition: match kind {
                HoldingKind::Field => rules().fields.care.start,
                HoldingKind::House | HoldingKind::Workshop(_) => 1_000,
            },
            rent_permille: usual_rent(kind),
            rent: 0,
            earned: [0; 12],
            paid: [0; 12],
            history: Vec::new(),
            gone: false,
        }
    }

    /// Adds a line to its story, letting go of the second oldest when it is long.
    fn tell(&mut self, event: usize) {
        if self.history.len() == HISTORY {
            self.history.remove(1);
        }
        self.history.push(event);
    }
}

/// What is asked of whoever uses a thing, by custom, in permille (`Holding::rent_permille`).
fn usual_rent(kind: HoldingKind) -> u16 {
    match kind {
        HoldingKind::Field => rules().owner_permille,
        HoldingKind::House | HoldingKind::Workshop(_) => 1_000,
    }
}

/// A whole thing shared alike, the first taking what does not divide.
fn shared(owners: &[usize]) -> Vec<Part> {
    let each = 1_000 / owners.len() as u16;
    let first = 1_000 - each * (owners.len() as u16 - 1);
    let part = |(n, &id)| Part {
        owner: Owner::Person(id),
        permille: if n == 0 { first } else { each },
    };
    owners.iter().enumerate().map(part).collect()
}

impl Campaign {
    pub fn holdings_enabled(&self) -> bool {
        self.holdings.on
    }

    /// Everything that is owned: the fields of every town, then the houses.
    pub fn holdings(&self) -> &[Holding] {
        &self.holdings.all
    }

    /// The holdings a person has a part in, ascending.
    pub fn holdings_of(&self, person: usize) -> Vec<usize> {
        let theirs =
            |h: &Holding| !h.gone && h.parts.iter().any(|p| p.owner == Owner::Person(person));
        let all = self.holdings.all.iter().enumerate();
        all.filter(|(_, h)| theirs(h)).map(|(id, _)| id).collect()
    }

    /// Who a founding household's things belong to: its couple by halves, or its eldest member.
    fn heads(&self, world: &World, home: usize) -> Vec<usize> {
        let members = &self.homes[home].members;
        let couple = members.iter().find_map(|&id| {
            let partner = world.people[id].partner?;
            (id < partner && members.contains(&partner)).then_some(vec![id, partner])
        });
        let eldest = || {
            let by_age = |&id: &usize| (world.people[id].age(world.month), std::cmp::Reverse(id));
            members.iter().copied().max_by_key(by_age).into_iter()
        };
        couple.unwrap_or_else(|| eldest().collect())
    }

    /// The first day: every plot of arable land is there, and each family has its own.
    pub(super) fn holdings_found(&mut self, world: &World) {
        let rules = rules();
        // A town that is founded later starts with its land rested.
        self.holdings.state = [1_000; MAX_TOWNS];
        for (tile, land) in self.terrain.tiles.iter().enumerate() {
            let Some(town) = usize::from(land.town).checked_sub(1) else {
                continue;
            };
            if town < self.town_count && land.yields().food > 0 {
                let plot = Holding::new(HoldingKind::Field, town, tile);
                let plots = std::iter::repeat_n(plot, rules.plots_per_tile);
                self.holdings.all.extend(plots);
            }
        }
        let mut dice = RngStreams::new(world.seed.into()).expect("campaign seed");
        let dice = dice.stream("campaign.holdings").expect("holdings stream");
        for town in 0..self.town_count {
            let homes: Vec<usize> = self
                .active_homes
                .iter()
                .copied()
                .filter(|&home| self.homes[home].town == town)
                .filter(|&home| !self.homes[home].members.is_empty())
                .collect();
            let plots = self.founding_plots(town, homes.len(), dice);
            let first = self.holdings.all.len();
            for (n, &home) in homes.iter().enumerate() {
                self.settle_family(world, town, home, plots.get(n).copied());
            }
            let houses: Vec<usize> = (first..self.holdings.all.len()).collect();
            self.roofs_found(town, &homes, &houses);
            self.place_workers(world, town);
        }
        self.count_months();
        for id in 0..self.holdings.all.len() {
            self.rent_house(id);
        }
        self.count_worth();
    }

    /// Where a town stands. The oldest map may have no room for the last one: it takes the first's place.
    fn town_tile(&self, town: usize) -> usize {
        let towns = &self.terrain.towns;
        towns.get(town).unwrap_or(&towns[0]).tile
    }

    /// The plots nearest a town's centre, a few more than its families, in the order they are drawn.
    fn founding_plots(&self, town: usize, families: usize, dice: &mut Rng) -> Vec<usize> {
        let (centre, width) = (self.town_tile(town), self.terrain.width);
        let all = &self.holdings.all;
        let mut plots: Vec<usize> = (0..all.len())
            .filter(|&id| all[id].town == town && all[id].kind == HoldingKind::Field)
            .collect();
        plots.sort_by_key(|&id| (hex_distance(all[id].tile, centre, width), id));
        plots.truncate((families * rules().founding_permille).div_ceil(1_000));
        for last in (1..plots.len()).rev() {
            let other = dice.next_int(last as u64 + 1).expect("a plot to swap");
            plots.swap(last, other as usize);
        }
        plots
    }

    fn settle_family(&mut self, world: &World, town: usize, home: usize, plot: Option<usize>) {
        let heads = self.heads(world, home);
        let lines = &rules().founding;
        let line = if plot.is_some() {
            &lines.with_land
        } else {
            &lines.without_land
        };
        let ground = plot.map_or("", |id| self.ground(self.holdings.all[id].tile));
        let text = line
            .replace("{name}", &world.people[heads[0]].name(heads[0]))
            .replace("{town}", TOWN_NAMES[town])
            .replace("{ground}", ground);
        let event = self.event_add(EventKind::Holding, Some(town), &heads, None, text);
        let mut house = Holding::new(HoldingKind::House, town, self.town_tile(town));
        house.parts = shared(&heads);
        house.history.push(event);
        self.holdings.all.push(house);
        if let Some(id) = plot {
            let field = &mut self.holdings.all[id];
            field.parts = shared(&heads);
            field.history.push(event);
        }
    }

    /// What the ground of a tile is like, in words.
    pub fn ground(&self, tile: usize) -> &'static str {
        let food = self.terrain.tiles[tile].yields().food;
        let bands = &rules().ground;
        let band = bands.iter().find(|band| food <= band.up_to);
        &band.unwrap_or(&bands[bands.len() - 1]).says
    }
}
