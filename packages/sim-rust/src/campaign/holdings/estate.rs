//! What becomes of holdings when an owner dies, what the dead owed the town for them, and the turn
//! of the year in a riot.
use super::felt::{LEFT, SEIZED};
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Estates {
    pub partner_permille: u16,
    pub owners: usize,
    /// Days a household has to pay what it owes the town for what it inherited.
    pub grace_days: u32,
    /// Share of the hardest rents that a riot puts back to the custom.
    pub riot_permille: usize,
    pub inherited: String,
    pub heirless: String,
    pub seized: String,
}

impl Campaign {
    /// The levy on a dead person's holdings, over what the coin already filled of the exemption.
    /// What their coin cannot pay, their heirs owe.
    pub(in super::super) fn holdings_levy(
        &self,
        person: usize,
        exempt_left: u64,
        permille: u64,
    ) -> u64 {
        if self.holdings.on {
            self.holding_value(person).saturating_sub(exempt_left) * permille / 1_000
        } else {
            0
        }
    }

    /// Of some coins of a household, what is over the bread nobody takes from it for its holdings.
    pub(super) fn beyond_bread_in(&self, home: usize, coins: u64) -> u64 {
        let keep = self.bread_cost(home) * rules().prices.buyer_bread_days;
        coins.saturating_sub(keep)
    }

    /// What the monthly levy can take of a household: with holdings, never its bread.
    pub(in super::super) fn beyond_bread(&self, home: usize) -> u64 {
        let means = self.means(home);
        if self.holdings.on {
            self.beyond_bread_in(home, means)
        } else {
            means
        }
    }

    pub(in super::super) fn owe_town(&mut self, home: usize, coins: u64) {
        if coins > 0 {
            let day = self.day;
            let due = self.holdings.dues.entry(home).or_insert((0, day));
            // What is inherited later brings its own time to pay.
            *due = (due.0 + coins, day);
        }
    }

    /// A household joined another: so does what it owes.
    pub(in super::super) fn holdings_moved(&mut self, home: usize, to: usize) {
        if let Some((coins, _)) = self.holdings.dues.remove(&home) {
            self.owe_town(to, coins);
        }
    }

    /// Each of a dead person's parts goes where their coin did: a third to the partner and the
    /// rest among the children, or all to whichever there is, or to the town.
    pub(in super::super) fn inherit_holdings(
        &mut self,
        world: &World,
        dead: usize,
        partner: Option<usize>,
        children: &[usize],
        cause: usize,
    ) {
        if !self.holdings.on {
            return;
        }
        let theirs = self.holdings_of(dead);
        if theirs.is_empty() {
            return;
        }
        let rule = &rules().estates;
        let town = world.people[dead].town;
        let heirs: Vec<usize> = partner
            .into_iter()
            .chain(children.iter().copied())
            .collect();
        let names = |ids: &[usize]| {
            let names: Vec<String> = ids.iter().map(|&id| world.people[id].name(id)).collect();
            names.join(", ")
        };
        let line = if heirs.is_empty() {
            &rule.heirless
        } else {
            &rule.inherited
        };
        let text = line
            .replace("{name}", &world.people[dead].name(dead))
            .replace("{town}", TOWN_NAMES[town])
            .replace("{heirs}", &names(&heirs))
            .replace("{count}", &self::estate_count(theirs.len()));
        let actors: Vec<usize> = std::iter::once(dead).chain(heirs.iter().copied()).collect();
        let event = self.event_add(EventKind::Holding, Some(town), &actors, Some(cause), text);
        if !heirs.is_empty() {
            self.psyche_tone(event, LEFT);
        }
        for id in theirs {
            let town = self.holdings.all[id].town;
            let mut left = 0;
            self.holdings.all[id].parts.retain(|part| {
                let mine = part.owner == Owner::Person(dead);
                left += if mine { part.permille } else { 0 };
                !mine
            });
            let learnt = if heirs.is_empty() && left > 0 {
                self.shop_heir(world, id, dead, event)
            } else {
                None
            };
            let mut give = |owner, permille| {
                if permille > 0 {
                    self.holdings.all[id].parts.push(Part { owner, permille });
                }
            };
            if let Some(partner) = partner {
                let share = if children.is_empty() {
                    left
                } else {
                    (u32::from(left) * u32::from(rule.partner_permille) / 1_000) as u16
                };
                give(Owner::Person(partner), share);
                left -= share;
            }
            for (n, &child) in children.iter().enumerate() {
                let waiting = (children.len() - n) as u16;
                let share = left.div_ceil(waiting);
                give(Owner::Person(child), share);
                left -= share;
            }
            give(learnt.map_or(Owner::Town(town), Owner::Person), left);
            self.holdings.offers.remove(&id);
            self.holdings.all[id].tell(event);
            self.gather_parts(id);
        }
    }

    /// Adds up what each owner has and leaves at most four: the largest buys out the smallest, for
    /// what its purse can spare.
    pub(super) fn gather_parts(&mut self, holding: usize) {
        let mut sums: BTreeMap<Owner, u16> = BTreeMap::new();
        for part in &self.holdings.all[holding].parts {
            *sums.entry(part.owner).or_default() += part.permille;
        }
        let part = |(owner, permille)| Part { owner, permille };
        let mut parts: Vec<Part> = sums.into_iter().map(part).collect();
        parts.sort_by_key(|part| (std::cmp::Reverse(part.permille), part.owner));
        while parts.len() > rules().estates.owners {
            let small = parts.pop().expect("more than four");
            parts[0].permille += small.permille;
            let (Some(from), Some(to)) = (self.payee(parts[0].owner), self.payee(small.owner))
            else {
                continue;
            };
            let keep = self.bread_cost(from) * rules().prices.buyer_bread_days;
            let value = self.part_value(holding, u32::from(small.permille));
            let coins = value.min(self.purse(from).saturating_sub(keep));
            self.homes[from].coins -= coins;
            self.homes[to].coins += coins;
        }
        self.holdings.all[holding].parts = parts;
    }

    /// What households owe the town for what they inherited: paid as they can, and taken in kind
    /// when the time is up.
    pub(super) fn collect_dues(&mut self, world: &World) {
        self.holdings.dues.retain(|_, due| due.0 > 0);
        for (home, (owed, since)) in std::mem::take(&mut self.holdings.dues) {
            if self.homes[home].members.is_empty() {
                continue;
            }
            let town = self.homes[home].town;
            let paid = owed.min(self.beyond_bread_in(home, self.purse(home)));
            self.homes[home].coins -= paid;
            self.treasury[town] += paid;
            self.state_totals.estate_levy += paid;
            let owed = owed - paid;
            if owed == 0 {
                continue;
            }
            if self.day < since + rules().estates.grace_days {
                self.holdings.dues.insert(home, (owed, since));
            } else {
                self.seize(world, home, owed);
            }
        }
    }

    /// The town takes the cheapest of a household's holdings that covers what it owes, or else the
    /// dearest, and gives back the rest as far as the treasury goes.
    fn seize(&mut self, world: &World, home: usize, owed: u64) {
        let mut theirs: Vec<(u64, usize)> = (0..self.holdings.all.len())
            .filter(|&id| !self.holdings.all[id].gone)
            .map(|id| (self.own_permille(home, &self.holdings.all[id]), id))
            .filter(|&(part, _)| part > 0)
            .map(|(part, id)| (self.part_value(id, part), id))
            .collect();
        theirs.sort_unstable();
        let covers = theirs.iter().find(|&&(value, _)| value >= owed);
        let Some(&(value, id)) = covers.or(theirs.last()) else {
            return;
        };
        let town = self.holdings.all[id].town;
        let of_the_house = |owner: Owner| self.payee(owner) == Some(home);
        let mut parts = self.holdings.all[id].parts.clone();
        for part in &mut parts {
            if of_the_house(part.owner) {
                part.owner = Owner::Town(town);
            }
        }
        self.holdings.all[id].parts = parts;
        self.gather_parts(id);
        self.holdings.offers.remove(&id);
        let back = value.saturating_sub(owed).min(self.treasury[town]);
        self.treasury[town] -= back;
        self.homes[home].coins += back;
        let head = self.homes[home].members[0];
        let text = (rules().estates.seized)
            .replace("{name}", &world.people[head].name(head))
            .replace("{town}", TOWN_NAMES[town]);
        let event = self.event_add(EventKind::Holding, Some(town), &[head], None, text);
        self.psyche_tone(event, SEIZED);
        self.holdings.all[id].tell(event);
    }

    /// A riot puts the hardest rents of the town back to the custom, those of whoever put somebody
    /// out this year first.
    pub(in super::super) fn riot_rents(&mut self, town: usize) {
        let custom = |kind| match kind {
            HoldingKind::Field => rules().owner_permille,
            HoldingKind::House | HoldingKind::Workshop(_) => 1_000,
        };
        let all = self.holdings.all.iter().enumerate();
        let mut hard: Vec<(bool, u32, usize)> = all
            .filter(|(_, h)| h.town == town && !h.gone && h.rent_permille > custom(h.kind))
            .filter(|(_, h)| matches!(h.parts[0].owner, Owner::Person(_)))
            .map(|(id, h)| {
                let over = u32::from(h.rent_permille) * 1_000 / u32::from(custom(h.kind).max(1));
                let owner = self.landlord(id);
                let put_out = owner.and_then(|id| self.holdings.put_out.get(&id));
                let lately = put_out.is_some_and(|&day| self.day < day + DAYS_PER_YEAR);
                (lately, over, id)
            })
            .collect();
        hard.sort_by_key(|&(lately, over, id)| (std::cmp::Reverse((lately, over)), id));
        let some = (hard.len() * rules().estates.riot_permille).div_ceil(1_000);
        for &(_, _, id) in &hard[..some] {
            let kind = self.holdings.all[id].kind;
            self.holdings.all[id].rent_permille = custom(kind);
            self.rent_house(id);
        }
    }
}

fn estate_count(things: usize) -> String {
    match things {
        1 => "una propiedad".into(),
        n => format!("{n} propiedades"),
    }
}
