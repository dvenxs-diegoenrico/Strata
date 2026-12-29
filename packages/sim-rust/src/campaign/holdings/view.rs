//! What the panels, the map and the reports read about property. Nothing here changes anything.
use super::*;

/// A household that owes rent: which, how much and for how many months.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owing {
    pub household: usize,
    pub coins: u64,
    pub months: u32,
}

impl Holding {
    /// What it gave its owners in the last twelve months.
    pub fn year(&self) -> u64 {
        self.earned.iter().map(|&coins| u64::from(coins)).sum()
    }

    /// The coin its owners were paid for it in the last twelve months.
    pub fn paid(&self) -> u64 {
        self.paid.iter().map(|&coins| u64::from(coins)).sum()
    }
}

impl Campaign {
    /// What a household was left by all it owns in the last twelve months, in coin.
    pub fn property_year(&self, household: usize) -> i64 {
        let takings = self.holdings.takings.get(household);
        takings.map_or(0, |months| months.iter().sum())
    }

    /// The plots of a piece of ground.
    pub fn plots_at(&self, tile: usize) -> Vec<usize> {
        let all = self.holdings.all.iter().enumerate();
        all.filter(|(_, h)| h.kind == HoldingKind::Field && h.tile == tile && !h.gone)
            .map(|(id, _)| id)
            .collect()
    }

    /// Who decides in a household, if somebody lives there.
    pub fn head_of(&self, world: &World, household: usize) -> Option<usize> {
        let members = &self.homes.get(household)?.members;
        (!members.is_empty()).then(|| self.heads(world, household)[0])
    }

    /// Since what day somebody works the field they work.
    pub fn working_since(&self, person: usize) -> Option<u32> {
        match self.holdings.toil.get(person)? {
            fields::Toil::On { since, .. } => Some(*since),
            _ => None,
        }
    }

    /// Who owes the rent of a house.
    pub fn owing(&self, house: usize) -> Vec<Owing> {
        let homes = self.households_in(house).into_iter();
        homes
            .filter_map(|household| {
                let arrears = self.holdings.arrears.get(&household)?;
                Some(Owing {
                    household,
                    coins: arrears.coins,
                    months: arrears.months,
                })
            })
            .collect()
    }

    /// How much of a thing belongs to somebody's household, in permille.
    pub fn household_part(&self, person: usize, holding: usize) -> u32 {
        let home = self.lives[person].household;
        self.own_permille(home, &self.holdings.all[holding])
    }

    /// Everything somebody's household has a part in, ascending.
    pub fn household_holdings(&self, person: usize) -> Vec<usize> {
        let all = self.holdings.all.iter().enumerate();
        all.filter(|(id, h)| !h.gone && self.household_part(person, *id) > 0)
            .map(|(id, _)| id)
            .collect()
    }

    /// What a household still owes its town for what it inherited.
    pub fn inheritance_due(&self, household: usize) -> u64 {
        let due = self.holdings.dues.get(&household);
        due.map_or(0, |&(coins, _)| coins)
    }

    /// Every household's roof and what it owes for it and to its town, as numbers in a fixed order:
    /// what tells one state of the property rules from another (`replay::state_digest`).
    pub(crate) fn roofs_and_debts(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for roof in &self.holdings.roofs {
            out.extend(match *roof {
                Roof::Own(house) => [0, house as u32],
                Roof::Rented(house) => [1, house as u32],
                Roof::Lodging(host) => [2, host as u32],
                Roof::Rough => [3, 0],
            });
        }
        for (&home, owed) in &self.holdings.arrears {
            out.extend([home as u32, owed.coins as u32, owed.months]);
        }
        for (&home, &(coins, since)) in &self.holdings.dues {
            out.extend([home as u32, coins as u32, since]);
        }
        out
    }

    /// Things sold and families put out so far.
    pub fn holding_sales(&self) -> u32 {
        self.holdings.sales
    }

    pub fn put_out_total(&self) -> u32 {
        self.holdings.evictions
    }

    /// Whether somebody's household sees to its own things, and not its character.
    pub fn minds_property(&self, person: usize) -> bool {
        let home = self.lives[person].household;
        self.holdings.minded.contains_key(&home)
    }
}
