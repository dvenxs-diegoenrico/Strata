//! What the chronicle says happened in a town today, and whom it pulls out of their routine.
use std::collections::BTreeMap;

use super::facts::{Stage, Town};
use super::judged::Judged;
use super::keepers::Keepers;
use super::rules::rules;
use crate::campaign::{DayPart, EventKind, FendSeen, Lender, Sentence};

/// A burial held today.
#[derive(Debug, Clone)]
pub(super) struct Burial {
    pub event: usize,
    pub dead: usize,
    /// Those the game names: whoever pays for it first.
    pub cast: Vec<usize>,
    /// Who says the words, when the town has a chapel open.
    pub priest: Option<usize>,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Birth {
    pub event: usize,
    pub mother: usize,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct Wedding {
    pub event: usize,
    pub pair: [usize; 2],
    pub priest: Option<usize>,
}

/// People in the plaza because of a protest, a riot or a rising.
#[derive(Debug, Clone)]
pub(super) struct Crowd {
    pub event: usize,
    pub rising: bool,
}

/// A cargo a merchant of this town sends off today.
#[derive(Debug, Clone, Copy)]
pub(super) struct Sailing {
    pub event: usize,
    pub merchant: usize,
    pub grain: u32,
}

/// Coin lent today.
#[derive(Debug, Clone, Copy)]
pub(super) struct Lent {
    pub lender: Lender,
    pub borrower: usize,
    pub coins: u64,
}

/// A day the town keeps for its dead, or the feast it has become.
#[derive(Debug, Clone)]
pub(super) struct Kept {
    /// What the chronicle says of it today.
    pub event: usize,
    pub feast: bool,
    /// Who tells the story.
    pub leader: Option<usize>,
    /// Everybody who comes.
    pub parts: BTreeMap<usize, DayPart>,
}

/// What pulls one person out of their day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Pull {
    Burial(usize),
    /// The mother herself, or one of her home.
    Birth(usize, bool),
    Wedding(usize),
    Crowd,
}

#[derive(Debug, Default)]
pub(super) struct Today {
    pub burials: Vec<Burial>,
    pub births: Vec<Birth>,
    pub weddings: Vec<Wedding>,
    pub crowd: Option<Crowd>,
    pub sailings: Vec<Sailing>,
    pub lent: Vec<Lent>,
    /// A comfort given or a call at a door: the event and the two it names.
    pub talks: Vec<(usize, usize, usize)>,
    /// A theft the watch saw: the event, the thief and the owner.
    pub caught: Vec<(usize, usize, usize)>,
    /// What the young did and was judged today.
    pub judged: Vec<Judged>,
    /// The levy was gathered today: its event.
    pub levy: Option<usize>,
    /// Who went out for food because their home could not buy bread.
    pub fends: Vec<FendSeen>,
    /// The town keeps one of its days today (`remembrance`).
    pub kept: Option<Kept>,
    pub pulls: BTreeMap<usize, Pull>,
}

impl Today {
    pub fn of(town: &Town, keepers: &Keepers) -> Self {
        let rule = rules();
        let campaign = town.campaign;
        let mut today = Self::default();
        let here = |id: usize| town.get(id).is_some();
        let priest = keepers.of.get(&super::Place::Chapel).copied();

        for event in town.today(EventKind::Funeral) {
            let dead = event
                .cause
                .and_then(|death| campaign.event(death))
                .and_then(|death| death.actors.first().copied());
            let Some(dead) = dead else {
                continue;
            };
            let cast: Vec<usize> = event
                .actors
                .iter()
                .copied()
                .filter(|&id| here(id))
                .collect();
            let at = today.burials.len();
            for &id in &cast {
                today.pulls.entry(id).or_insert(Pull::Burial(at));
            }
            if let Some(priest) = priest.filter(|priest| !cast.contains(priest)) {
                today.pulls.entry(priest).or_insert(Pull::Burial(at));
            }
            today.burials.push(Burial {
                event: event.id,
                dead,
                cast,
                priest,
            });
        }

        for event in town.today(EventKind::Birth) {
            let Some(mother) = event.actors.first().and_then(|&id| town.get(id)) else {
                continue;
            };
            let at = today.births.len();
            today
                .pulls
                .entry(mother.id)
                .or_insert(Pull::Birth(at, true));
            for &id in town.members(mother.home) {
                today.pulls.entry(id).or_insert(Pull::Birth(at, false));
            }
            today.births.push(Birth {
                event: event.id,
                mother: mother.id,
            });
        }

        for event in town.today(EventKind::Marriage) {
            let &[groom, bride] = event.actors.as_slice() else {
                continue;
            };
            if !here(groom) || !here(bride) {
                continue;
            }
            let at = today.weddings.len();
            for id in [groom, bride] {
                today.pulls.insert(id, Pull::Wedding(at));
            }
            if let Some(priest) = priest {
                today.pulls.entry(priest).or_insert(Pull::Wedding(at));
            }
            today.weddings.push(Wedding {
                event: event.id,
                pair: [groom, bride],
                priest,
            });
        }

        // A protest or a riot names nobody. The crowd is drawn from the group that takes to the
        // street, those in the lowest spirits first: who stood there is the view's choice, that
        // a crowd stood there is the game's.
        let unrest = town.today(EventKind::Unrest).last();
        let rising = campaign.rebellion(town.town).and_then(|rising| {
            town.today(EventKind::War)
                .last()
                .map(|event| (event, rising.organizer))
        });
        if let Some((event, organizer)) = rising
            .map(|(event, organizer)| (event, Some(organizer)))
            .or(unrest.map(|event| (event, None)))
        {
            let size = (town.who.len() * rule.limits.crowd_permille / 1_000)
                .clamp(2, rule.limits.crowd_max);
            let street = &campaign.grouping(town.world, town.town)[1];
            let mut people: Vec<_> = street
                .iter()
                .filter_map(|&id| town.get(id))
                .filter(|who| who.stage >= Stage::Grown && who.able())
                .filter(|who| !today.pulls.contains_key(&who.id))
                .filter(|who| !keepers.keeps.contains_key(&who.id) && !who.rules)
                .map(|who| (who.mood, who.id))
                .collect();
            people.sort_unstable();
            let mut people: Vec<usize> = people.into_iter().take(size).map(|(_, id)| id).collect();
            if let Some(organizer) = organizer.filter(|&id| here(id) && !people.contains(&id)) {
                people.push(organizer);
            }
            for &id in &people {
                today.pulls.insert(id, Pull::Crowd);
            }
            today.crowd = Some(Crowd {
                event: event.id,
                rising: organizer.is_some(),
            });
        }

        for event in town.today(EventKind::SeaDeparture) {
            let Some(&merchant) = event.actors.first().filter(|&&id| here(id)) else {
                continue;
            };
            let grain = campaign
                .sea_cargo()
                .iter()
                .find(|cargo| {
                    cargo.departure == town.day
                        && cargo.from == town.town
                        && cargo.merchant.is_some_and(|trip| trip.person == merchant)
                })
                .map_or(0, |cargo| cargo.grain);
            today.sailings.push(Sailing {
                event: event.id,
                merchant,
                grain,
            });
        }

        for loan in campaign.loans() {
            let in_town = campaign
                .household(loan.borrower)
                .is_some_and(|home| home.town == town.town);
            if loan.opened == town.day && town.day > 0 && in_town {
                today.lent.push(Lent {
                    lender: loan.lender,
                    borrower: loan.borrower,
                    coins: loan.principal,
                });
            }
        }

        for event in town.today(EventKind::Talk) {
            if let &[a, b] = event.actors.as_slice() {
                if here(a) && here(b) {
                    today.talks.push((event.id, a, b));
                }
            }
        }
        for event in town.today(EventKind::Justice) {
            // A private warning is given on the spot, and what the town says of a sentence, work done or a clean start is no judgement.
            let judged = campaign.is_sentence(event)
                && campaign.young_sentence(event.id) != Some(Sentence::Warning);
            if let &[thief, owner] = event.actors.as_slice() {
                if !judged || !here(thief) {
                    continue;
                }
                let file = campaign.case_of(event.id);
                match file.and_then(|theft| campaign.case_file(theft)) {
                    Some(file) => today.judged.push(Judged {
                        event: event.id,
                        child: thief,
                        judge: file.judged.as_ref().and_then(|judged| judged.judge),
                    }),
                    None => today.caught.push((event.id, thief, owner)),
                }
            }
        }
        today.levy = town.today(EventKind::Levy).last().map(|event| event.id);
        // The keeping's own event: two of a town's days can fall on one date.
        let keeping = campaign.special_day(town.town);
        if let Some((keeping, event)) = keeping.and_then(|kept| Some((kept, kept.day.last?))) {
            today.kept = Some(Kept {
                event,
                feast: keeping.day.feast,
                leader: keeping.leader,
                parts: keeping.parts.iter().copied().collect(),
            });
        }
        let fends = campaign.fend_seen();
        let fends = fends.filter(|seen| seen.town == town.town && here(seen.person));
        today.fends = fends.copied().collect();
        today
    }
}
