//! What property is to people (`psyche.rs`): which of its news is good or bad, and for whom. It only
//! says so: no rule of property reads it, and with the inner life off nothing here does anything.
use super::*;

/// The tones of `EventKind::Holding` (`data/people/psyche.json`).
const HOME: i8 = 1;
const LAND: i8 = 2;
pub(super) const LEFT: i8 = 3;
pub(super) const FORGIVEN: i8 = 4;
pub(super) const OWES: i8 = -1;
pub(super) const PUT_OUT: i8 = -2;
pub(super) const SEIZED: i8 = -3;

/// Who is touched by a sale, looked up before it.
pub(super) struct Sale {
    kind: HoldingKind,
    /// The buyers had none of the kind: it is a home or land of their own, and not trade.
    first: bool,
    /// Who loses what they lived in or worked.
    lost: Vec<usize>,
}

impl Campaign {
    pub(super) fn before_sale(&self, holding: usize, home: usize) -> Option<Sale> {
        if !self.psyche_enabled() {
            return None;
        }
        let kind = self.holdings.all[holding].kind;
        let lost = self.landlord(holding).filter(|&seller| {
            let theirs = self.lives[seller].household;
            self.uses(theirs, holding)
        });
        Some(Sale {
            kind,
            first: !self.owns_a(home, kind),
            lost: lost.into_iter().collect(),
        })
    }

    fn owns_a(&self, home: usize, kind: HoldingKind) -> bool {
        let mut all = self.holdings.all.iter();
        all.any(|thing| thing.kind == kind && !thing.gone && self.own_permille(home, thing) > 0)
    }

    pub(super) fn after_sale(&mut self, event: usize, sale: Option<Sale>, buyers: &[usize]) {
        let Some(sale) = sale.filter(|sale| sale.first || !sale.lost.is_empty()) else {
            return;
        };
        let buyers = if sale.first {
            buyers.to_vec()
        } else {
            Vec::new()
        };
        self.psyche_tone(event, tone_of(sale.kind));
        self.psyche_between(event, buyers, sale.lost);
    }

    /// Whoever starts a house of their own with nobody selling it: nothing else tells of it.
    pub(super) fn own_house_begun(&mut self, world: &World, town: usize, heads: &[usize]) {
        let head = world.people[heads[0]].name(heads[0]);
        if let Some(event) = self.psyche_own_home(town, heads, &head) {
            self.psyche_tone(event, HOME);
        }
    }
}

fn tone_of(kind: HoldingKind) -> i8 {
    match kind {
        HoldingKind::House => HOME,
        HoldingKind::Field => LAND,
    }
}

/// What the tests of the inner life ask of property.
#[cfg(test)]
impl Campaign {
    pub(in super::super) fn test_owned_by_town(&mut self, home: usize) {
        for id in 0..self.holdings.all.len() {
            if self.own_permille(home, &self.holdings.all[id]) > 0 {
                let (owner, permille) = (Owner::Town(self.holdings.all[id].town), 1_000);
                self.holdings.all[id].parts = vec![Part { owner, permille }];
            }
        }
    }

    pub(in super::super) fn test_roof(&mut self, home: usize, roof: Roof) {
        self.holdings.set_roof(home, roof);
    }

    pub(in super::super) fn test_sale(&mut self, world: &World, holding: usize, home: usize) {
        self.change_hands(world, holding, home, 10, None);
    }

    pub(in super::super) fn test_house(&mut self, world: &World, home: usize) {
        let town = self.homes[home].town;
        assert!(self.raise_house(world, home, town, 1));
    }

    pub(in super::super) fn test_rent(
        &mut self,
        world: &World,
        home: usize,
        house: usize,
        end: Option<Mercy>,
    ) {
        let Some(mercy) = end else {
            let line = &rules().rents.owes;
            let event = self.tell_rent(world, home, house, line, None, Some(OWES));
            let mut owed = rent::Arrears::default();
            (owed.event, owed.house) = (Some(event), house);
            self.holdings.arrears.insert(home, owed);
            return;
        };
        self.settle_arrears(world, home, house, mercy);
    }
}
