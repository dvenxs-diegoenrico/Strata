//! Days that touch: the events that pull people out of their routine, and everything one person
//! does with another. Laid after everybody's own day is known, by cutting a stretch out of each.
use std::collections::BTreeSet;

use super::build::{Day, Wish};
use super::facts::{Stage, Who};
use super::goods::Errand;
use super::plan::Plan;
use super::rules::rules;
use super::{Because, Doing, Good, Place, Stop, DAY_MINUTES};
use crate::campaign::{Act, Activity, Lender};

/// Two people together for a while: the first goes to the second.
#[derive(Debug, Clone, Copy)]
struct Meet {
    doing: (Doing, Doing),
    because: (Because, Because),
    len: u16,
    /// Not before this minute.
    after: u16,
    carrying: Option<Good>,
}

/// Whether somebody can come to a person at this stop.
fn receives(stop: &Stop) -> bool {
    let busy = matches!(
        stop.doing,
        Doing::Sleep | Doing::Locked | Doing::Wait | Doing::Travel | Doing::Bury | Doing::Queue
    );
    let away = matches!(
        stop.place,
        Place::Sea | Place::Road { .. } | Place::Away(_) | Place::Rounds | Place::Graveyard
    );
    !busy && !away
}

/// A place where people run into each other.
fn open_air(place: Place) -> bool {
    matches!(
        place,
        Place::Plaza
            | Place::Bench
            | Place::Well
            | Place::Stall(_)
            | Place::Dock
            | Place::Shore
            | Place::Field(_)
            | Place::Pasture
            | Place::Woods
            | Place::Chapel
            | Place::Hamlet(_)
    )
}

impl Plan<'_> {
    /// Sends one person to another, where the second is, when both can: says when and where.
    fn meet(&mut self, a: usize, b: usize, meet: Meet) -> Option<(u16, Place)> {
        // A baby goes nowhere alone, and whoever calls on one calls on their home.
        let carried = |id: usize| {
            let who = self.town.get(id);
            who.is_some_and(|who| who.stage == Stage::Baby && who.ill.is_none())
        };
        let b = if carried(b) {
            self.town.head(self.town.get(b)?.home)?
        } else {
            b
        };
        if a == b || carried(a) {
            return None;
        }
        let (day_a, day_b) = (self.days.get(&a)?, self.days.get(&b)?);
        let mut found = None;
        'search: for (bi, there) in day_b.stops.iter().enumerate() {
            if !receives(there) || there.until - there.from < meet.len + 2 {
                continue;
            }
            for (ai, own) in day_a.stops.iter().enumerate() {
                if !day_a.free[ai] {
                    continue;
                }
                let walk = self.ground.minutes(own.place, there.place);
                // Not for a moment only: there is a while before and after.
                let from = (there.from + 1).max(own.from + walk + 10).max(meet.after);
                let until = (there.until - 1).min(own.until.saturating_sub(walk + 10));
                // Nobody calls on someone inside a place whose door is shut.
                let shut =
                    self.kept(there.place) && !self.open_for(there.place, from, from + meet.len);
                if !shut && u32::from(from) + u32::from(meet.len) <= u32::from(until) {
                    found = Some((ai, bi, from, there.place));
                    break 'search;
                }
            }
        }
        let (ai, bi, from, place) = found?;
        let until = from + meet.len;
        let errand = Wish {
            place,
            from,
            until,
            least: 1,
            doing: meet.doing.0,
            because: meet.because.0,
            with: Some(b),
            carrying: meet.carrying,
            free: false,
        };
        self.days.get_mut(&a)?.leave(self.ground, ai, errand)?;
        let day_b = self.days.get_mut(&b)?;
        if let Some(at) = day_b.cut(bi, from, until) {
            let part = &mut day_b.stops[at];
            part.with = Some(a);
            // Whoever is ill in bed stays ill in bed, with company.
            if part.doing != Doing::Ail {
                (part.doing, part.because) = (meet.doing.1, meet.because.1);
            }
        }
        Some((from, place))
    }

    /// Whether a kept place is open for the whole of a stretch.
    fn open_for(&self, place: Place, from: u16, until: u16) -> bool {
        self.openings
            .iter()
            .any(|open| open.place == place && open.from <= from && until <= open.until)
    }

    /// Takes someone to a place for a while, out of time that is their own.
    fn attend(&mut self, who: usize, wish: Wish) -> bool {
        let Some(day) = self.days.get_mut(&who) else {
            return false;
        };
        (0..day.stops.len())
            .filter(|&at| day.free[at])
            .collect::<Vec<_>>()
            .into_iter()
            .any(|at| day.leave(self.ground, at, wish).is_some())
    }

    fn friends_of(&self, of: usize, limit: usize) -> Vec<usize> {
        let friend = rules().limits.friend;
        self.town
            .who
            .iter()
            .filter(|who| who.id != of && who.opinion_of(of) >= friend)
            .filter(|who| who.stage >= Stage::Youth && who.able())
            .map(|who| who.id)
            .take(limit)
            .collect()
    }

    pub fn gather(&mut self) {
        self.ceremonies();
        self.rounds();
        self.lendings();
        self.comforts();
        self.tellings();
        self.weeks();
        self.games();
        self.loaves();
        self.caught();
        self.cargoes();
        self.levies();
        self.chances();
        self.count_stock();
        self.carry();
    }

    /// Friends come to a wedding and call on a home with a newborn.
    fn ceremonies(&mut self) {
        let rule = rules();
        let [from, until] = rule.hours.gathering;
        for wedding in self.today.weddings.clone() {
            let place = self.wedding_place();
            let up = |id: &usize| self.town.get(*id).is_some_and(|who| who.ill.is_none());
            let Some(&wed) = wedding.pair.iter().find(|id| up(id)) else {
                continue;
            };
            let mut guests = BTreeSet::new();
            for one in wedding.pair {
                guests.extend(self.friends_of(one, rule.limits.guests));
                let kin = self.town.world.person(one).parents.into_iter().flatten();
                guests.extend(kin.filter(|&id| self.town.get(id).is_some()));
            }
            for guest in guests.into_iter().take(rule.limits.guests) {
                if wedding.pair.contains(&guest) {
                    continue;
                }
                let why = Because::Event(wedding.event);
                let wish = Wish::new(place, from, until, Doing::Celebrate, why).with(wed);
                self.attend(guest, wish);
            }
        }
        for birth in self.today.births.clone() {
            for friend in self.friends_of(birth.mother, rule.limits.callers) {
                let why = Because::Event(birth.event);
                let meet = Meet {
                    doing: (Doing::Celebrate, Doing::Rest),
                    because: (why, why),
                    len: rule.hours.visit,
                    after: rule.hours.calling[0],
                    carrying: None,
                };
                self.meet(friend, birth.mother, meet);
            }
        }
    }

    /// The healers call on the ill, one after another, in the morning.
    fn rounds(&mut self) {
        let rule = rules();
        let healers: Vec<usize> = self
            .town
            .who
            .iter()
            .filter(|who| who.healer || who.track == Some(super::facts::Track::Medicine))
            .filter(|who| {
                self.days.get(&who.id).is_some_and(|day| {
                    day.stops
                        .iter()
                        .zip(&day.free)
                        .any(|(stop, free)| *free && stop.doing == Doing::Heal)
                })
            })
            .map(|who| who.id)
            .collect();
        if healers.is_empty() {
            return;
        }
        let ill: Vec<(usize, crate::campaign::Condition)> = self
            .town
            .who
            .iter()
            .filter_map(|who| who.ill.map(|illness| (who.id, illness)))
            .collect();
        let mut next = vec![0u16; healers.len()];
        for (count, (patient, illness)) in ill.into_iter().enumerate() {
            let turn = count % healers.len();
            if count / healers.len() >= rule.limits.patients {
                break;
            }
            let healer = self.town.get(healers[turn]).expect("a healer of the town");
            let meet = Meet {
                doing: (Doing::Heal, Doing::Ail),
                because: (self.job_of(healer), Because::Ill(illness)),
                len: rule.hours.healer,
                after: next[turn],
                carrying: None,
            };
            if let Some((at, _)) = self.meet(healer.id, patient, meet) {
                next[turn] = at + rule.hours.healer + 1;
            }
        }
    }

    fn job_of(&self, who: &Who) -> Because {
        match who.job {
            Some(job) => Because::Job {
                track: job.track,
                rank: job.rank,
            },
            None => Because::Week(who.activity),
        }
    }

    /// Coin lent today passes from hand to hand: at the lender's door, the bank or the hall.
    fn lendings(&mut self) {
        let rule = rules().hours;
        for lent in self.today.lent.clone() {
            let Some(borrower) = self.town.head(lent.borrower) else {
                continue;
            };
            let coins = Some(u32::try_from(lent.coins).unwrap_or(u32::MAX));
            match lent.lender {
                Lender::Home(home) => {
                    let Some(lender) = self.town.head(home) else {
                        continue;
                    };
                    let meet = Meet {
                        doing: (Doing::Visit, Doing::Lend),
                        because: (Because::Owes(home), Because::Lends(lent.borrower)),
                        len: rule.call,
                        after: 0,
                        carrying: None,
                    };
                    if let Some((at, place)) = self.meet(borrower, lender, meet) {
                        self.hand(at + 1, Good::Coin, (lender, borrower), place, coins, None);
                    }
                }
                Lender::Bank(_) | Lender::Treasury(_) => {
                    let place = match lent.lender {
                        Lender::Bank(_) => Place::Bank,
                        _ => Place::Hall,
                    };
                    for open in self.hours(place) {
                        let from = open.from + 10;
                        if from + rule.call >= open.until {
                            continue;
                        }
                        let why = Because::Hunger;
                        let wish = Wish::new(place, from, from + rule.call, Doing::Visit, why);
                        if self.attend(borrower, wish.with(open.keeper)) {
                            let ends = (open.keeper, borrower);
                            self.hand(from + 1, Good::Coin, ends, place, coins, None);
                            break;
                        }
                    }
                }
            }
        }
    }

    /// A comfort given or a call at a door that the chronicle tells of today.
    fn comforts(&mut self) {
        let len = rules().hours.visit;
        for (event, a, b) in self.today.talks.clone() {
            let why = Because::Event(event);
            let meet = Meet {
                doing: (Doing::Comfort, Doing::Talk),
                because: (why, why),
                len,
                after: 0,
                carrying: None,
            };
            if self.meet(a, b, meet).is_none() {
                self.meet(b, a, meet);
            }
        }
    }

    /// A tale that really passed from one mouth to another today.
    fn tellings(&mut self) {
        let len = rules().hours.chat;
        let told: Vec<_> = self
            .town
            .campaign
            .tales_seen()
            .iter()
            .filter(|seen| seen.day == self.town.day)
            .copied()
            .collect();
        for seen in told {
            let why = Because::Rumor {
                event: seen.tale,
                from: seen.teller,
            };
            let meet = Meet {
                doing: (Doing::Tell, Doing::Talk),
                because: (why, why),
                len,
                after: 0,
                carrying: None,
            };
            self.meet(seen.teller, seen.listener, meet);
        }
    }

    /// Whoever took their turn today spent it with someone: the game says with whom.
    fn weeks(&mut self) {
        let rule = rules().hours;
        let turns: Vec<&Who> = self.town.who.iter().filter(|who| who.turn).collect();
        for who in turns {
            let Some(week) = who.week else {
                continue;
            };
            let Some(peer) = week.with.filter(|&peer| self.town.get(peer).is_some()) else {
                continue;
            };
            let own = Because::Week(who.activity);
            let (doing, theirs) = match (week.act, who.activity) {
                (Some(Act::Comfort), _) => ((Doing::Comfort, Doing::Talk), Because::Friend(who.id)),
                (Some(Act::Court | Act::Propose), _) => {
                    ((Doing::Court, Doing::Court), Because::Friend(who.id))
                }
                (Some(Act::Argue), _) | (_, Activity::Quarrel) => {
                    ((Doing::Quarrel, Doing::Quarrel), Because::Rival(who.id))
                }
                (Some(Act::Gossip), _) => ((Doing::Tell, Doing::Talk), Because::Friend(who.id)),
                (_, Activity::Help) => ((Doing::Visit, Doing::Talk), Because::Friend(who.id)),
                (_, Activity::Play) => continue,
                _ => ((Doing::Talk, Doing::Talk), Because::Friend(who.id)),
            };
            let gives = who.activity == Activity::Help && week.coins > 0;
            let meet = Meet {
                doing,
                because: (own, theirs),
                len: rule.visit,
                after: 0,
                carrying: gives.then_some(Good::Coin),
            };
            if let Some((at, place)) = self.meet(who.id, peer, meet) {
                if gives {
                    let coins = Some(u32::try_from(week.coins).unwrap_or(u32::MAX));
                    self.hand(at + 1, Good::Coin, (who.id, peer), place, coins, None);
                }
            }
        }
    }

    /// Children who played together today, as the game paired them.
    fn games(&mut self) {
        let len = rules().hours.visit;
        let played: Vec<_> = self
            .town
            .campaign
            .play_seen()
            .iter()
            .filter(|seen| seen.day == self.town.day)
            .copied()
            .collect();
        for seen in played {
            let (doing, theirs) = if seen.fought {
                (Doing::Quarrel, Because::Rival(seen.child))
            } else {
                (Doing::Play, Because::Friend(seen.child))
            };
            let meet = Meet {
                doing: (doing, doing),
                because: (Because::Week(Activity::Play), theirs),
                len,
                after: 0,
                carrying: None,
            };
            self.meet(seen.child, seen.mate, meet);
        }
    }

    /// Bread collected from a neighbour who bakes for the street, once they are home.
    fn loaves(&mut self) {
        let rule = rules().hours;
        let errands: Vec<(usize, usize)> = self
            .errands
            .iter()
            .flat_map(|(&who, errands)| {
                errands.iter().filter_map(move |errand| match errand {
                    Errand::Loaf(hand) => Some((who, *hand)),
                    _ => None,
                })
            })
            .collect();
        for (who, hand) in errands {
            let Some(baker) = self.town.get(hand) else {
                continue;
            };
            let meet = Meet {
                doing: (Doing::Buy, Doing::Bake),
                because: (Because::Meal, self.job_of(baker)),
                len: rule.call,
                after: self.town.frame.end,
                carrying: None,
            };
            if let Some((at, place)) = self.meet(who, hand, meet) {
                self.hand(at + 1, Good::Bread, (hand, who), place, None, None);
            }
        }
    }

    /// A thief the watch saw is brought to the hall. An unseen one is never shown.
    fn caught(&mut self) {
        let rule = rules().hours;
        for (event, thief, _) in self.today.caught.clone() {
            let Some(open) = self.hours(Place::Hall).into_iter().next() else {
                continue;
            };
            let from = open.from + 30;
            if from + rule.visit >= open.until {
                continue;
            }
            let why = Because::Event(event);
            let wish = Wish::new(Place::Hall, from, from + rule.visit, Doing::Judge, why);
            self.attend(thief, wish.with(open.keeper));
        }
    }

    /// A merchant with no stall to open sees their cargo of today down to the dock.
    fn cargoes(&mut self) {
        let rule = rules().hours;
        for sailing in self.today.sailings.clone() {
            if self.goods.loaded.contains(&sailing.merchant) {
                continue;
            }
            let from = self.town.frame.start + 30;
            let why = Because::Event(sailing.event);
            let load = Wish::new(Place::Dock, from, from + rule.stock, Doing::Carry, why);
            self.attend(sailing.merchant, load.carrying(Good::Grain));
        }
    }

    /// The day the levy is gathered, the collectors knock at doors, one after another.
    fn levies(&mut self) {
        let rule = rules();
        let Some(levy) = self.today.levy else {
            return;
        };
        let collectors: Vec<usize> = self
            .days
            .iter()
            .filter(|(_, day)| {
                let mut stops = day.stops.iter().zip(&day.free);
                stops.any(|(stop, free)| *free && stop.doing == Doing::Collect)
            })
            .map(|(&id, _)| id)
            .collect();
        let homes: Vec<usize> = self.town.homes.keys().copied().collect();
        let why = Because::Event(levy);
        for (turn, &collector) in collectors.iter().enumerate() {
            let mut next = 0;
            let doors = homes.iter().skip(turn).step_by(collectors.len());
            for &home in doors.take(rule.limits.levy_doors) {
                let Some(head) = self.town.head(home) else {
                    continue;
                };
                let meet = Meet {
                    doing: (Doing::Collect, Doing::Talk),
                    because: (why, why),
                    len: rule.hours.call,
                    after: next,
                    carrying: None,
                };
                if let Some((at, _)) = self.meet(collector, head, meet) {
                    next = at + rule.hours.call + 1;
                }
            }
        }
    }

    /// Friends who find themselves in the same place stop to talk; those who cannot stand each
    /// other look the other way.
    fn chances(&mut self) {
        let rule = rules();
        let chat = rule.hours.chat;
        let mut done = BTreeSet::new();
        let pairs: Vec<(usize, usize, i8)> = self
            .town
            .who
            .iter()
            .flat_map(|who| {
                who.opinions
                    .iter()
                    .filter(move |&&(peer, _)| who.id < peer)
                    .map(move |&(peer, opinion)| (who.id, peer, opinion))
            })
            .filter(|&(_, peer, opinion)| {
                self.town.get(peer).is_some()
                    && (opinion >= rule.limits.friend || opinion <= rule.limits.rival)
            })
            .collect();
        for (a, b, opinion) in pairs {
            if done.contains(&a) || done.contains(&b) {
                continue;
            }
            let (Some(day_a), Some(day_b)) = (self.days.get(&a), self.days.get(&b)) else {
                continue;
            };
            let mut found = None;
            'search: for (ai, own) in day_a.stops.iter().enumerate() {
                if !open_air(own.place) || !receives(own) || own.with.is_some() {
                    continue;
                }
                for (bi, there) in day_b.stops.iter().enumerate() {
                    if there.place != own.place || !receives(there) || there.with.is_some() {
                        continue;
                    }
                    let from = own.from.max(there.from) + 2;
                    let until = own.until.min(there.until).saturating_sub(2);
                    let shut = self.kept(own.place) && !self.open_for(own.place, from, from + chat);
                    if !shut && from + chat <= until {
                        found = Some((ai, bi, from));
                        break 'search;
                    }
                }
            }
            let Some((ai, bi, from)) = found else {
                continue;
            };
            done.extend([a, b]);
            if opinion >= rule.limits.friend {
                for (id, at, other) in [(a, ai, b), (b, bi, a)] {
                    let day = self.days.get_mut(&id).expect("their day");
                    if let Some(at) = day.cut(at, from, from + chat) {
                        let part = &mut day.stops[at];
                        (part.doing, part.with) = (Doing::Talk, Some(other));
                        part.because = Because::Friend(other);
                    }
                }
            } else {
                // Only the one who holds the grudge turns away.
                let day = self.days.get_mut(&a).expect("their day");
                if let Some(at) = day.cut(ai, from, from + 5) {
                    let part = &mut day.stops[at];
                    (part.doing, part.with) = (Doing::Avoid, Some(b));
                    part.because = Because::Rival(b);
                }
            }
        }
    }

    /// The smallest go where whoever minds them goes.
    fn carry(&mut self) {
        let babies: Vec<&Who> = self
            .town
            .who
            .iter()
            .filter(|who| who.stage == Stage::Baby && who.ill.is_none())
            .collect();
        for baby in babies {
            let home = Place::Home(baby.home);
            let tame = |day: &Day| {
                day.stops.iter().all(|stop| {
                    !matches!(
                        stop.place,
                        Place::Sea | Place::Rounds | Place::Woods | Place::Rock | Place::Graveyard
                    ) && stop.doing != Doing::Locked
                })
            };
            let stays = |day: &Day| day.stops.iter().all(|stop| stop.place == home);
            let members = self.town.members(baby.home);
            let minder = members
                .iter()
                .filter_map(|&id| self.town.get(id))
                .filter(|who| who.id != baby.id && who.age >= 10)
                .filter_map(|who| Some((who, self.days.get(&who.id)?)))
                .filter(|(_, day)| tame(day))
                .min_by_key(|(who, day)| {
                    (
                        // Whoever is home all day first, then the mother, then the eldest.
                        !stays(day),
                        Some(who.id) != baby.mother,
                        std::cmp::Reverse(who.age),
                        who.id,
                    )
                })
                .map(|(who, _)| who.id);
            let Some(minder) = minder else {
                continue;
            };
            let mut stops: Vec<Stop> = Vec::new();
            for stop in &self.days[&minder].stops {
                let doing = if stop.doing == Doing::Sleep {
                    Doing::Sleep
                } else {
                    Doing::Rest
                };
                match stops.last_mut() {
                    Some(last)
                        if last.place == stop.place
                            && last.until == stop.from
                            && last.doing == doing =>
                    {
                        last.until = stop.until;
                    }
                    _ => stops.push(Stop {
                        from: stop.from,
                        until: stop.until,
                        place: stop.place,
                        doing,
                        with: Some(minder),
                        carrying: None,
                        because: Because::With(minder),
                    }),
                }
            }
            if let Some(day) = self.days.get_mut(&baby.id) {
                day.free = vec![false; stops.len()];
                day.stops = stops;
            }
        }
    }

    /// Weddings are held on the plaza, before everybody: the priest comes out to it.
    fn wedding_place(&self) -> Place {
        Place::Plaza
    }

    /// The day of a burial for those the game names at it.
    pub fn burial_day(&mut self, who: &Who, at: usize) -> Day {
        let rule = rules().hours;
        let frame = self.town.frame;
        let burial = self.today.burials[at].clone();
        let why = Because::Event(burial.event);
        let [from, until] = rule.burial;
        let home = self.home(who);
        if burial.priest == Some(who.id) && !burial.cast.contains(&who.id) {
            // The priest leaves the chapel for the grave, and its door is shut meanwhile.
            let mut day = self.keeper_day_of(who);
            let words = Wish::new(Place::Graveyard, from, until, Doing::Preach, why);
            if let Some(at) = day.stops.iter().position(|stop| {
                stop.place == Place::Chapel && stop.from < from && until < stop.until
            }) {
                day.leave(self.ground, at, words);
            }
            return self.retire_day(day, who);
        }
        // The body lies where it died: at home, or on its bier in the plaza after a disaster.
        let unburied = self
            .town
            .campaign
            .casualties()
            .iter()
            .any(|casualty| casualty.person == burial.dead && casualty.town == self.town.town);
        let wake_place = if unburied {
            Place::Bier(burial.dead)
        } else {
            let dead_home = self
                .town
                .campaign
                .life(burial.dead)
                .map(|life| life.household);
            dead_home.map_or(home, Place::Home)
        };
        let mut day = self.rise_day(who, frame.wake);
        let gather = from.saturating_sub(self.walk(wake_place, Place::Graveyard) + 40);
        let wake = Wish::new(
            wake_place,
            gather,
            from,
            Doing::Grieve,
            Because::Mourns(burial.dead),
        );
        day.then(self.ground, wake.least(10));
        let grave = Wish::new(Place::Graveyard, from, until, Doing::Bury, why);
        day.then(self.ground, grave.least(10));
        let back = day.after(self.ground, home);
        let after = Wish::new(
            home,
            back,
            frame.end,
            Doing::Grieve,
            Because::Mourns(burial.dead),
        );
        day.then(self.ground, after.least(10).free());
        self.retire_day(day, who)
    }

    /// The day a child is born: the mother keeps to the house, and so does her home.
    pub fn birth_day(&mut self, who: &Who, at: usize, mother: bool) -> Day {
        let frame = self.town.frame;
        let birth = self.today.births[at];
        let why = Because::Event(birth.event);
        let home = self.home(who);
        let mut day = self.rise_day(who, frame.wake);
        let doing = if mother {
            Doing::Rest
        } else {
            Doing::Celebrate
        };
        let stay = Wish::new(home, frame.wake + rules().hours.meal, frame.end, doing, why);
        day.then(self.ground, stay.least(10).free());
        self.retire_day(day, who)
    }

    /// The day two people marry: together at the chapel, or the plaza where there is none.
    pub fn wedding_day(&mut self, who: &Who, at: usize) -> Day {
        let rule = rules().hours;
        let frame = self.town.frame;
        let wedding = self.today.weddings[at];
        let why = Because::Event(wedding.event);
        let [from, until] = rule.gathering;
        if wedding.priest == Some(who.id) && !wedding.pair.contains(&who.id) {
            // The priest leaves the chapel to marry them on the plaza; its door is shut meanwhile.
            let mut day = self.keeper_day_of(who);
            let words = Wish::new(self.wedding_place(), from, until, Doing::Preach, why);
            if let Some(at) = day.stops.iter().position(|stop| {
                stop.place == Place::Chapel && stop.from < from && until < stop.until
            }) {
                day.leave(self.ground, at, words);
            }
            return self.retire_day(day, who);
        }
        let other = wedding.pair[usize::from(wedding.pair[0] == who.id)];
        // Whoever marries from a sickbed is not on the plaza.
        let up = self
            .town
            .get(other)
            .is_some_and(|other| other.ill.is_none());
        let home = self.home(who);
        let place = self.wedding_place();
        let mut day = self.rise_day(who, frame.wake);
        let ready = Wish::new(home, frame.wake + rule.meal, from, Doing::Rest, why);
        day.then(self.ground, ready.least(10).free());
        let mut vows = Wish::new(place, from, until, Doing::Celebrate, why);
        vows.with = up.then_some(other);
        day.then(self.ground, vows.least(10));
        let back = day.after(self.ground, home);
        let feast = Wish::new(home, back, frame.end, Doing::Celebrate, why);
        day.then(self.ground, feast.least(10).free());
        self.retire_day(day, who)
    }

    /// In the plaza with the others, the day of a protest, a riot or a rising.
    pub fn crowd_day(&mut self, who: &Who) -> Day {
        let frame = self.town.frame;
        let crowd = self.today.crowd.clone().expect("a crowd today");
        let why = Because::Event(crowd.event);
        let [from, until] = rules().hours.crowd;
        let doing = if crowd.rising {
            Doing::Rise
        } else {
            Doing::Protest
        };
        let mut day = self.rise_day(who, frame.wake);
        let stand = Wish::new(Place::Plaza, from, until, doing, why);
        day.then(self.ground, stand.least(30));
        self.retire_day(day, who)
    }

    /// The first days after a death: those of the home keep to it, or stand by the body.
    pub fn vigil(&mut self, who: &Who, dead: usize) -> Day {
        let frame = self.town.frame;
        let why = Because::Mourns(dead);
        let home = self.home(who);
        let [noon, after] = rules().hours.midday;
        let on_bier = self
            .town
            .campaign
            .unburied(self.town.town)
            .any(|casualty| casualty.person == dead);
        let mut day = self.rise_day(who, frame.wake);
        if on_bier && who.stage >= Stage::Youth {
            let stand = Wish::new(Place::Bier(dead), frame.start, noon, Doing::Grieve, why);
            day.then(self.ground, stand.least(20));
            let eat = Wish::new(
                home,
                noon + self.walk(Place::Bier(dead), home),
                after + 30,
                Doing::Eat,
                Because::Meal,
            );
            day.then(self.ground, eat.least(10));
        }
        let from = day
            .after(self.ground, home)
            .max(frame.wake + rules().hours.meal);
        let keep = Wish::new(home, from, frame.end, Doing::Grieve, why);
        day.then(self.ground, keep.least(10).free());
        self.retire_day(day, who)
    }

    /// A day ends at home, at the hour of their age.
    fn retire_day(&self, day: Day, who: &Who) -> Day {
        let frame = self.town.frame;
        let rule = rules().hours;
        let bed = match who.stage {
            Stage::Baby | Stage::Small => frame.bed.saturating_sub(rule.small_bed),
            Stage::Child => frame.bed.saturating_sub(rule.child_bed),
            _ => frame.bed,
        };
        self.close(day, who, bed.max(frame.end + 30).min(DAY_MINUTES - 30))
    }
}
