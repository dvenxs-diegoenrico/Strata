//! The table itself. What it will be is worked out first (`laying`), without touching anything, and laid
//! exactly so: whoever asks the evening before is told what the town then does, unless the day changes it.
use super::*;

/// How many others somebody thinks something of; `people.rs` lets one go to make room for another.
const KNOWN: usize = 8;

/// How a custom's day goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// The custom as it is once the day is over.
    pub custom: Custom,
    /// The homes that pay and how much, in ascending order.
    pub pays: Vec<(usize, u64)>,
    /// Who eats, the hungriest first.
    pub eats: Vec<usize>,
    /// Grain taken from the store, in tenths of a ration.
    pub grain: u32,
    /// It passes to another keeper today.
    pub handed_on: bool,
    /// Somebody was hungry and there was no bread, or nobody to pay for it.
    pub missed: bool,
    /// It is laid no more: nobody goes on with it, its day is kept no longer or there was no bread for
    /// too many years.
    pub ends: bool,
    /// The town does not keep any more the day it was laid on.
    pub forgotten: bool,
}

impl Campaign {
    /// Every day: the tables that fall on it are laid.
    pub(in super::super) fn lay_tables(&mut self, world: &World) {
        if !self.customs.on {
            return;
        }
        self.customs.today.clear();
        // From the last, as one can end.
        for place in (0..self.customs.kept.len()).rev() {
            let custom = &self.customs.kept[place];
            if self.day > custom.since && self.falls_today(custom) {
                self.hold_table(world, place);
            }
        }
    }

    /// The day of the year of a table, if the town still keeps the day it is laid on.
    pub(super) fn day_of_table(&self, custom: &Custom) -> Option<u32> {
        match custom.about {
            None => Some(rules().kinds[custom.kind as usize].of_year),
            Some(kind) => {
                let day = self.days_kept(custom.town).find(|day| day.kind == kind)?;
                Some(day.about % DAYS_PER_YEAR)
            }
        }
    }

    fn falls_today(&self, custom: &Custom) -> bool {
        // With its day forgotten, it ends on the turn of the year.
        self.day_of_table(custom).unwrap_or(0) == self.day % DAYS_PER_YEAR
    }

    /// What this table is if it is laid with things as they stand.
    pub(super) fn laying(&self, world: &World, custom: &Custom) -> Table {
        let rule = &rules().table;
        let town = custom.town;
        let mut custom = custom.clone();
        let here = |id: usize| world.people[id].died.is_none() && world.people[id].town == town;
        let stays = here(custom.keeper);
        let next = if stays {
            Some(custom.keeper)
        } else {
            self.next_keeper(world, &custom)
        };
        let forgotten = self.day_of_table(&custom).is_none();
        let ends = next.is_none() || forgotten;
        let mut table = Table {
            handed_on: !stays && !ends,
            ends,
            forgotten,
            missed: false,
            pays: Vec::new(),
            eats: Vec::new(),
            grain: 0,
            custom: custom.clone(),
        };
        if table.handed_on {
            custom.keeper = next.unwrap_or(custom.keeper);
            custom.refused.clear();
            custom.said.clear();
            custom.heir = None;
        }
        if !table.ends {
            let mut hungry: Vec<usize> = world.residents(town).collect();
            hungry.retain(|&id| self.lives[id].hunger >= rule.hunger);
            hungry.sort_by_key(|&id| (std::cmp::Reverse(self.lives[id].hunger), id));
            let shares = self.what_homes_give(world, &custom);
            let each = u64::from(self.markets[town].price) * u64::from(rule.portions);
            let mut purse: u64 = shares.iter().map(|&(_, share)| share).sum();
            let mut store = self.grain_on_sale(town);
            for &id in &hungry {
                // Whoever was born today has none of their own yet.
                let ration = self.rations.get(id).copied().unwrap_or(1).max(1);
                let need = ration * rule.portions;
                if purse < each || store < need {
                    break;
                }
                purse -= each;
                store -= need;
                table.grain += need;
                table.eats.push(id);
            }
            table.pays = split(&shares, each * table.eats.len() as u64);
            table.missed = table.eats.is_empty() && !hungry.is_empty();
            custom.missed = if table.missed { custom.missed + 1 } else { 0 };
            custom.times += u32::from(!table.missed);
            custom.fed = table.eats.len() as u32;
            for &(home, _) in &table.pays {
                match custom.homes.binary_search_by_key(&home, |&(home, _)| home) {
                    Ok(place) => custom.homes[place].1 += 1,
                    Err(place) => custom.homes.insert(place, (home, 1)),
                }
            }
            table.ends = custom.missed >= rules().ends.missed;
        }
        table.custom = custom;
        table
    }

    /// Grain anybody can buy: the pósito's is not for sale.
    fn grain_on_sale(&self, town: usize) -> u32 {
        let store = self.markets[town].grain;
        if self.posito_on {
            store.saturating_sub(self.posito[town])
        } else {
            store
        }
    }

    /// What each home can give: the keeper's, those with an adult who thinks well of them, and the
    /// followed one if it chose to.
    pub(super) fn what_homes_give(&self, world: &World, custom: &Custom) -> Vec<(usize, u64)> {
        let own = self.lives[custom.keeper].household;
        let mut homes: Vec<usize> = self.active_homes.clone();
        homes.sort_unstable();
        let gives = homes.into_iter().filter_map(|home| {
            let said = custom.said.iter().find(|(id, _)| *id == home);
            let helps = said.and_then(|&(_, helps)| helps);
            let joins = self.homes[home].town == custom.town
                && (home == own
                    || helps.unwrap_or_else(|| self.home_likes(world, home, custom.keeper)));
            let share = if joins { self.could_give(home) } else { 0 };
            (share > 0).then_some((home, share))
        });
        gives.collect()
    }

    /// Whether an adult of a home thinks well enough of a keeper to help them.
    pub(super) fn home_likes(&self, world: &World, home: usize, keeper: usize) -> bool {
        let month = self.day / DAYS_PER_MONTH;
        self.homes[home].members.iter().any(|&id| {
            world.people[id].age(month) >= 16 && self.opinion_of(id, keeper) >= rules().joins.likes
        })
    }

    /// What a home could give to a table today: nothing with somebody hungry in it.
    pub(super) fn could_give(&self, home: usize) -> u64 {
        let rule = &rules().joins;
        let hungry = |&id: &usize| self.lives[id].hunger >= rules().table.hunger;
        if self.homes[home].members.iter().any(hungry) {
            return 0;
        }
        let bread = self.bread_cost(home);
        let spare = self.purse(home).saturating_sub(rule.keep_days * bread);
        spare.min(rule.share_days * bread)
    }

    /// Of the adults of the homes that have paid for it, whoever has the most years of it at home, then
    /// whoever thought best of the last keeper; never of a home that has said no.
    pub(super) fn next_keeper(&self, world: &World, custom: &Custom) -> Option<usize> {
        let month = self.day / DAYS_PER_MONTH;
        let paid = custom.homes.iter();
        let paid = paid.filter(|(home, years)| *years > 0 && !custom.refused.contains(home));
        let adults = paid.flat_map(|&(home, years)| {
            let members = self.homes[home].members.iter();
            members.map(move |&id| (years, id))
        });
        let adults = adults.filter(|&(_, id)| {
            let person = &world.people[id];
            person.died.is_none() && person.town == custom.town && person.age(month) >= 16
        });
        let best = adults.max_by_key(|&(years, id)| {
            let thought = self.opinion_of(id, custom.keeper);
            // Whoever said yes to it has it, whatever changes overnight.
            let said_yes = custom.heir == Some(id);
            (said_yes, years, thought, std::cmp::Reverse(id))
        });
        best.map(|(_, id)| id)
    }

    fn hold_table(&mut self, world: &World, place: usize) {
        let rule = &rules().table;
        let before = self.customs.kept[place].clone();
        let mut table = self.laying(world, &before);
        let town = before.town;
        for &(home, coins) in &table.pays {
            self.homes[home].coins -= coins;
            self.markets[town].firm += coins;
            self.markets[town].month.paid += coins;
            self.customs.totals.coins += coins;
        }
        self.markets[town].grain -= table.grain;
        self.markets[town].month.demand += table.grain;
        self.markets[town].month.sold += table.grain;
        let keeper = table.custom.keeper;
        for &id in &table.eats {
            let life = &mut self.lives[id];
            let fed = HUNGER_FED.saturating_mul(rule.portions.min(20) as u8);
            life.hunger = life.hunger.saturating_sub(fed);
            if life.hunger == 0 {
                life.unfed_no_grain = 0;
                life.unfed_unaffordable = 0;
            }
            self.grateful(id, keeper);
        }
        let text = words(world, &before, &table);
        let cause = Some(before.last.unwrap_or(before.event));
        let who: &[usize] = if table.ends && !table.missed {
            &[]
        } else {
            &[keeper]
        };
        let told = self.event_add(EventKind::Custom, Some(town), who, cause, text);
        table.custom.last = Some(told);
        self.fame_fed(town, keeper, table.eats.len() as u32, told);
        let news = table.ends
            || table.handed_on
            || table.missed
            || table.custom.times == 1
            || table.custom.times.is_multiple_of(rule.told_every);
        if !news {
            self.customs.routine.push(told);
        }
        let totals = &mut self.customs.totals;
        totals.laid += u32::from(!table.missed && !table.ends);
        totals.missed += u32::from(table.missed);
        totals.handed_on += u32::from(table.handed_on);
        totals.fed += table.eats.len() as u32;
        totals.ended += u32::from(table.ends);
        if table.ends {
            self.customs.kept.remove(place);
        } else {
            self.customs.kept[place] = table.custom.clone();
        }
        self.customs.today.push(table);
    }

    /// Whoever ate thinks a little better of the keeper. Nobody is forgotten to make room for it.
    fn grateful(&mut self, id: usize, keeper: usize) {
        let rule = &rules().table;
        let known = &self.lives[id].opinions;
        let room = known.len() < KNOWN || known.iter().any(|&(person, _)| person == keeper);
        let now = self.opinion_of(id, keeper);
        if id != keeper && room && now < rule.bond_to {
            // Before the inner life was in the game, this wrapped round for whoever hated the keeper, who
            // came to hate them more. The games saved then are replayed as they were lived.
            let to_go = if self.psyche_enabled() {
                rule.bond_to.saturating_sub(now)
            } else {
                rule.bond_to.wrapping_sub(now)
            };
            self.move_opinion(id, keeper, rule.bond.min(to_go));
        }
    }
}

/// Each home pays the same part of what it could give; between them, exactly the cost.
pub(super) fn split(shares: &[(usize, u64)], cost: u64) -> Vec<(usize, u64)> {
    let whole: u64 = shares.iter().map(|&(_, share)| share).sum();
    let (mut seen, mut paid) = (0, 0);
    let parts = shares.iter().filter_map(|&(home, share)| {
        seen += share;
        let so_far = (u128::from(cost) * u128::from(seen) / u128::from(whole.max(1))) as u64;
        let part = so_far - paid;
        paid = so_far;
        (part > 0).then_some((home, part))
    });
    parts.collect()
}

/// What the chronicle says of it.
fn words(world: &World, before: &Custom, table: &Table) -> String {
    let town = TOWN_NAMES[before.town];
    let name = before.kind.name();
    let person = |id: usize| world.people[id].name(id);
    let (old, keeper) = (person(before.keeper), person(table.custom.keeper));
    if table.ends && !table.missed {
        let why = if table.forgotten {
            "el pueblo ya no guarda el día en que se ponía".to_owned()
        } else {
            format!("la guardaba {old}, y nadie la toma")
        };
        return format!("Se acaba en {town} {name}: {why}.");
    }
    let takes = if table.handed_on {
        format!("{keeper} toma de {old} {name}. ")
    } else {
        String::new()
    };
    if table.missed {
        let last = if table.ends {
            format!(" Van {} años seguidos, y se deja.", table.custom.missed)
        } else {
            String::new()
        };
        return format!("{takes}Este año {keeper} no puede poner en {town} {name}: falta pan o con qué pagarlo.{last}");
    }
    let eat = match table.eats.len() {
        0 => return format!("{takes}{keeper} pone en {town} {name}, y nadie pasa hambre."),
        1 => "come 1 persona".to_owned(),
        many => format!("comen {many} personas"),
    };
    let homes = match table.pays.len() {
        1 => "la paga 1 casa".to_owned(),
        many => format!("la pagan {many} casas"),
    };
    format!("{takes}{keeper} pone en {town} {name}: {eat} y {homes}.")
}
