//! Working the land: who works which field, what that ground pays, the owner's part and how the
//! ground bears it. A field never makes coin: it weighs its workers' part of the day's wages, and
//! its owners take theirs out of that.
use super::*;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Fields {
    pub places: usize,
    pub labourer_weight: u32,
    pub food_weight: u32,
    pub upkeep: u64,
    pub care: Care,
}

/// What a month does to a field, in permille of its condition.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Care {
    pub start: u16,
    pub floor: u16,
    pub worker: u16,
    pub let_out: u16,
    pub common: u16,
    pub kept: u32,
    pub own_hands: u32,
    pub idle: u32,
    pub unpaid: u32,
}

impl Fields {
    pub fn valid(&self) -> bool {
        self.places > 0
            && self.labourer_weight > 0
            && (1..=self.care.start).contains(&self.care.floor)
            && self.care.start <= 1_000
    }
}

/// How somebody who works in the fields stands on them, from the first to be moved to the last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    /// No land of their own nor let to them: they work where there is room.
    Labourer,
    Common,
    Tenant,
    /// Their household has a part in the field.
    Own,
}

/// A field's state after a month. Worked land gets back a part of what it has lost, so it settles
/// where its wear and its care meet. `own` is `None` on common land, or whether its owner's
/// household works it.
pub(super) fn worn(state: u16, own: Option<bool>, workers: u16, overwork: u16, paid: bool) -> u16 {
    let care = &rules().fields.care;
    let (loss, back) = match (workers, own) {
        (0, _) => (0, care.idle),
        (_, None) => (care.common, care.kept),
        (_, Some(_)) if !paid => (care.let_out, care.unpaid),
        (_, Some(true)) => (0, care.own_hands),
        (_, Some(false)) => (care.let_out, care.kept),
    };
    let loss = if workers > 0 {
        loss + care.worker * workers + overwork
    } else {
        0
    };
    let gain = u32::from(1_000 - state) * back / 1_000;
    (state + gain as u16)
        .saturating_sub(loss)
        .clamp(care.floor, 1_000)
}

/// Where a person works.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Toil {
    /// Not in the fields: at sea, in the woods, on the works, or too young or old.
    #[default]
    Elsewhere,
    Labourer,
    On {
        field: usize,
        since: u32,
    },
}

impl Campaign {
    fn toil(&self, person: usize) -> Toil {
        self.holdings.toil.get(person).copied().unwrap_or_default()
    }

    /// The field a person works, if any.
    pub fn field_of(&self, person: usize) -> Option<usize> {
        match self.toil(person) {
            Toil::On { field, .. } => Some(field),
            _ => None,
        }
    }

    /// Who works a field, ascending.
    pub fn workers_of(&self, holding: usize) -> Vec<usize> {
        let everyone = 0..self.holdings.toil.len();
        everyone
            .filter(|&id| self.field_of(id) == Some(holding))
            .collect()
    }

    /// How a person stands on the land; `None` for whoever does not work the fields.
    pub fn standing_of(&self, person: usize) -> Option<Standing> {
        match self.toil(person) {
            Toil::Elsewhere => None,
            Toil::Labourer => Some(Standing::Labourer),
            Toil::On { field, .. } => Some(self.standing_on(self.lives[person].household, field)),
        }
    }

    fn standing_on(&self, home: usize, field: usize) -> Standing {
        let holding = &self.holdings.all[field];
        if holding.parts[0].owner == Owner::Common {
            Standing::Common
        } else if self.own_permille(home, holding) > 0 {
            Standing::Own
        } else {
            Standing::Tenant
        }
    }

    /// How much of a holding belongs to people of a household, in permille.
    pub(super) fn own_permille(&self, home: usize, holding: &Holding) -> u32 {
        let ours = |part: &&Part| match part.owner {
            Owner::Person(id) => self.lives[id].death.is_none() && self.lives[id].household == home,
            Owner::Town(_) | Owner::Common => false,
        };
        let parts = holding.parts.iter().filter(ours);
        parts.map(|part| u32::from(part.permille)).sum()
    }

    /// What a day's work on a field weighs in its town's wages, in permille of any other trade's.
    pub(super) fn field_weight(&self, field: usize) -> u32 {
        let rule = &rules().fields;
        let holding = &self.holdings.all[field];
        let food = self.terrain.tiles[holding.tile].yields().food;
        rule.labourer_weight + rule.food_weight * food * u32::from(holding.condition) / 1_000
    }

    /// What a day's work weighs where a person works, in permille; 1 000 without the layer.
    pub fn land_weight(&self, person: usize) -> u32 {
        match self.toil(person) {
            Toil::Elsewhere => 1_000,
            Toil::Labourer => rules().fields.labourer_weight,
            Toil::On { field, .. } => self.field_weight(field),
        }
    }

    /// Whoever dies or leaves a town leaves its fields that day.
    pub(in super::super) fn leave_field(&mut self, person: usize) {
        if let Some(toil) = self.holdings.toil.get_mut(person) {
            *toil = Toil::default();
        }
    }

    /// A household left for another town: its roof and its fields are no longer theirs to use.
    pub(in super::super) fn leave_holdings(&mut self, home: usize) {
        if !self.holdings.on {
            return;
        }
        self.holdings.moving.remove(&home);
        self.holdings.set_roof(home, Roof::Rough);
        for id in self.homes[home].members.clone() {
            self.leave_field(id);
        }
    }

    /// How soon a person is called away from the fields to other work: whoever has no field first,
    /// then the newest on common land, then tenants, then owners. All alike without the layer.
    pub(in super::super) fn rooted(&self, person: usize) -> (u8, u32) {
        match (self.standing_of(person), self.toil(person)) {
            (Some(standing), Toil::On { since, .. }) => (standing as u8, u32::MAX - since),
            _ => (0, 0),
        }
    }

    /// The owners take their part of a day's wage out of their tenant's purse. Returns what is
    /// left to the worker.
    pub(in super::super) fn pay_owners(&mut self, person: usize, wage: u64) -> u64 {
        let Toil::On { field, .. } = self.toil(person) else {
            return wage;
        };
        if self.holdings.all[field].parts[0].owner == Owner::Common {
            return wage;
        }
        let home = self.lives[person].household;
        let month = ((self.day - 1) / DAYS_PER_MONTH % 12) as usize;
        let own = self.own_permille(home, &self.holdings.all[field]) > 0;
        let spare = self.past_the_bread(home);
        let holding = &mut self.holdings.all[field];
        let due = (wage * u64::from(holding.rent_permille) / 1_000).min(spare);
        // What it gives counts whoever works it. Nobody pays rent to themselves, so whatever they
        // say they would ask, their own work counts at the custom.
        let given = if own {
            wage * u64::from(usual_rent(HoldingKind::Field)) / 1_000
        } else {
            due
        };
        holding.earned[month] += given as u32;
        let (town, owners) = (holding.town, holding.parts.len());
        let mut left = wage;
        for n in 0..owners {
            let part = self.holdings.all[field].parts[n];
            let share = due * u64::from(part.permille) / 1_000;
            let payee = self.payee(part.owner);
            if payee == Some(home) {
                continue;
            }
            self.homes[home].coins -= share;
            match payee {
                Some(owner) => {
                    self.homes[owner].coins += share;
                    self.note_takings(owner, month, share as i64);
                }
                None => self.treasury[town] += share,
            }
            self.holdings.all[field].paid[month] += share as u32;
            left -= share;
        }
        left
    }

    /// Writes down what a thing left or cost the household that owns it.
    pub(super) fn note_takings(&mut self, home: usize, month: usize, coins: i64) {
        let takings = &mut self.holdings.takings;
        if takings.len() <= home {
            takings.resize(self.homes.len(), [0; 12]);
        }
        takings[home][month] += coins;
    }

    /// The household whose purse an owner's coin goes to; `None` when it is a town's.
    pub(super) fn payee(&self, owner: Owner) -> Option<usize> {
        match owner {
            Owner::Person(id) if self.lives[id].death.is_none() => Some(self.lives[id].household),
            _ => None,
        }
    }

    /// The state of a town's worked fields, by worker, against the first day's, in permille.
    pub(in super::super) fn ground_state(&self, town: usize) -> u32 {
        self.holdings.state[town]
    }

    /// The month's look at the land: it wears or rests, and then everyone finds their place on it.
    /// `overwork` is what each worked field loses to more hands than a town's usual, by town.
    pub(in super::super) fn monthly_fields(&mut self, world: &World, overwork: [u32; MAX_TOWNS]) {
        let month = (self.day / DAYS_PER_MONTH % 12) as usize;
        for holding in &mut self.holdings.all {
            holding.paid[month] = 0;
        }
        for takings in &mut self.holdings.takings {
            takings[month] = 0;
        }
        self.wear_fields(overwork);
        for town in 0..self.town_count {
            self.place_workers(world, town);
        }
        for holding in &mut self.holdings.all {
            holding.earned[month] = 0;
        }
    }

    fn wear_fields(&mut self, overwork: [u32; MAX_TOWNS]) {
        let cost = self.indexed(rules().fields.upkeep);
        let mut hands = vec![(0u16, false); self.holdings.all.len()];
        for id in 0..self.holdings.toil.len() {
            if let Toil::On { field, .. } = self.toil(id) {
                hands[field].0 += 1;
                hands[field].1 |= self.standing_of(id) == Some(Standing::Own);
            }
        }
        for (field, (workers, own)) in hands.into_iter().enumerate() {
            let holding = &self.holdings.all[field];
            if holding.kind != HoldingKind::Field {
                continue;
            }
            let (owner, town) = (holding.parts[0].owner, holding.town);
            let common = owner == Owner::Common;
            let paid = common || workers == 0 || self.keep_up(owner, town, cost);
            let own = (!common).then_some(own);
            let holding = &mut self.holdings.all[field];
            let extra = overwork[town] as u16;
            holding.condition = worn(holding.condition, own, workers, extra, paid);
        }
    }

    /// The first owner pays a month's care to the town's firm. False when they cannot.
    pub(super) fn keep_up(&mut self, owner: Owner, town: usize, cost: u64) -> bool {
        match self.payee(owner) {
            Some(home) if self.purse(home) >= cost => {
                self.homes[home].coins -= cost;
                let month = (self.day / DAYS_PER_MONTH % 12) as usize;
                self.note_takings(home, month, -(cost as i64));
            }
            None if self.treasury[town] >= cost => self.treasury[town] -= cost,
            _ => return false,
        }
        self.markets[town].firm += cost;
        true
    }

    /// Everyone who works a town's fields finds their place: they stay where they were, or take one
    /// of their own household's, or the one that leaves them most, or go without.
    pub(super) fn place_workers(&mut self, world: &World, town: usize) {
        let rule = &rules().fields;
        self.holdings.toil.resize(self.lives.len(), Toil::default());
        let roster = self.area_roster(world, town);
        let mut old = Vec::new();
        for id in 0..self.holdings.toil.len() {
            let theirs = match self.toil(id) {
                Toil::Elsewhere => false,
                Toil::Labourer => world.people[id].town == town,
                Toil::On { field, .. } => self.holdings.all[field].town == town,
            };
            if theirs {
                old.push((id, self.toil(id)));
                self.holdings.toil[id] = Toil::Elsewhere;
            }
        }
        let was = |id: usize| old.binary_search_by_key(&id, |&(id, _)| id).ok();
        let mut free: BTreeMap<usize, usize> = (0..self.holdings.all.len())
            .filter(|&id| self.holdings.all[id].town == town)
            .filter(|&id| self.holdings.all[id].kind == HoldingKind::Field)
            .map(|id| (id, rule.places))
            .collect();
        let mut looking = Vec::new();
        for (id, area) in roster {
            if area != Area::Fields {
                continue;
            }
            self.holdings.toil[id] = Toil::Labourer;
            let before = was(id).map(|at| old[at].1);
            let stays = match before {
                Some(Toil::On { field, since }) if self.takes_home(id, field) => {
                    take(&mut free, field).then_some(Toil::On { field, since })
                }
                _ => None,
            };
            match stays {
                Some(toil) => self.holdings.toil[id] = toil,
                None => looking.push(id),
            }
        }
        let mut own: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &field in free.keys() {
            for part in &self.holdings.all[field].parts {
                if let Some(home) = self.payee(part.owner) {
                    own.entry(home).or_default().push(field);
                }
            }
        }
        let since = self.day;
        looking.retain(|&id| {
            let fields = own.get(&self.lives[id].household);
            let field = fields.and_then(|f| f.iter().copied().find(|&f| take(&mut free, f)));
            if let Some(field) = field {
                self.holdings.toil[id] = Toil::On { field, since };
            }
            field.is_none()
        });
        // The rest find the same everywhere, so they take the places from the best down.
        let mut places: Vec<(u32, usize)> = free
            .iter()
            .filter(|&(_, &places)| places > 0)
            .map(|(&field, _)| (self.left_to_a_stranger(field), field))
            .filter(|&(leaves, _)| leaves > rule.labourer_weight)
            .collect();
        places.sort_by_key(|&(leaves, field)| (std::cmp::Reverse(leaves), field));
        let mut places = places
            .into_iter()
            .flat_map(|(_, field)| std::iter::repeat_n(field, free[&field]));
        for id in looking {
            let Some(field) = places.next() else { break };
            self.holdings.toil[id] = Toil::On { field, since };
        }
        self.holdings.state[town] = self.worked_state(town);
    }

    /// Whether a field still leaves a person more than a day labourer has. One's own always does.
    fn takes_home(&self, person: usize, field: usize) -> bool {
        self.standing_on(self.lives[person].household, field) == Standing::Own
            || self.left_to_a_stranger(field) > rules().fields.labourer_weight
    }

    /// What a day on a field leaves whoever has no part in it, in the measure of `field_weight`.
    pub(super) fn left_to_a_stranger(&self, field: usize) -> u32 {
        let (weight, holding) = (self.field_weight(field), &self.holdings.all[field]);
        match holding.parts[0].owner {
            Owner::Common => weight,
            _ => weight - weight * u32::from(holding.rent_permille) / 1_000,
        }
    }

    fn worked_state(&self, town: usize) -> u32 {
        let (mut sum, mut workers) = (0, 0);
        for id in 0..self.holdings.toil.len() {
            if let Toil::On { field, .. } = self.toil(id) {
                let holding = &self.holdings.all[field];
                if holding.town == town {
                    sum += u32::from(holding.condition);
                    workers += 1;
                }
            }
        }
        let start = u32::from(rules().fields.care.start);
        (sum * 1_000).checked_div(workers * start).unwrap_or(1_000)
    }
}

/// Takes one of a field's free places.
fn take(free: &mut BTreeMap<usize, usize>, field: usize) -> bool {
    match free.get_mut(&field) {
        Some(places) if *places > 0 => {
            *places -= 1;
            true
        }
        _ => false,
    }
}
