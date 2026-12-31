//! Who begins a custom: a resident, by name, who saw somebody go hungry.
use super::*;

const KINDNESS: usize = 3;
/// The best thought of somebody of one's own home.
const OWN: i8 = 100;

/// Somebody who would begin a custom, which, and what told of the hunger behind it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct Begins {
    pub town: usize,
    pub who: usize,
    pub kind: CustomKind,
    pub cause: usize,
}

impl Campaign {
    pub(in super::super) fn note_hungry(&mut self, person: usize, event: usize) {
        if self.customs.on {
            self.customs.hungry.push(Seen {
                person,
                event,
                died: false,
                family: Vec::new(),
            });
        }
    }

    /// A death has been told: if it was of hunger, those close to them can be moved by it.
    pub(in super::super) fn note_starved(
        &mut self,
        world: &World,
        person: usize,
        cause: DeathCause,
        event: usize,
    ) {
        if self.customs.on && cause == DeathCause::Hunger {
            let family = self.family_left(world, person);
            self.customs.hungry.push(Seen {
                person,
                event,
                died: true,
                family,
            });
        }
    }

    /// Once a month: a town with room for a custom begins one if somebody would.
    pub(in super::super) fn begin_customs(&mut self, world: &mut World) {
        if !self.customs.on {
            return;
        }
        let rule = &rules().begins;
        let (day, events) = (self.day, &self.events);
        self.customs
            .hungry
            .retain(|seen| day - events[seen.event].day <= rule.seen_days);
        for town in 0..self.town_count {
            if !self.has_room(town) {
                continue;
            }
            let begins = self.who_begins(world, town);
            if self.ask_to_begin(world, town, begins) {
                continue;
            }
            if let Some(begins) = begins {
                self.begin_custom(world, begins.who, begins.kind, begins.cause);
            }
        }
    }

    /// Whether a town can have another custom: not too soon after the last, nor too many.
    pub(super) fn has_room(&self, town: usize) -> bool {
        let rule = &rules().begins;
        let began = self.customs.began.get(&town);
        began.is_none_or(|&began| self.day - began >= rule.rest_days)
            && self.customs(town).count() < rule.most
    }

    /// Whoever cares most for somebody who went hungry of late, which custom is theirs, and what told
    /// of that hunger.
    pub(super) fn who_begins(&self, world: &World, town: usize) -> Option<Begins> {
        let adults = world.residents(town);
        let able = adults.filter(|&id| {
            self.lives[id].traits[KINDNESS] >= rules().begins.kindness
                && !self.declined_lately(id, true)
        });
        let begins = able.filter_map(|id| {
            let (cares, kind, cause) = self.would_lay(world, id, town)?;
            Some((cares, std::cmp::Reverse(id), kind, cause))
        });
        let (_, std::cmp::Reverse(who), kind, cause) = begins.max()?;
        Some(Begins {
            town,
            who,
            kind,
            cause,
        })
    }

    /// The table somebody would lay whatever their character, how much they care for who they saw go
    /// hungry, and what told of it.
    pub(super) fn would_lay(
        &self,
        world: &World,
        id: usize,
        town: usize,
    ) -> Option<(i8, CustomKind, usize)> {
        if !self.could_begin(world, id) {
            return None;
        }
        let kind = self.their_custom(id, town)?;
        // The lean weeks come every year: only a death makes somebody do something about them.
        let (cares, cause) = self.saw_hunger(id, kind == CustomKind::LastLoaves)?;
        Some((cares, kind, cause))
    }

    /// Whether somebody asked of late did not begin one: by the player's choice alone, or by any.
    pub(super) fn declined_lately(&self, id: usize, chosen: bool) -> bool {
        self.customs.declined.is_some_and(|no| {
            no.who == id && (no.chosen || !chosen) && self.day - no.day < rules().begins.asked_days
        })
    }

    /// Whether a custom can still begin in this town as it was thought: the day may have moved whoever
    /// would, or taken from the town the day it was for.
    pub(super) fn still_begins(&self, world: &World, begins: Begins) -> bool {
        let Begins {
            town, who, kind, ..
        } = begins;
        let person = &world.people[who];
        person.died.is_none()
            && person.town == town
            && self.has_room(town)
            && self.customs(town).all(|custom| custom.kind != kind)
            && (kind != CustomKind::TableOfTheDay || self.mourned_table(who, town).is_some())
    }

    /// Grown up, alive, keeping none yet and with bread to spare at home.
    pub(super) fn could_begin(&self, world: &World, id: usize) -> bool {
        let rule = &rules().begins;
        let home = self.lives[id].household;
        world.people[id].died.is_none()
            && world.people[id].age(self.day / DAYS_PER_MONTH) >= 16
            && self.customs.kept.iter().all(|custom| custom.keeper != id)
            && self.purse(home) >= rule.spare_days * self.bread_cost(home)
            && self.homes[home]
                .members
                .iter()
                .all(|&id| self.lives[id].hunger < rules().table.hunger)
    }

    /// How much they care for whoever they saw go hungry, or only die of it, and what told of it: their
    /// own first.
    fn saw_hunger(&self, id: usize, dead: bool) -> Option<(i8, usize)> {
        let home = &self.homes[self.lives[id].household].members;
        let seen = self.customs.hungry.iter().filter(|seen| seen.died || !dead);
        let seen = seen.filter_map(|seen| {
            let cares = if home.contains(&seen.person) || seen.family.contains(&id) {
                OWN
            } else {
                self.opinion_of(id, seen.person)
            };
            (cares >= rules().begins.cares_from).then_some((cares, seen.event))
        });
        seen.max()
    }

    /// Which table somebody would lay: that of the day they mourn, that of the boats if somebody
    /// at home works at sea, else that of the lean weeks. `None` if the town has it already.
    fn their_custom(&self, id: usize, town: usize) -> Option<CustomKind> {
        let home = &self.homes[self.lives[id].household].members;
        let mourns = self.mourned_table(id, town).is_some();
        let kind = if mourns {
            CustomKind::TableOfTheDay
        } else if home.iter().any(|&id| self.fishes(id)) {
            CustomKind::FirstCatch
        } else {
            CustomKind::LastLoaves
        };
        let taken = self.customs(town).any(|custom| custom.kind == kind);
        (!taken).then_some(kind)
    }

    /// The hunger or epidemic with a day in this town that took somebody from them.
    fn mourned_table(&self, id: usize, town: usize) -> Option<Calamity> {
        let days = self.days_kept(town);
        let mut days = days.filter(|day| matches!(day.kind, Calamity::Hunger | Calamity::Epidemic));
        let lost = |event| {
            self.holds_of(id)
                .any(|held| held.event == event && held.loss)
        };
        days.find(|day| lost(day.event)).map(|day| day.kind)
    }

    pub(super) fn begin_custom(
        &mut self,
        world: &World,
        who: usize,
        kind: CustomKind,
        cause: usize,
    ) {
        let town = world.people[who].town;
        let about = self.mourned_table(who, town);
        let about = about.filter(|_| kind == CustomKind::TableOfTheDay);
        let hungry = self.events[cause].actors[0];
        let name = world.people[who].name(who);
        let saw = if hungry == who {
            "Pasó hambre y no lo olvida".to_owned()
        } else {
            let other = world.people[hungry].name(hungry);
            let died = self.events[cause].kind == EventKind::Death;
            let what = ["pasó", "murió de"][usize::from(died)];
            format!("No olvida que {other} {what} hambre")
        };
        let text = format!(
            "{name} empieza en {} una costumbre: {}. {saw}, y cada año pondrá pan para quien no tenga.",
            TOWN_NAMES[town],
            kind.name(),
        );
        let event = self.event_add(EventKind::Custom, Some(town), &[who], Some(cause), text);
        self.customs.kept.push(Custom {
            town,
            kind,
            founder: who,
            keeper: who,
            event,
            since: self.day,
            about,
            times: 0,
            missed: 0,
            last: None,
            homes: vec![(self.lives[who].household, 0)],
            fed: 0,
            refused: Vec::new(),
            said: Vec::new(),
            heir: None,
        });
        self.customs.began.insert(town, self.day);
        self.customs.totals.begun[kind as usize] += 1;
    }
}
