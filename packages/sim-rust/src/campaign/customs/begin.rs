//! Who begins a custom: a resident, by name, who saw somebody go hungry.
use super::*;

const KINDNESS: usize = 3;
/// The best thought of somebody of one's own home.
const OWN: i8 = 100;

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
    pub(in super::super) fn begin_customs(&mut self, world: &World) {
        if !self.customs.on {
            return;
        }
        let rule = &rules().begins;
        let (day, events) = (self.day, &self.events);
        self.customs
            .hungry
            .retain(|seen| day - events[seen.event].day <= rule.seen_days);
        for town in 0..self.town_count {
            let rested = self.customs.began.get(&town);
            let rested = rested.is_none_or(|&began| self.day - began >= rule.rest_days);
            if rested && self.customs(town).count() < rule.most {
                if let Some((who, kind, cause)) = self.who_begins(world, town) {
                    self.begin_custom(world, who, kind, cause);
                }
            }
        }
    }

    /// Whoever cares most for somebody who went hungry of late, which custom is theirs, and what told
    /// of that hunger.
    pub(super) fn who_begins(
        &self,
        world: &World,
        town: usize,
    ) -> Option<(usize, CustomKind, usize)> {
        let adults = world.residents(town);
        let able = adults.filter(|&id| self.could_begin(world, id));
        let begins = able.filter_map(|id| {
            let kind = self.their_custom(id, town)?;
            // The lean weeks come every year: only a death makes somebody do something about them.
            let (cares, cause) = self.saw_hunger(id, kind == CustomKind::LastLoaves)?;
            Some((cares, std::cmp::Reverse(id), kind, cause))
        });
        let (_, std::cmp::Reverse(id), kind, cause) = begins.max()?;
        Some((id, kind, cause))
    }

    /// Grown up, kind, keeping none yet, and with bread to spare at home.
    fn could_begin(&self, world: &World, id: usize) -> bool {
        let rule = &rules().begins;
        let home = self.lives[id].household;
        world.people[id].age(self.day / DAYS_PER_MONTH) >= 16
            && self.lives[id].traits[KINDNESS] >= rule.kindness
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

    fn begin_custom(&mut self, world: &World, who: usize, kind: CustomKind, cause: usize) {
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
            let what = ["pasar", "morir de"][usize::from(died)];
            format!("Vio {what} hambre a {other}")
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
        });
        self.customs.began.insert(town, self.day);
        self.customs.totals.begun[kind as usize] += 1;
    }
}
