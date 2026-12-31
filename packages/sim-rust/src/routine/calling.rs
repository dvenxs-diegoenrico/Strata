//! Where the game puts each resident to work: the place and the hours of a day follow from it.
use super::facts::{Stage, Track, Who};
use super::plan::Plan;
use super::{Because, Doing, Place};
use crate::campaign::{Area, DwellingState, HoldingKind, Post, WorkshopKind};

/// Where the game puts someone to work, for a day's purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Calling {
    /// Minding the place they keep.
    Keeper(Place),
    /// One of a workshop's staff, on a day they are there.
    Shop(WorkshopKind),
    Head(Post),
    Ruler,
    Sea,
    /// At a place on the land all day: field, woods, rock, pasture, shore, a building site.
    Land(Place, Doing),
    WatchDay,
    WatchNight,
    /// Helping at a stall and carrying for it.
    Porter(usize),
    /// At a kept place as one of its people.
    At(Place, Doing),
    Healer,
    /// About the plaza: a politician speaking, a spy listening, a soldier at drill.
    Plaza(Doing),
}

impl Plan<'_> {
    pub(super) fn job(&self, who: &Who) -> Because {
        match who.job {
            Some(job) => Because::Job {
                track: job.track,
                rank: job.rank,
            },
            None => Because::Week(who.activity),
        }
    }

    /// A field for someone the game put on the land: their holding, else one of the town's.
    pub(super) fn field(&self, who: &Who) -> Place {
        let campaign = self.town.campaign;
        if let Some(field) = campaign.field_of(who.id) {
            return Place::Field(field);
        }
        let fields: Vec<usize> = campaign
            .holdings()
            .iter()
            .enumerate()
            .filter(|(_, h)| h.kind == HoldingKind::Field && h.town == self.town.town && !h.gone)
            .map(|(at, _)| at)
            .collect();
        match fields.len() {
            0 => Place::Field(0),
            count => Place::Field(fields[who.id % count]),
        }
    }

    /// A house or a workshop going up in the town, for the hands sent to the works.
    pub(super) fn site(&self, who: &Who) -> Option<Place> {
        let campaign = self.town.campaign;
        for kind in WorkshopKind::ALL {
            if let Some(raising) = campaign.raising_shop(self.town.town, kind) {
                if raising.builder == who.id || raising.helpers.contains(&who.id) {
                    return Some(Place::Works(1_000 + kind as usize));
                }
            }
        }
        let sites: Vec<usize> = campaign
            .dwellings(self.town.town)
            .iter()
            .enumerate()
            .filter(|(_, d)| matches!(d.state(self.town.day), DwellingState::Works { .. }))
            .map(|(at, _)| at)
            .collect();
        (who.area == Some(Area::Works) && !sites.is_empty())
            .then(|| Place::Works(sites[who.id % sites.len()]))
    }

    /// Whether today is a day of work for them, as the game has it: nothing pulls them out.
    pub(super) fn at_work(&self, who: &Who) -> bool {
        who.paid
            && who.stage >= Stage::Youth
            && who.able()
            && !self.today.pulls.contains_key(&who.id)
            && !(self.keepers.elder == Some(who.id) && self.pupils())
    }

    /// Whether the town has them at sea today.
    pub(super) fn at_sea(&self, who: &Who) -> bool {
        self.at_work(who) && self.calling(who).0 == Calling::Sea
    }

    /// Whether they head the fishing and are at the landing today.
    pub(super) fn heads_landing(&self, who: &Who) -> bool {
        self.at_work(who) && self.calling(who).0 == Calling::Head(Post::Sea)
    }

    pub(super) fn calling(&self, who: &Who) -> (Calling, Because) {
        let job = self.job(who);
        if let Some(&place) = self.keepers.keeps.get(&who.id) {
            return (Calling::Keeper(place), Because::Keeps(place));
        }
        if let Some((kind, true)) = who.shop {
            return (Calling::Shop(kind), Because::Hired(kind));
        }
        if who.rules {
            return (Calling::Ruler, Because::Rules);
        }
        if self.goods.owned && self.goods.parts.contains_key(&who.id) {
            // One of the boats the game says landed fish today (`fish_trade`).
            return (Calling::Sea, job);
        }
        if let Some(post) = who.post {
            return (Calling::Head(post), Because::Heads(post));
        }
        if who.healer || who.track == Some(Track::Medicine) {
            return (Calling::Healer, job);
        }
        if self.town.campaign.makes_today(who.id) {
            // Building an oven or a hand mill for their own home.
            return (
                Calling::Land(self.home(who), Doing::Build),
                Because::Week(who.activity),
            );
        }
        if let Some(site) = self.site(who) {
            let because = match who.area {
                Some(Area::Works) => Because::Hands(Area::Works),
                _ => job,
            };
            return (Calling::Land(site, Doing::Build), because);
        }
        // The town's count of hands, where it sends them away from the fields.
        match who.area {
            Some(Area::Sea) => return (Calling::Sea, Because::Hands(Area::Sea)),
            Some(Area::Woods) => {
                return (
                    Calling::Land(Place::Woods, Doing::Fell),
                    Because::Hands(Area::Woods),
                )
            }
            Some(Area::Watch) => {
                let night = who.id % 2 == 1;
                let shift = if night {
                    Calling::WatchNight
                } else {
                    Calling::WatchDay
                };
                return (shift, Because::Hands(Area::Watch));
            }
            _ => {}
        }
        let stall = |plan: &Self| {
            let stalls = &plan.keepers.stalls;
            (!stalls.is_empty()).then(|| stalls[who.id % stalls.len()])
        };
        let at = |place: Place, doing: Doing, plan: &Self| {
            if plan.kept(place) {
                Calling::At(place, doing)
            } else {
                Calling::Land(plan.home(who), doing)
            }
        };
        let calling = match who.track {
            Some(Track::Trade) => match stall(self) {
                Some(keeper) => Calling::Porter(keeper),
                None => Calling::Plaza(Doing::Sell),
            },
            Some(Track::Craft) => at(Place::Smithy, Doing::Forge, self),
            Some(Track::Faith) => at(Place::Chapel, Doing::Pray, self),
            Some(Track::Herder) => Calling::Land(Place::Pasture, Doing::Herd),
            Some(Track::Fisher) => Calling::Land(Place::Shore, Doing::Fish),
            Some(Track::Forester) => Calling::Land(Place::Woods, Doing::Fell),
            Some(Track::Miner) => Calling::Land(Place::Rock, Doing::Mine),
            Some(Track::Clerk) => Calling::At(Place::Hall, Doing::Write),
            // The day the levy is gathered they go from door to door.
            Some(Track::Collector) if self.today.levy.is_some() => Calling::Plaza(Doing::Collect),
            Some(Track::Collector) => Calling::At(Place::Hall, Doing::Collect),
            Some(Track::Envoy) => Calling::At(Place::Hall, Doing::Parley),
            Some(Track::Judge) => Calling::At(Place::Hall, Doing::Judge),
            Some(Track::Mercenary) => Calling::At(Place::Hall, Doing::Guard),
            Some(Track::Politician) => Calling::Plaza(Doing::Preach),
            Some(Track::Spy) => Calling::Plaza(Doing::Loaf),
            Some(Track::Soldier) => Calling::Plaza(Doing::Drill),
            Some(Track::Sailor) => Calling::Land(Place::Dock, Doing::Sail),
            // The Sereno is the night watchman by name: the first rank of the guard.
            Some(Track::Guard) if who.rank() == 1 => Calling::WatchNight,
            Some(Track::Guard) => Calling::WatchDay,
            Some(Track::Farmer | Track::Medicine) | None => {
                Calling::Land(self.field(who), Doing::Farm)
            }
        };
        (calling, job)
    }
}
