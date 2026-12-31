//! What each person has done that a town could tell of, and who has done the most of it.
use super::*;

/// What somebody has done in a town.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Deeds {
    /// Years at the top of the trade they are in.
    pub master: u32,
    pub rank: Option<(u8, u8)>,
    pub meals: u32,
    pub thefts: u32,
    pub ruled: u32,
    pub starved: u32,
    pub risings: u32,
    /// The last event behind each kind.
    pub behind: [Option<usize>; FameKind::COUNT],
}

impl Campaign {
    fn deeds(&mut self, town: usize, person: usize, kind: FameKind, event: usize) -> &mut Deeds {
        let deeds = self.fames.deeds.entry((town, person)).or_default();
        deeds.behind[kind as usize] = Some(event);
        deeds
    }

    /// Somebody has gone up to the top ranks of their trade.
    pub(in super::super) fn fame_ranked(
        &mut self,
        town: usize,
        person: usize,
        rank: u8,
        event: usize,
    ) {
        if self.fames.on && rank >= rules().earns.top_rank {
            self.deeds(town, person, FameKind::Master, event);
        }
    }

    pub(in super::super) fn fame_fed(
        &mut self,
        town: usize,
        keeper: usize,
        meals: u32,
        event: usize,
    ) {
        if self.fames.on && meals > 0 {
            self.deeds(town, keeper, FameKind::Giver, event).meals += meals;
        }
    }

    /// The guards stopped a thief: which of them no event says, but who led them is known.
    pub(in super::super) fn fame_stopped(&mut self, town: usize, event: usize) {
        if !self.fames.on {
            return;
        }
        if let Some(chief) = self.holder(town, Post::Watch) {
            let deeds = self.deeds(town, chief.person, FameKind::Watch, event);
            deeds.thefts += 1;
        }
    }

    pub(in super::super) fn fame_seated(&mut self, town: usize, ruler: usize, event: usize) {
        if self.fames.on {
            self.deeds(town, ruler, FameKind::GoodRuler, event);
        }
    }

    pub(in super::super) fn fame_starved(&mut self, town: usize, event: usize) {
        if let Some(seat) = self.seat(town).filter(|_| self.fames.on) {
            let deeds = self.deeds(town, seat.ruler, FameKind::BadRuler, event);
            deeds.starved += 1;
        }
    }

    pub(in super::super) fn fame_rose(&mut self, town: usize, event: usize) {
        if let Some(seat) = self.seat(town).filter(|_| self.fames.on) {
            let deeds = self.deeds(town, seat.ruler, FameKind::BadRuler, event);
            deeds.risings += 1;
        }
    }

    /// The year that ends is added to whoever spent it at the top of a trade or in the seat, and those
    /// who died before it are let go: only what a town already tells of them is left.
    pub(super) fn count_the_year(&mut self, world: &World) {
        let (day, top) = (self.day, rules().earns.top_rank);
        self.fames.deeds.retain(|&(_, person), _| {
            let died = world.people[person].died;
            died.is_none_or(|month| day / DAYS_PER_MONTH <= month + DAYS_PER_YEAR / DAYS_PER_MONTH)
        });
        for (&person, job) in &self.jobs {
            if job.rank < top || world.people[person].died.is_some() {
                continue;
            }
            let town = world.people[person].town;
            let deeds = self.fames.deeds.entry((town, person)).or_default();
            if deeds.rank.is_some_and(|(track, _)| track != job.track) {
                // Another trade: they start again.
                deeds.master = 0;
            }
            deeds.rank = Some((job.track, job.rank));
            deeds.master += 1;
        }
        for (town, seat) in self.seats.iter().enumerate().take(self.town_count) {
            if let Some(seat) = seat.filter(|seat| seat.since_day + DAYS_PER_YEAR <= day) {
                let deeds = self.fames.deeds.entry((town, seat.ruler)).or_default();
                deeds.ruled += 1;
            }
        }
    }

    /// What somebody has done of this kind in a town, if it is enough to tell of.
    pub(super) fn earned(&self, town: usize, person: usize, kind: FameKind) -> Option<Fact> {
        let deeds = self.fames.deeds.get(&(town, person))?;
        let rule = &rules().earns;
        let floor = rule.floors[kind as usize];
        let (unit, number) = match kind {
            FameKind::Master => (Unit::Years, deeds.master),
            FameKind::Giver => (Unit::Meals, deeds.meals),
            FameKind::Watch => (Unit::Thefts, deeds.thefts),
            FameKind::GoodRuler => {
                let hungry = deeds.starved * rule.years_per_death > deeds.ruled;
                if deeds.risings > 0 || hungry {
                    return None;
                }
                (Unit::Years, deeds.ruled)
            }
            FameKind::BadRuler if deeds.starved < floor && deeds.risings >= rule.risings => {
                (Unit::Risings, deeds.risings)
            }
            FameKind::BadRuler => (Unit::Starved, deeds.starved),
        };
        let weight = match kind {
            FameKind::BadRuler => deeds.starved + deeds.risings * rule.rising_weighs,
            _ => number,
        };
        (number >= floor || unit == Unit::Risings).then_some(Fact {
            unit,
            number,
            rank: deeds.rank.filter(|_| kind == FameKind::Master),
            event: deeds.behind[kind as usize],
            weight,
        })
    }

    /// Who has done the most of it in a town: the lower id if two did the same.
    pub(super) fn foremost(&self, town: usize, kind: FameKind) -> Option<(usize, Fact)> {
        let of_town = self.fames.deeds.range((town, 0)..(town + 1, 0));
        let earned = of_town.filter_map(|(&(_, id), _)| Some((id, self.earned(town, id, kind)?)));
        earned.max_by_key(|(id, fact)| (fact.weight, std::cmp::Reverse(*id)))
    }
}
