//! Roofs: which house each household lives in, whose it is, and what whoever has none does about
//! it. The scene keeps every house of a town (`Dwelling`) and says when it burns or is finished;
//! this file says who lives there. With property on, a house is only built by somebody who pays.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Homes {
    /// Households a house holds at a squeeze.
    pub households: usize,
    /// The most rent somebody takes on, in permille of what the household earned last month.
    pub most_rent_permille: u64,
    /// Comfort a week.
    pub rough_comfort: i32,
    pub lodging_comfort: i32,
    /// More illness for whoever sleeps rough in autumn and winter, in percent.
    pub rough_sickness: u32,
}

/// What a household has over its head.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Roof {
    /// A house its people have a part in.
    Own(usize),
    Rented(usize),
    /// Taken in by the household of a relative.
    Lodging(usize),
    #[default]
    Rough,
}

impl Roof {
    /// The house, for whoever has one of their own or rents it.
    pub(super) fn house(self) -> Option<usize> {
        match self {
            Self::Own(house) | Self::Rented(house) => Some(house),
            Self::Lodging(_) | Self::Rough => None,
        }
    }
}

/// The houses of a town this week: which ones stand and how many households live in each.
struct Street {
    standing: BTreeSet<usize>,
    /// The standing houses each household has a part in.
    owned: BTreeMap<usize, Vec<usize>>,
    lived: BTreeMap<usize, usize>,
    crews: usize,
}

impl Street {
    fn households(&self, house: usize) -> usize {
        self.lived.get(&house).copied().unwrap_or(0)
    }
}

impl Holdings {
    fn roof(&self, home: usize) -> Roof {
        self.roofs.get(home).copied().unwrap_or_default()
    }

    pub(super) fn set_roof(&mut self, home: usize, roof: Roof) {
        if self.roofs.len() <= home {
            self.roofs.resize(home + 1, Roof::default());
        }
        self.roofs[home] = roof;
        // What is owed for a house stays with it.
        if (self.arrears.get(&home)).is_some_and(|owed| roof != Roof::Rented(owed.house)) {
            self.arrears.remove(&home);
        }
    }

    /// The odds of illness for a household this month: worse for whoever sleeps rough in the cold.
    pub(in super::super) fn sickness(&self, home: usize, month: u32, risk: u32) -> u32 {
        let cold = !(2..8).contains(&(month % 12));
        if self.on && cold && self.roof(home) == Roof::Rough {
            risk * (100 + rules().homes.rough_sickness) / 100
        } else {
            risk
        }
    }
}

impl Campaign {
    pub fn lodgers_enabled(&self) -> bool {
        self.holdings.lodgers
    }

    pub(in super::super) fn lodgers_turn_on(&mut self) {
        self.holdings.lodgers = true;
    }

    pub fn roof(&self, household: usize) -> Roof {
        self.holdings.roof(household)
    }

    /// Who lives in a house: those who hold or rent it first, then whoever lodges with them.
    pub fn households_in(&self, house: usize) -> Vec<usize> {
        let homes = || self.active_homes.iter().copied();
        let mut inside: Vec<usize> = homes()
            .filter(|&home| self.roof(home).house() == Some(house))
            .collect();
        let hosts = inside.clone();
        inside.extend(
            homes()
                .filter(|&home| matches!(self.roof(home), Roof::Lodging(h) if hosts.contains(&h))),
        );
        inside
    }

    /// Comfort a week that a household's roof takes from each of its people.
    pub(in super::super) fn roof_comfort(&self, home: usize) -> i32 {
        if !self.holdings.on {
            return 0;
        }
        let rule = &rules().homes;
        match self.roof(home) {
            Roof::Rough => rule.rough_comfort,
            Roof::Lodging(_) => rule.lodging_comfort,
            _ if self.holdings.hosts.contains(&home) => rule.lodging_comfort,
            _ => 0,
        }
    }

    /// Whether a household sleeps rough; nobody does without the layer.
    pub(in super::super) fn sleeps_rough(&self, home: usize) -> bool {
        self.holdings.on && self.roof(home) == Roof::Rough
    }

    /// The first day every family lives in the house it raised.
    pub(super) fn roofs_found(&mut self, town: usize, homes: &[usize], houses: &[usize]) {
        for ((&home, &house), dwelling) in
            homes.iter().zip(houses).zip(&mut self.scene.houses[town])
        {
            dwelling.holding = Some(house as u32);
            self.holdings.set_roof(home, Roof::Own(house));
        }
    }

    /// The founders of a hamlet raise their houses there: they move when the walls are up.
    pub(in super::super) fn hamlet_houses(
        &mut self,
        world: &World,
        town: usize,
        founders: &[usize],
    ) {
        if !self.holdings.on {
            return;
        }
        let first = self.scene.houses[town].len() - founders.len();
        for (n, &home) in founders.iter().enumerate() {
            let heads = self.heads(world, home);
            let house = self.new_house(town, first + n, &heads);
            self.holdings.moving.insert(home, house);
        }
    }

    /// Writes down whose a house of the scene is.
    pub(super) fn new_house(&mut self, town: usize, dwelling: usize, owners: &[usize]) -> usize {
        let id = self.holdings.all.len();
        let mut house = Holding::new(HoldingKind::House, town, self.town_tile(town));
        let dwelling = &mut self.scene.houses[town][dwelling];
        dwelling.holding = Some(id as u32);
        house.place = dwelling.place;
        house.parts = shared(owners);
        self.holdings.all.push(house);
        id
    }

    /// A hamlet became a town: its houses and its land are that town's now.
    pub(in super::super) fn holdings_charter(&mut self) {
        for town in 0..self.town_count {
            for dwelling in &self.scene.houses[town] {
                if let Some(house) = dwelling.holding {
                    let house = &mut self.holdings.all[house as usize];
                    (house.town, house.place) = (town, dwelling.place);
                }
            }
        }
        for holding in &mut self.holdings.all {
            if holding.kind == HoldingKind::Field {
                holding.town = usize::from(self.terrain.tiles[holding.tile].town) - 1;
            }
        }
    }

    /// The week in a town's houses, once the scene has said which stand: whoever lost theirs is
    /// noticed, and whoever has none looks for one.
    pub(in super::super) fn weekly_roofs(&mut self, world: &World, town: usize, crews: usize) {
        let mut street = Street {
            standing: BTreeSet::new(),
            owned: BTreeMap::new(),
            lived: BTreeMap::new(),
            crews,
        };
        for dwelling in &self.scene.houses[town] {
            if dwelling.state(self.day) == DwellingState::Standing {
                street
                    .standing
                    .extend(dwelling.holding.map(|id| id as usize));
            }
        }
        for &house in &street.standing {
            for part in &self.holdings.all[house].parts {
                if let Some(home) = self.payee(part.owner) {
                    street.owned.entry(home).or_default().push(house);
                }
            }
        }
        let homes: Vec<usize> = (self.active_homes.iter().copied())
            .filter(|&home| self.homes[home].town == town && !self.homes[home].members.is_empty())
            .collect();
        for &home in &homes {
            let ready = self.holdings.moving.get(&home).copied();
            if let Some(house) = ready.filter(|house| street.standing.contains(house)) {
                self.holdings.moving.remove(&home);
                self.holdings.set_roof(home, Roof::Own(house));
            }
            let roof = match self.roof(home).house() {
                Some(house) if street.standing.contains(&house) => {
                    *street.lived.entry(house).or_default() += 1;
                    if self.own_permille(home, &self.holdings.all[house]) > 0 {
                        Roof::Own(house)
                    } else {
                        Roof::Rented(house)
                    }
                }
                Some(_) => Roof::Rough,
                None => self.roof(home),
            };
            self.holdings.set_roof(home, roof);
        }
        // Lodgers go with their hosts, once it is known who still has a house.
        for &home in &homes {
            if let Roof::Lodging(host) = self.roof(home) {
                match self.host_house(host, town) {
                    Some(house) => *street.lived.entry(house).or_default() += 1,
                    None => self.holdings.set_roof(home, Roof::Rough),
                }
            }
        }
        for &home in &homes {
            match self.roof(home) {
                Roof::Own(_) => {}
                // Whoever rents moves to a house of their own as soon as one stands empty.
                Roof::Rented(house) => {
                    let own = Self::own_roof(home, &street);
                    if let Some(Roof::Own(own)) = own.filter(|roof| {
                        roof.house()
                            .is_some_and(|house| street.households(house) == 0)
                    }) {
                        // Whoever lodges with them goes along, and takes up room there too.
                        let lodges = |&&other: &&usize| self.roof(other) == Roof::Lodging(home);
                        let moved = match self.holdings.lodgers {
                            true => 1 + homes.iter().filter(lodges).count(),
                            false => 1,
                        };
                        *street.lived.entry(house).or_default() -= moved;
                        *street.lived.entry(own).or_default() += moved;
                        self.holdings.set_roof(home, Roof::Own(own));
                    }
                }
                Roof::Lodging(_) | Roof::Rough => self.find_roof(world, home, &mut street),
            }
        }
        let homes = homes.iter().filter_map(|&home| match self.roof(home) {
            Roof::Lodging(host) => Some(host),
            _ => None,
        });
        let hosts: Vec<usize> = homes.collect();
        let here = |&home: &usize| self.homes[home].town != town;
        let mut all: BTreeSet<usize> = self.holdings.hosts.iter().copied().filter(here).collect();
        all.extend(hosts);
        self.holdings.hosts = all;
    }

    fn host_house(&self, host: usize, town: usize) -> Option<usize> {
        let home = &self.homes[host];
        if home.town == town && !home.members.is_empty() {
            self.roof(host).house()
        } else {
            None
        }
    }

    fn find_roof(&mut self, world: &World, home: usize, street: &mut Street) {
        let before = self.roof(home);
        let town = self.homes[home].town;
        let found = Self::own_roof(home, street)
            .or_else(|| self.roof_to_let(home, street))
            .or_else(|| {
                street.crews -= usize::from(self.raise_house(world, home, town, street.crews));
                None
            })
            .or_else(|| (before != Roof::Rough).then_some(before))
            .or_else(|| self.kind_roof(world, home, street))
            .or_else(|| self.public_roof(town, street));
        let Some(roof) = found.filter(|&roof| roof != before) else {
            return;
        };
        if let Roof::Lodging(host) = before {
            if let Some(house) = self.host_house(host, town) {
                *street.lived.entry(house).or_default() -= 1;
            }
        }
        let house = match roof {
            Roof::Lodging(host) => self.host_house(host, town),
            roof => roof.house(),
        };
        if let Some(house) = house {
            *street.lived.entry(house).or_default() += 1;
        }
        self.holdings.set_roof(home, roof);
    }

    /// A house of their own with room in it, an empty one first.
    fn own_roof(home: usize, street: &Street) -> Option<Roof> {
        let rooms = rules().homes.households;
        let house = street.owned.get(&home)?.iter().copied();
        let house = house.min_by_key(|&house| (street.households(house), house))?;
        (street.households(house) < rooms).then_some(Roof::Own(house))
    }

    /// The cheapest empty house of somebody else's that they can pay. Nobody lets one to whoever
    /// was put out not long ago.
    fn roof_to_let(&self, home: usize, street: &Street) -> Option<Roof> {
        let barred = self.holdings.barred.get(&home).copied();
        if barred.is_some_and(|(_, day)| self.day < day + rules().rents.closed_days) {
            return None;
        }
        let most = self.income(home) * rules().homes.most_rent_permille / 1_000;
        let empty = street.standing.iter().copied();
        empty
            .filter(|&house| street.households(house) == 0)
            .filter(|&house| {
                self.payee(self.holdings.all[house].parts[0].owner)
                    .is_some()
            })
            .filter(|&house| barred.is_none_or(|(old, _)| old != house))
            .map(|house| (self.holdings.all[house].rent, house))
            .filter(|&(rent, _)| rent <= most)
            .min()
            .map(|(_, house)| Roof::Rented(house))
    }

    /// Room in the house of a parent, a child, a brother or a sister.
    fn kind_roof(&self, world: &World, home: usize, street: &Street) -> Option<Roof> {
        let town = self.homes[home].town;
        let hosts = self.kin_homes(world, home).filter(|&host| {
            let house = self.host_house(host, town);
            host != home
                && house.is_some_and(|house| street.households(house) < rules().homes.households)
        });
        hosts.min().map(Roof::Lodging)
    }

    /// An empty house of the town's, which lets it be used.
    fn public_roof(&self, _town: usize, street: &Street) -> Option<Roof> {
        let mut empty = street.standing.iter().copied();
        empty
            .find(|&house| {
                street.households(house) == 0
                    && self
                        .payee(self.holdings.all[house].parts[0].owner)
                        .is_none()
            })
            .map(Roof::Rented)
    }

    /// Whoever can pay for it starts a house, unless one of theirs is already on its way.
    pub(super) fn raise_house(
        &mut self,
        world: &World,
        home: usize,
        town: usize,
        crews: usize,
    ) -> bool {
        let coming = |dwelling: &Dwelling| {
            let house = dwelling.holding.map(|id| &self.holdings.all[id as usize]);
            !matches!(dwelling.fallen, Some(Fall::Abandoned(_)))
                && house.is_some_and(|house| self.own_permille(home, house) > 0)
        };
        if crews == 0
            || !self.wood_for_houses(town)
            || self.scene.houses[town].iter().any(coming)
            || !self.pay_works(home, town, false)
        {
            return false;
        }
        let heads = self.heads(world, home);
        let dwelling = self.start_house(town);
        self.new_house(town, dwelling, &heads);
        self.own_house_begun(world, town, &heads);
        true
    }
}

#[cfg(test)]
pub(super) mod tests;
