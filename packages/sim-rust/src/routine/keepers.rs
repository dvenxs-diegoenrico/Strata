//! Who keeps each place of a town today, by rules anyone can check.
//!
//! A keeper is a real resident: the first of a ladder (highest rank, then most skill, then the
//! lowest number), the staff the game names for a workshop, or the holder of a post. A place is
//! shut when its keeper is ill or mourning, and for some days after they die; in a week the
//! keeper does not work, the next of the ladder who does minds it.
use std::collections::{BTreeMap, BTreeSet};

use super::facts::{Stage, Town, Track, Who};
use super::rules::rules;
use super::{Closed, Place, Shut};
use crate::campaign::{Buyer, FishPlace, Left, Post, WorkshopKind};

#[derive(Debug, Default)]
pub(super) struct Keepers {
    /// Who keeps each place that opens today.
    pub of: BTreeMap<Place, usize>,
    /// The place each keeper keeps.
    pub keeps: BTreeMap<usize, Place>,
    pub closed: Vec<Closed>,
    /// Places the town has, open or not.
    pub has: BTreeSet<Place>,
    /// The stallholders, first the highest.
    pub stalls: Vec<usize>,
    /// Without a school: the reader children learn their letters from, on the plaza's bench.
    pub elder: Option<usize>,
    /// Who sees to the landing of the catch: known once the day's work is shared out.
    pub dock: Option<usize>,
}

impl Keepers {
    pub fn shut(&self, place: Place) -> Option<&Closed> {
        self.closed.iter().find(|closed| closed.place == place)
    }
}

/// Highest rank first, then most skill, then the lowest number.
fn order(who: &Who) -> impl Ord {
    (
        std::cmp::Reverse(who.rank()),
        std::cmp::Reverse(who.skill()),
        who.id,
    )
}

struct Picker<'a, 't> {
    town: &'a Town<'t>,
    keepers: Keepers,
}

impl<'a> Picker<'a, '_> {
    fn free(&self, who: &Who) -> bool {
        !self.keepers.keeps.contains_key(&who.id)
            && who.stage >= Stage::Grown
            && !self.on_the_road(who)
    }

    /// Away all day for fish at another town's landing (`fish_road`): they keep nothing today,
    /// and the next of the ladder does. (Ill or in mourning they stayed, as far as the day shows.)
    fn on_the_road(&self, who: &Who) -> bool {
        let trips = self.town.campaign.fish_trips(self.town.town);
        who.able() && trips.iter().any(|trip| trip.carrier == who.id)
    }

    /// The members of a ladder who keep nothing yet, in order.
    fn ladder(&self, track: Track, least_rank: u8) -> Vec<&'a Who> {
        let town = self.town;
        let mut line: Vec<&Who> = town
            .who
            .iter()
            .filter(|who| who.track == Some(track) && who.rank() >= least_rank && self.free(who))
            .collect();
        line.sort_by_key(|who| order(who));
        line
    }

    fn take(&mut self, place: Place, keeper: usize) {
        self.keepers.of.insert(place, keeper);
        self.keepers.keeps.insert(keeper, place);
    }

    fn close(&mut self, place: Place, keeper: Option<usize>, why: Shut) {
        self.keepers.closed.push(Closed { place, keeper, why });
    }

    /// Gives a place to the first of a line, or shuts it and says why. `gone` says whether one of
    /// the recent dead would have stood before the first.
    fn give(&mut self, place: Place, line: &[&Who], gone: impl Fn(&Left, Option<&Who>) -> bool) {
        self.keepers.has.insert(place);
        let first = line.first().copied();
        let rule = rules();
        let left = self.town.campaign.left_seen().iter().rev().find(|left| {
            left.town == self.town.town
                && left.day + rule.limits.gap_days > self.town.day
                && gone(left, first)
        });
        if let Some(left) = left {
            return self.close(place, Some(left.person), Shut::Died);
        }
        let Some(first) = first else {
            return self.close(place, None, Shut::Nobody);
        };
        if first.ill.is_some() {
            return self.close(place, Some(first.id), Shut::Ill);
        }
        if first.mourns.is_some() {
            return self.close(place, Some(first.id), Shut::Mourning);
        }
        // In a week of their own the next who works minds it.
        match line.iter().find(|who| who.paid && who.able()) {
            Some(minder) => self.take(place, minder.id),
            None => self.close(place, Some(first.id), Shut::Resting),
        }
    }

    /// A place kept by the first of a ladder.
    fn of_ladder(&mut self, place: Place, track: Track, least_rank: u8) {
        let line = self.ladder(track, least_rank);
        let id = track_id(track);
        self.give(place, &line, |left, first| {
            left.job.is_some_and(|job| {
                crate::campaign::Campaign::track_id(usize::from(job.track)) == id
                    && job.rank >= least_rank
                    && first
                        .is_none_or(|first| (job.rank, job.skill) >= (first.rank(), first.skill()))
            })
        });
    }
}

fn track_id(track: Track) -> &'static str {
    match track {
        Track::Trade => "trade",
        Track::Craft => "craft",
        Track::Faith => "faith",
        Track::Medicine => "medicine",
        Track::Farmer => "farmer",
        Track::Herder => "herder",
        Track::Fisher => "fisher",
        Track::Forester => "forester",
        Track::Miner => "miner",
        Track::Clerk => "bureaucrat",
        Track::Collector => "collector",
        Track::Envoy => "diplomat",
        Track::Politician => "politician",
        Track::Judge => "judge",
        Track::Soldier => "soldier",
        Track::Sailor => "sailor",
        Track::Guard => "guard",
        Track::Mercenary => "mercenary",
        Track::Spy => "spy",
    }
}

pub(super) fn shop_place(kind: WorkshopKind) -> Place {
    match kind {
        WorkshopKind::Mill => Place::Mill,
        WorkshopKind::Bakery => Place::Bakery,
        WorkshopKind::Brewery => Place::Brewery,
    }
}

pub(super) fn keepers(town: &Town) -> Keepers {
    let rule = rules();
    let campaign = town.campaign;
    let mut pick = Picker {
        town,
        keepers: Keepers::default(),
    };
    let has_rank = |track, rank| {
        town.who
            .iter()
            .any(|who| who.track == Some(track) && who.rank() >= rank)
    };

    // The workshops: the game names their staff and the days each is there.
    for shop in campaign.workshops(town.town) {
        let place = shop_place(shop.kind);
        pick.keepers.has.insert(place);
        let left = campaign.left_seen().iter().rev().find(|left| {
            left.town == town.town
                && left.workshop == Some(shop.kind)
                && left.day + rule.limits.gap_days > town.day
        });
        if town.day < shop.closed_until
            || (shop.kind == WorkshopKind::Brewery && campaign.brewing_banned(town.town))
        {
            pick.close(place, None, Shut::Closed);
            continue;
        }
        let there: Vec<&Who> = shop
            .workers
            .iter()
            .filter_map(|&id| town.get(id))
            .filter(|who| who.shop.is_some_and(|(_, today)| today))
            .collect();
        match there.iter().find(|who| who.able()) {
            Some(keeper) => pick.take(place, keeper.id),
            None => match (left, there.first()) {
                (Some(left), _) => pick.close(place, Some(left.person), Shut::Died),
                (None, Some(ill)) if ill.ill.is_some() => {
                    pick.close(place, Some(ill.id), Shut::Ill)
                }
                (None, Some(sad)) => pick.close(place, Some(sad.id), Shut::Mourning),
                (None, None) => pick.close(place, None, Shut::Nobody),
            },
        }
    }

    // The bank, where the town keeps one: the first of the trade ladder.
    if campaign.bank(town.town).open {
        pick.of_ladder(Place::Bank, Track::Trade, 2);
    }

    // A stall for each of the trade ladder from its second rank who works this week, as many
    // as the town can use. A stall is its keeper's own: nobody minds it for them.
    let stalls = (town.who.len() / rule.limits.stall_per).clamp(1, rule.limits.stall_max);
    let traders: Vec<usize> = pick
        .ladder(Track::Trade, 2)
        .iter()
        .filter(|who| who.paid)
        .take(stalls)
        .map(|who| who.id)
        .collect();
    for id in traders {
        let who = town.get(id).expect("a trader of the town");
        let place = Place::Stall(id);
        pick.keepers.has.insert(place);
        if who.ill.is_some() {
            pick.close(place, Some(id), Shut::Ill);
        } else if who.mourns.is_some() {
            pick.close(place, Some(id), Shut::Mourning);
        } else {
            pick.take(place, id);
            pick.keepers.stalls.push(id);
        }
    }
    // Whoever the game has at a stall with fish today keeps one (`fish_trade`), whatever the
    // count above.
    for deal in campaign.fish_deals(town.town) {
        let keeper = match (deal.place, deal.buyer) {
            (FishPlace::Stall(keeper), _) | (_, Buyer::Stall(keeper)) => keeper,
            _ => continue,
        };
        let place = Place::Stall(keeper);
        let free = !pick.keepers.has.contains(&place) && !pick.keepers.keeps.contains_key(&keeper);
        if free && town.get(keeper).is_some_and(|who| who.paid && who.able()) {
            pick.keepers.has.insert(place);
            pick.take(place, keeper);
            pick.keepers.stalls.push(keeper);
        }
    }
    // The stall of a trader who died stays as they left it for some days.
    for left in campaign.left_seen() {
        let was_trader = left.job.is_some_and(|job| {
            crate::campaign::Campaign::track_id(usize::from(job.track)) == "trade" && job.rank >= 2
        });
        if left.town == town.town && was_trader && left.day + rule.limits.gap_days > town.day {
            pick.keepers.has.insert(Place::Stall(left.person));
            pick.close(Place::Stall(left.person), Some(left.person), Shut::Died);
        }
    }

    // The smithy and the chapel stand where the view draws them: once a master lives there.
    if has_rank(Track::Craft, 3) {
        pick.of_ladder(Place::Smithy, Track::Craft, 1);
    }
    if has_rank(Track::Faith, 3) {
        pick.of_ladder(Place::Chapel, Track::Faith, 1);
    }

    // The hall: the clerks, else whoever rules.
    {
        let mut line = pick.ladder(Track::Clerk, 1);
        if let Some(ruler) = town.who.iter().find(|who| who.rules && pick.free(who)) {
            line.push(ruler);
        }
        pick.give(Place::Hall, &line, |_, _| false);
    }

    // The granary: whoever heads the town's coffers, else the collectors.
    {
        let holder = town
            .who
            .iter()
            .find(|who| who.post == Some(Post::Treasury) && pick.free(who));
        let mut line: Vec<&Who> = holder.into_iter().collect();
        line.extend(pick.ladder(Track::Collector, 1));
        // The town's grain is never left without hands: a clerk, a guard, whoever works.
        line.extend(pick.ladder(Track::Clerk, 1));
        line.extend(pick.ladder(Track::Guard, 1));
        let mut hands: Vec<&Who> = town
            .who
            .iter()
            .filter(|who| who.paid && who.able() && pick.free(who) && !who.rules)
            .filter(|who| who.post.is_none() && who.shop.is_none() && who.track.is_none())
            .collect();
        hands.sort_by_key(|who| (std::cmp::Reverse(who.age), who.id));
        line.extend(hands.into_iter().take(1));
        pick.give(Place::Granary, &line, |left, _| {
            left.post == Some(Post::Treasury)
        });
    }

    // The library, once the town keeps what is written: its first reader.
    let readers = |pick: &Picker, tracks: &[Track]| -> Vec<&Who> {
        let mut line: Vec<&Who> = town
            .who
            .iter()
            .filter(|who| who.reads && pick.free(who) && !who.rules && who.post.is_none())
            .filter(|who| who.shop.is_none() && who.stage == Stage::Grown)
            .collect();
        line.sort_by_key(|who| {
            let place = tracks.iter().position(|&track| who.track == Some(track));
            (
                place.unwrap_or(tracks.len()),
                std::cmp::Reverse(who.rank()),
                std::cmp::Reverse(who.age),
                who.id,
            )
        });
        line
    };
    if ["letters.archive", "letters.paper", "letters.printing"]
        .iter()
        .any(|technique| town.holds(technique))
    {
        let line = readers(&pick, &[Track::Clerk, Track::Faith]);
        if !line.is_empty() {
            pick.give(Place::Library, &line, |_, _| false);
        }
    }

    // The school, once the town holds schools: a reader of the faith first, then of the clerks.
    let school = town.holds("letters.schools") || town.holds("letters.public_school");
    if school {
        let line = readers(&pick, &[Track::Faith, Track::Clerk]);
        if !line.is_empty() {
            pick.give(Place::School, &line, |_, _| false);
        }
    }
    // Before that, the eldest reader with nothing to keep teaches on the bench.
    if !pick.keepers.has.contains(&Place::School) {
        pick.keepers.elder = town
            .who
            .iter()
            .filter(|who| who.reads && who.stage >= Stage::Grown && who.able())
            .filter(|who| !pick.keepers.keeps.contains_key(&who.id) && !who.rules)
            .filter(|who| !pick.on_the_road(who))
            .filter(|who| !who.paid || who.stage == Stage::Elder)
            .max_by_key(|who| (who.age, std::cmp::Reverse(who.id)))
            .map(|who| who.id);
    }

    pick.keepers
}
