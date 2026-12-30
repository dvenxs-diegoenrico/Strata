//! What the followed life is asked: to begin a custom when it could, whatever its character, and to
//! take one on when its keeper is gone. Left to character it does what a resident does, that same day.
use super::*;

/// What a card about a custom is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Asked {
    /// The table they would lay, what told of the hunger behind it, and who begins one that same day
    /// if they do not.
    Begin {
        kind: CustomKind,
        cause: usize,
        otherwise: Option<Begins>,
    },
    /// To help pay for the custom that began with this event, as long as its keeper has it.
    Join { event: usize },
    /// The custom that began with this event, whose keeper is gone.
    Take { event: usize },
}

pub(super) const YES: usize = 0;
const NO: usize = 1;

impl Campaign {
    /// The followed life is asked before anybody else begins a custom, if it could: whoever would have
    /// begun one does it that same day when they say no. Says whether they were asked.
    pub(super) fn ask_to_begin(
        &mut self,
        world: &mut World,
        town: usize,
        begins: Option<Begins>,
    ) -> bool {
        let seat = self.followed.filter(|_| self.choices_on);
        let Some(id) = seat.filter(|&id| world.people[id].town == town) else {
            return false;
        };
        let theirs = begins.is_some_and(|begins| begins.who == id);
        if !theirs && (self.delegated(MomentKind::Custom) || self.declined_lately(id, false)) {
            return false;
        }
        let Some((_, kind, cause)) = self.would_lay(world, id, town) else {
            return false;
        };
        let ask = Asked::Begin {
            kind,
            cause,
            otherwise: begins.filter(|_| !theirs),
        };
        self.custom_arises(world, id, if theirs { YES } else { NO }, ask);
        true
    }

    /// The evening before a table: the followed life is asked to take it on, if its keeper is gone and
    /// they are next, or whether their home helps to pay for it, once for each keeper.
    pub(in super::super) fn customs_evening(&mut self, world: &mut World) {
        let Some(id) = self.followed.filter(|_| self.customs.on && self.choices_on) else {
            return;
        };
        let tomorrow = (self.day + 1) % DAYS_PER_YEAR;
        let kept = self.customs.kept.iter();
        let due = kept.filter(|custom| self.day_of_table(custom) == Some(tomorrow));
        let theirs = due.filter(|custom| self.waits_for(world, custom, id));
        let mut asks: Vec<(usize, Asked)> = theirs
            .map(|custom| {
                (
                    YES,
                    Asked::Take {
                        event: custom.event,
                    },
                )
            })
            .collect();
        // Left to character, their home helps who it thinks well of, as any other.
        if !self.delegated(MomentKind::Custom) {
            let home = self.lives[id].household;
            let kept = self.customs.kept.iter();
            let due = kept.filter(|custom| {
                self.day_of_table(custom) == Some(tomorrow) && self.could_join(world, custom, id)
            });
            asks.extend(due.map(|custom| {
                let likes = self.home_likes(world, home, custom.keeper);
                (
                    if likes { YES } else { NO },
                    Asked::Join {
                        event: custom.event,
                    },
                )
            }));
        }
        for (usual, ask) in asks {
            self.custom_arises(world, id, usual, ask);
        }
    }

    /// Whether somebody can say if their home helps this keeper: they speak for it, it has bread to give
    /// and has not said yet.
    fn could_join(&self, world: &World, custom: &Custom, id: usize) -> bool {
        let home = self.lives[id].household;
        let (person, keeper) = (&world.people[id], &world.people[custom.keeper]);
        self.seat_in(world, home) == Some(id)
            && person.town == custom.town
            && keeper.died.is_none()
            && keeper.town == custom.town
            && self.lives[custom.keeper].household != home
            && custom.said.iter().all(|(said, _)| *said != home)
            && self.could_give(home) > 0
    }

    /// Whether this custom has lost its keeper and this person is next.
    fn waits_for(&self, world: &World, custom: &Custom, id: usize) -> bool {
        let keeper = &world.people[custom.keeper];
        (keeper.died.is_some() || keeper.town != custom.town)
            && self.next_keeper(world, custom) == Some(id)
    }

    pub(in super::super) fn custom_stands(&self, world: &World, id: usize, ask: Asked) -> bool {
        match ask {
            Asked::Begin { kind, cause, .. } => {
                let begins = Begins {
                    town: world.people[id].town,
                    who: id,
                    kind,
                    cause,
                };
                self.could_begin(world, id) && self.still_begins(world, begins)
            }
            Asked::Join { event } => self
                .custom_begun(event)
                .is_some_and(|custom| self.could_join(world, custom, id)),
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
        chosen: bool,
    ) {
        match ask {
            Asked::Begin { kind, cause, .. } if option == YES => {
                self.begin_custom(world, id, kind, cause);
            }
            Asked::Begin { otherwise, .. } => {
                self.customs.declined = Some(Declined {
                    who: id,
                    day: self.day,
                    chosen,
                });
                if let Some(next) = otherwise.filter(|&next| self.still_begins(world, next)) {
                    self.begin_custom(world, next.who, next.kind, next.cause);
                }
            }
            // By character their home goes on helping whoever it thinks well of.
            Asked::Join { .. } if !chosen => {}
            Asked::Join { event } => {
                let home = self.lives[id].household;
                let mut kept = self.customs.kept.iter_mut();
                if let Some(custom) = kept.find(|custom| custom.event == event) {
                    custom.said.push((home, option == YES));
                }
            }
            Asked::Take { event } if option == YES => {
                // By character they are next already, as anybody.
                let mut kept = self.customs.kept.iter_mut();
                if let Some(custom) = kept.find(|custom| custom.event == event) {
                    custom.heir = chosen.then_some(id);
                }
            }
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
