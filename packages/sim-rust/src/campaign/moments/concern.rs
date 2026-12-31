//! Who and what a decision is about, for whoever draws it: only what its card already says.
//! What is decided and told to nobody (whether the watch will notice, a denial be believed or a
//! hidden levy found out, and what character would do) has no place here.
use super::*;

/// What is asked about a table of the town.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableCard {
    Begin,
    Join,
    Take,
}

/// What the followed life is being asked, and who has to do with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Concern {
    /// A decision card of need (`cards.rs`): who could lend, of the family and of the town.
    Hunger {
        kin: Option<usize>,
        neighbour: Option<usize>,
    },
    Illness,
    /// A rank lost in this trade.
    Fall {
        track: usize,
    },
    /// Someone of the home whose coins are within reach.
    Temptation {
        owner: usize,
    },
    Match {
        other: usize,
    },
    /// A seat of a trade they give, to one of these.
    Seat {
        track: usize,
        best: usize,
        other: Option<usize>,
    },
    /// A seat of a trade they are given: by whom (`None`, by their workmates), and who comes next.
    Offer {
        track: usize,
        judge: Option<usize>,
        next: Option<usize>,
    },
    Accusation {
        accuser: usize,
        coins: u64,
    },
    Levy {
        town: usize,
        due: u64,
    },
    Plea {
        asker: usize,
        coins: u64,
    },
    Leaving {
        origin: usize,
        destination: usize,
    },
    Rising {
        town: usize,
        leader: Option<usize>,
        ruler: Option<usize>,
    },
    /// The trades they can begin with: the one they took, the one of the home and another.
    Trade {
        taken: usize,
        home: Option<usize>,
        other: Option<usize>,
    },
    /// Who is at the door: a friend in trouble, or a rival who comes to argue.
    Visit {
        visitor: usize,
        quarrel: bool,
    },
    /// Who owes them rent (`owed`), or whom they owe it.
    Rent {
        other: usize,
        owed: bool,
        house: usize,
    },
    /// A thing somebody wants of theirs (`sells`), or that somebody or the town has on sale.
    Deal {
        other: Option<usize>,
        holding: usize,
        sells: bool,
    },
    /// The workshop they run: what there is to decide, and about whom.
    Shop {
        kind: WorkshopKind,
        matter: ShopMatter,
        other: Option<usize>,
        /// For a free place: who knows most, costs least and needs it most.
        picks: Option<[usize; 3]>,
    },
    /// A table to begin after what happened to this person, to help them pay for or to take on from them.
    Custom {
        other: usize,
        table: TableCard,
    },
    /// From here on, those of childhood: who is ill at home.
    SickParent {
        parent: usize,
    },
    /// Who fought, and the parent who thinks it was them.
    Blamed {
        sibling: usize,
        parent: usize,
    },
    Dare {
        mate: usize,
    },
    Bully {
        rival: usize,
    },
    /// The friend whose family leaves for another town.
    Goodbye {
        friend: usize,
        destination: usize,
    },
}

impl Campaign {
    fn concern(&self, world: &World, person: usize) -> Option<Concern> {
        let moment = &self.moments.waiting[self.waiting_for(world, person)?];
        Some(match moment.about {
            About::Theft { victim, .. } => Concern::Temptation {
                owner: *self.homes[victim].members.first()?,
            },
            About::Match { other } => Concern::Match { other },
            About::Seat { seat, best, other } => Concern::Seat {
                track: seat.track,
                best,
                other,
            },
            // Who had more merit and was passed over is not on the card.
            About::Offer { seat, next, .. } => Concern::Offer {
                track: seat.track,
                judge: seat.judge,
                next,
            },
            // Whoever asks: the one robbed, or a neighbour who believes the tale.
            About::Accusation { tale, asker, .. } => Concern::Accusation {
                accuser: asker,
                coins: self.tales[tale].taken,
            },
            About::Levy(ref levy) => Concern::Levy {
                town: levy.town,
                due: levy.due,
            },
            About::Plea { asker, amount, .. } => Concern::Plea {
                asker,
                coins: amount,
            },
            About::Leaving(leaving) => Concern::Leaving {
                origin: leaving.origin,
                destination: leaving.destination,
            },
            About::Rising { town, .. } => Concern::Rising {
                town,
                leader: self.rebellion(town).map(|war| war.organizer),
                ruler: self.seat(town).map(|seat| seat.ruler),
            },
            About::Trade {
                taken, home, other, ..
            } => Concern::Trade { taken, home, other },
            About::Visit { visitor, quarrel } => Concern::Visit { visitor, quarrel },
            About::Property(ref ask) => self.property_concern(world, ask)?,
            About::Shop(ref ask) => Concern::Shop {
                kind: ask.kind,
                matter: ask.matter,
                other: ask.other,
                picks: (ask.matter == ShopMatter::Hire).then_some(ask.picks),
            },
            About::Custom(ask) => self.custom_concern(ask)?,
            // Whether a dare or a fight would end in a wound is not on the card.
            About::Young(what) => what.concern(),
        })
    }
}

impl World {
    /// What the moment that waits for this person is about, or else their decision card.
    pub fn concern(&self, person: usize) -> Option<Concern> {
        let campaign = self.campaign.as_ref().filter(|_| !self.finished())?;
        campaign
            .concern(self, person)
            .or_else(|| campaign.card_concern(self, person))
    }
}
