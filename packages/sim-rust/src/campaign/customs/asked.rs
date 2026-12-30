//! What the followed life is asked: to begin a custom when it could, whatever its character, and to
//! take one on when its keeper is gone. Left to character it does what a resident does, that same day.
use super::*;

/// What a card about a custom is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Asked {
    /// The table they would lay, and what told of the hunger behind it.
    Begin { kind: CustomKind, cause: usize },
    /// The custom that began with this event, whose keeper is gone.
    Take { event: usize },
}

pub(super) const YES: usize = 0;
const NO: usize = 1;

impl Campaign {
    /// Nobody of the town begins a custom this month: the followed life is asked, if it could.
    pub(super) fn ask_to_begin(&mut self, world: &mut World, town: usize) {
        let seat = self.followed.filter(|_| self.choices_on);
        let Some(id) = seat.filter(|&id| world.people[id].town == town) else {
            return;
        };
        if let Some((_, kind, cause)) = self.would_lay(world, id, town) {
            // One kind enough would have begun it already.
            self.custom_arises(world, id, NO, Asked::Begin { kind, cause });
        }
    }

    /// The evening before a table whose keeper is gone, whoever is next is asked if they are followed.
    pub(in super::super) fn customs_evening(&mut self, world: &mut World) {
        let Some(id) = self.followed.filter(|_| self.customs.on && self.choices_on) else {
            return;
        };
        let tomorrow = (self.day + 1) % DAYS_PER_YEAR;
        let kept = self.customs.kept.iter();
        let due = kept.filter(|custom| self.day_of_table(custom) == Some(tomorrow));
        let theirs = due.filter(|custom| self.waits_for(world, custom, id));
        let events: Vec<usize> = theirs.map(|custom| custom.event).collect();
        for event in events {
            self.custom_arises(world, id, YES, Asked::Take { event });
        }
    }

    /// Whether this custom has lost its keeper and this person is next.
    fn waits_for(&self, world: &World, custom: &Custom, id: usize) -> bool {
        let keeper = &world.people[custom.keeper];
        (keeper.died.is_some() || keeper.town != custom.town)
            && self.next_keeper(world, custom) == Some(id)
    }

    pub(in super::super) fn custom_stands(&self, world: &World, id: usize, ask: Asked) -> bool {
        match ask {
            Asked::Begin { kind, .. } => {
                let town = world.people[id].town;
                self.has_room(town)
                    && self.could_begin(world, id)
                    && self.customs(town).all(|custom| custom.kind != kind)
            }
            Asked::Take { event } => self
                .custom_begun(event)
                .is_some_and(|custom| self.waits_for(world, custom, id)),
        }
    }

    pub(in super::super) fn act_custom(
        &mut self,
        world: &World,
        id: usize,
        ask: Asked,
        option: usize,
    ) {
        match ask {
            Asked::Begin { kind, cause } if option == YES => {
                self.begin_custom(world, id, kind, cause);
            }
            Asked::Begin { .. } => {
                self.customs.declined = Some((id, self.day));
            }
            // They are next already: it passes to them on its day, as to anybody.
            Asked::Take { .. } if option == YES => {}
            Asked::Take { event } => {
                let home = self.lives[id].household;
                let mut kept = self.customs.kept.iter_mut();
                if let Some(custom) = kept.find(|custom| custom.event == event) {
                    custom.refused.push(home);
                }
            }
        }
    }

    /// The custom that began with this event.
    pub(in super::super) fn custom_begun(&self, event: usize) -> Option<&Custom> {
        let mut kept = self.customs.kept.iter();
        kept.find(|custom| custom.event == event)
    }

    /// How many times this home has paid for the table a card is about.
    pub(in super::super) fn years_of_table(&self, ask: Asked, home: usize) -> u32 {
        let Asked::Take { event } = ask else {
            return 0;
        };
        let custom = self.custom_begun(event);
        let mut homes = custom.into_iter().flat_map(|custom| &custom.homes);
        homes.find(|(id, _)| *id == home).map_or(0, |&(_, n)| n)
    }

    /// The most days of its bread a home gives in a year, and what they cost today.
    pub(in super::super) fn most_given(&self, home: usize) -> (u64, u64) {
        let days = rules().joins.share_days;
        (days, days * self.bread_cost(home))
    }
}
