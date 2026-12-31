//! What a moment is about, and which rule each kind answers to: a new kind is named here and has
//! its own file.
use super::super::customs::Asked;
use super::super::goods::{ShopAsk, ShopMatter};
use super::super::holdings::Ask;
use super::young::Young;
use super::*;

#[derive(Clone, PartialEq, Eq)]
pub(super) enum About {
    /// The home, and whether the watch will notice: decided already, and told to nobody.
    Theft { victim: usize, noticed: bool },
    /// Who would marry them.
    Match { other: usize },
    /// A seat they give: who has most merit, and who else could have it.
    Seat {
        seat: Seat,
        best: usize,
        other: Option<usize>,
    },
    /// A seat they are offered, who comes next, and who had more merit.
    Offer {
        seat: Seat,
        next: Option<usize>,
        passed: Option<usize>,
    },
    /// The tale that names them, who asks, and whether a denial would be believed: decided already,
    /// and told to nobody.
    Accusation {
        tale: usize,
        asker: usize,
        believed: bool,
    },
    /// What their home owes the town and could hide.
    Levy(Levy),
    /// Someone whose home cannot pay its bread, the coins they ask for, how many days of it they
    /// buy, and the home they ask.
    Plea {
        asker: usize,
        amount: u64,
        days: u64,
        home: usize,
    },
    /// Their home, about to leave a town in crisis, and where to.
    Leaving(Leaving),
    /// The town that rose, and the event that says so.
    Rising { town: usize, event: usize },
    /// Someone at the door: a friend in trouble, or a rival who wants to argue.
    Visit { visitor: usize, quarrel: bool },
    /// An offer or a rent (option `deals`).
    Property(Ask),
    /// Something about the workshop they run (option `bosses`).
    Shop(ShopAsk),
    /// A table to begin or to take on (option `customs`).
    Custom(Asked),
    /// The trade they took, those they could change it for, and the skill anybody would begin with.
    Trade {
        taken: usize,
        home: Option<usize>,
        other: Option<usize>,
        skill: u16,
    },
    /// What happened to a child.
    Young(Young),
}

/// Printing a game must not tell the player what no card does: whether the watch will notice, the
/// accuser believe them, or a hidden levy be found out.
impl std::fmt::Debug for About {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Theft { victim, .. } => f
                .debug_struct("Theft")
                .field("victim", victim)
                .finish_non_exhaustive(),
            Self::Match { other } => f.debug_struct("Match").field("other", other).finish(),
            Self::Seat { seat, best, other } => f
                .debug_struct("Seat")
                .field("seat", seat)
                .field("best", best)
                .field("other", other)
                .finish(),
            Self::Offer { seat, next, passed } => f
                .debug_struct("Offer")
                .field("seat", seat)
                .field("next", next)
                .field("passed", passed)
                .finish(),
            Self::Accusation { tale, asker, .. } => f
                .debug_struct("Accusation")
                .field("tale", tale)
                .field("asker", asker)
                .finish_non_exhaustive(),
            Self::Levy(levy) => f
                .debug_struct("Levy")
                .field("home", &levy.home)
                .field("town", &levy.town)
                .field("due", &levy.due)
                .field("street", &levy.street)
                .field("day", &levy.day)
                .finish_non_exhaustive(),
            Self::Plea {
                asker,
                amount,
                days,
                home,
            } => f
                .debug_struct("Plea")
                .field("asker", asker)
                .field("amount", amount)
                .field("days", days)
                .field("home", home)
                .finish(),
            Self::Leaving(leaving) => leaving.fmt(f),
            Self::Young(what) => what.fmt(f),
            Self::Property(ask) => ask.fmt(f),
            Self::Shop(ask) => ask.fmt(f),
            Self::Custom(ask) => ask.fmt(f),
            Self::Rising { town, event } => f
                .debug_struct("Rising")
                .field("town", town)
                .field("event", event)
                .finish(),
            Self::Visit { visitor, quarrel } => f
                .debug_struct("Visit")
                .field("visitor", visitor)
                .field("quarrel", quarrel)
                .finish(),
            Self::Trade {
                taken,
                home,
                other,
                skill,
            } => f
                .debug_struct("Trade")
                .field("taken", taken)
                .field("home", home)
                .field("other", other)
                .field("skill", skill)
                .finish(),
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Moment {
    pub person: usize,
    /// The option character takes.
    pub usual: usize,
    pub about: About,
}

/// What character would do is told to nobody either.
impl std::fmt::Debug for Moment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Moment")
            .field("person", &self.person)
            .field("about", &self.about)
            .finish_non_exhaustive()
    }
}

impl Moment {
    pub(super) fn kind(&self) -> MomentKind {
        match self.about {
            About::Theft { .. } => MomentKind::Temptation,
            About::Match { .. } => MomentKind::Match,
            About::Seat { .. } | About::Offer { .. } => MomentKind::Promotion,
            About::Accusation { .. } => MomentKind::Accusation,
            About::Levy(_) => MomentKind::Levy,
            About::Plea { .. } => MomentKind::Plea,
            About::Leaving(_) => MomentKind::Leaving,
            About::Rising { .. } => MomentKind::Rising,
            About::Visit { .. } => MomentKind::Visit,
            About::Property(Ask::Late { .. } | Ask::Owing { .. }) => MomentKind::Rent,
            About::Property(_) => MomentKind::Deal,
            About::Shop(_) => MomentKind::Shop,
            About::Custom(_) => MomentKind::Custom,
            About::Trade { .. } => MomentKind::FirstTrade,
            About::Young(what) => what.kind(),
        }
    }
}

impl Campaign {
    /// Whether what the moment is about can still happen.
    pub(super) fn stands(&self, world: &World, moment: &Moment) -> bool {
        world.people[moment.person].died.is_none()
            && match moment.about {
                About::Levy(ref levy) => self.levy_stands(moment.person, levy),
                About::Theft { victim, .. } => self.theft_stands(world, moment.person, victim),
                About::Match { other } => self.match_stands(world, moment.person, other),
                About::Seat { seat, best, other } => self.seat_waits(world, seat, best, other),
                About::Offer { seat, next, .. } => {
                    self.seat_waits(world, seat, moment.person, next)
                }
                About::Accusation { tale, asker, .. } => {
                    self.accusation_stands(world, moment.person, tale, asker)
                }
                About::Plea { asker, home, .. } => {
                    self.plea_stands(world, moment.person, asker, home)
                }
                About::Leaving(leaving) => {
                    self.lives[moment.person].household == leaving.home
                        && self.leaving_stands(world, leaving)
                }
                About::Rising { town, event } => {
                    self.rising_stands(world, moment.person, town, event)
                }
                About::Visit { visitor, quarrel } => {
                    self.visit_stands(world, moment.person, visitor, quarrel)
                }
                About::Property(ref ask) => self.ask_stands(world, moment.person, ask),
                About::Shop(ref ask) => self.shop_ask_stands(world, moment.person, ask),
                About::Custom(ask) => self.custom_stands(world, moment.person, ask),
                About::Trade { taken, .. } => self.trade_waits(moment.person, taken),
                About::Young(what) => self.young_stands(world, moment.person, what),
            }
    }

    /// Whether this home, or someone in it, must stay in town for the moment to stand.
    pub(super) fn involves(&self, moment: &Moment, home: usize) -> bool {
        let lives = |id: usize| self.lives[id].household == home;
        let any = |ids: [Option<usize>; 3]| ids.into_iter().flatten().any(lives);
        lives(moment.person)
            || match moment.about {
                About::Theft { victim, .. } => victim == home,
                About::Match { other } => lives(other),
                About::Seat { seat, best, other } => any([seat.judge, Some(best), other]),
                About::Offer { seat, next, .. } => any([seat.judge, next, None]),
                About::Accusation { tale, asker, .. } => {
                    any([Some(self.accuser(tale)), Some(asker), None])
                }
                About::Plea { asker, .. } => lives(asker),
                About::Visit { visitor, .. } => lives(visitor),
                About::Young(what) => lives(what.other()),
                About::Property(Ask::Late { tenant: other, .. })
                | About::Property(Ask::Sell { buyer: other, .. }) => other == home,
                About::Property(_) | About::Custom(_) => false,
                About::Shop(ref ask) => {
                    let picks = ask.picks.into_iter();
                    let hire = ask.matter == ShopMatter::Hire;
                    any([ask.other, None, None]) || hire && picks.into_iter().any(lives)
                }
                About::Levy(_) | About::Leaving(_) | About::Rising { .. } | About::Trade { .. } => {
                    false
                }
            }
    }

    /// Does what was decided. `chosen` when the player said so, not character.
    pub(super) fn act(&mut self, world: &mut World, moment: &Moment, option: usize, chosen: bool) {
        match moment.about {
            About::Theft { victim, noticed } => {
                self.act_theft(world, moment.person, victim, noticed, option, chosen);
            }
            About::Match { other } => {
                self.act_match(world, moment.person, other, option, chosen);
            }
            About::Seat { seat, best, other } => {
                self.act_seat(world, seat, best, other, option);
            }
            About::Offer { seat, next, passed } => {
                self.act_offer(world, moment.person, seat, [next, passed], option);
            }
            About::Accusation {
                tale,
                asker,
                believed,
            } => self.act_accusation(world, moment.person, tale, asker, believed, option),
            About::Levy(ref levy) => {
                self.act_levy(world, moment.person, levy, option, chosen);
            }
            About::Plea { asker, amount, .. } => {
                let purse = |all: &Self| all.homes[all.lives[asker].household].coins;
                let (before, next) = (purse(self), self.events.len());
                self.act_plea(world, moment.person, asker, amount, option);
                // Whoever asked and got nothing knows who refused.
                if purse(self) == before && self.events.len() > next {
                    self.psyche_tone(self.events.len() - 1, -1);
                }
            }
            About::Leaving(leaving) => self.act_leaving(world, leaving, option),
            About::Rising { town, event } => {
                self.act_rising(world, moment.person, (town, event), option, chosen);
            }
            About::Visit { visitor, quarrel } => {
                self.act_visit(world, moment.person, visitor, quarrel, option);
            }
            About::Trade {
                home, other, skill, ..
            } => {
                let track = [None, home, other][option];
                self.act_trade(world, moment.person, track, skill, chosen);
            }
            About::Property(ref ask) => self.act_ask(world, moment.person, ask, option, chosen),
            About::Shop(ref ask) => self.run_shop(world, moment.person, ask, option, chosen),
            About::Custom(ask) => self.act_custom(world, moment.person, ask, option, chosen),
            About::Young(what) => self.act_young(world, moment.person, what, option),
        }
    }

    /// What it was about can no longer happen.
    pub(super) fn withdraw(&mut self, world: &mut World, moment: &Moment) {
        match moment.about {
            About::Match { other } => self.withdraw_match(world, moment.person, other),
            About::Levy(ref levy) => self.withdraw_levy(levy, moment.usual),
            About::Leaving(leaving) => {
                self.withdraw_leaving(world, leaving, moment.usual);
            }
            About::Trade { .. } => self.end_childhood(moment.person),
            _ => {}
        }
    }

    pub(super) fn face(&self, world: &World, moment: &Moment) -> Face {
        let face = match moment.about {
            About::Theft { victim, .. } => self.theft_face(world, moment.person, victim),
            About::Match { other } => self.match_face(world, moment.person, other),
            About::Seat { seat, best, other } => {
                self.seat_face(world, moment.person, seat, best, other)
            }
            About::Offer { seat, next, .. } => self.offer_face(world, moment.person, seat, next),
            About::Accusation { tale, asker, .. } => {
                self.accusation_face(world, moment.person, tale, asker)
            }
            About::Levy(ref levy) => self.levy_face(world, moment.person, levy),
            About::Plea {
                asker,
                amount,
                days,
                ..
            } => self.plea_face(world, moment.person, asker, [amount, days]),
            About::Leaving(leaving) => self.leaving_face(world, moment.person, leaving),
            About::Rising { town, .. } => self.rising_face(world, moment.person, town),
            About::Visit { visitor, quarrel } => {
                self.visit_face(world, moment.person, visitor, quarrel)
            }
            About::Trade {
                home, other, skill, ..
            } => self.trade_face(world, moment.person, home, other, skill),
            About::Property(ref ask) => self.property_face(world, moment.person, ask),
            About::Shop(ref ask) => self.shop_face(world, moment.person, ask),
            About::Custom(ask) => self.custom_face(world, moment.person, ask),
            About::Young(what) => self.young_face(world, moment.person, what),
        };
        debug_assert_eq!(face.costs.len(), face.choices.len());
        debug_assert_eq!(face.blocked.len(), face.choices.len());
        face
    }
}
