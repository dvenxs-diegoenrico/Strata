//! What a town keeps of the young it judged: the cases, the weeks of work still owed and the
//! standing they cost. All of it goes the day they answer for themselves.
use super::rules::minors;
use super::sentence::{Case, Sentence};
use super::*;

/// What the law holds of somebody young.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Record {
    /// The event of each sentence, oldest first.
    pub cases: Vec<usize>,
    /// Whom they work for, and the weeks still to begin.
    pub owed: Option<(usize, u32)>,
    /// Family and town standing the sentences took.
    pub standing: [i8; 2],
    /// The sentence the weeks are for, and the town it was given in.
    work: (usize, usize),
    /// The week of work they are living.
    week: Option<Week>,
}

/// A week worked for an owner. It keeps its own debt: another sentence can come in the middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Week {
    owner: usize,
    sentence: usize,
    town: usize,
    /// Nothing is owed after it.
    last: bool,
}

impl Campaign {
    /// What the law holds of someone; `None` without a case, and once they answer for themselves.
    pub fn record_of(&self, person: usize) -> Option<&Record> {
        self.minors.records.get(&person)
    }

    /// How somebody was judged as young, by the event of the sentence. It outlives the record:
    /// whoever tells an old case still knows it was not an adult's.
    pub fn young_sentence(&self, event: usize) -> Option<Sentence> {
        self.minors.sentences.get(&event).copied()
    }

    /// Why a child took something, by the event of the theft.
    pub fn young_theft_reason(&self, event: usize) -> Option<Reason> {
        self.minors.thefts.get(&event).copied()
    }

    /// The thefts of children, by their events, oldest first.
    pub fn young_thefts(&self) -> impl Iterator<Item = (usize, Reason)> + '_ {
        (self.minors.thefts.iter()).map(|(&event, &reason)| (event, reason))
    }

    /// Whether an event is of the case of somebody young: the theft, the sentence and what comes
    /// of it. It belongs to the lives in it, and it is no news of the island.
    pub fn is_young_case(&self, event: &Event) -> bool {
        let judged = |id: usize| self.minors.sentences.contains_key(&id);
        self.minors.thefts.contains_key(&event.id)
            || judged(event.id)
            || event.kind == EventKind::Justice && event.cause.is_some_and(judged)
    }

    /// Whether an event is a sentence, and not what comes of one: work done, a clean start.
    pub fn is_sentence(&self, event: &Event) -> bool {
        let follows = |cause: usize| self.events[cause].kind == EventKind::Justice;
        event.kind == EventKind::Justice && !event.cause.is_some_and(follows)
    }

    /// Whether an event is a sentence of somebody who answered for themselves.
    pub fn is_adult_sentence(&self, event: &Event) -> bool {
        self.is_sentence(event) && self.young_sentence(event.id).is_none()
    }

    /// Keeps a sentence of somebody young. There is one debt at a time: new weeks of work take the
    /// place of the old ones, which `sentence_for` counted.
    pub(in super::super) fn keep_case(&mut self, case: Case) {
        let totals = &mut self.minors.totals;
        match case.sentence {
            Sentence::Full { .. } => return,
            Sentence::Warning => totals.warnings += 1,
            Sentence::Half { .. } => totals.halves += 1,
            Sentence::Work { .. } => {}
        }
        self.minors.sentences.insert(case.event, case.sentence);
        let record = self.minors.records.entry(case.thief).or_default();
        record.cases.push(case.event);
        for (taken, cost) in record.standing.iter_mut().zip(case.cost) {
            *taken = taken.saturating_add(cost);
        }
        if let Sentence::Work { weeks } = case.sentence {
            // More weeks for whom they work for already: this one is not the last.
            if let Some(week) = record.week.as_mut().filter(|w| w.owner == case.owner) {
                week.last = false;
            }
            record.owed = Some((case.owner, weeks));
            record.work = (case.event, case.town);
        }
    }

    /// Whether the work of somebody young for an owner still stands: not once they answer for
    /// themselves, nor when either is gone from the town of the sentence or both share a home.
    fn work_stands(&self, world: &World, person: usize, owner: usize, town: usize) -> bool {
        let here = |id: usize| {
            let person = &world.people[id];
            person.died.is_none() && person.town == town
        };
        let age = world.people[person].age(self.day / DAYS_PER_MONTH);
        here(person)
            && here(owner)
            && age < self.full_age(town)
            && self.lives[person].household != self.lives[owner].household
    }

    /// Whom someone owes weeks of work not begun yet, and how many.
    pub(super) fn work_owed(&self, world: &World, person: usize) -> Option<(usize, u32)> {
        let record = self.record_of(person)?;
        let town = record.work.1;
        (record.owed).filter(|&(owner, _)| self.work_stands(world, person, owner, town))
    }

    /// The weeks of work someone has still to begin.
    pub(in super::super) fn weeks_of_work(&self, world: &World, person: usize) -> u32 {
        self.work_owed(world, person).map_or(0, |(_, weeks)| weeks)
    }

    /// Whom somebody young is working for this week, from the day of their weekly turn to the next
    /// one, because of a theft.
    pub fn works_for(&self, person: usize) -> Option<usize> {
        Some(self.record_of(person)?.week?.owner)
    }

    /// They begin one of the weeks they owe: the owner thinks better of them.
    pub(in super::super) fn begin_owed_week(&mut self, person: usize) {
        let Some(record) = self.minors.records.get_mut(&person) else {
            return;
        };
        let Some((owner, weeks)) = record.owed else {
            return;
        };
        record.owed = (weeks > 1).then(|| (owner, weeks - 1));
        let (sentence, town) = record.work;
        record.week = Some(Week {
            owner,
            sentence,
            town,
            last: weeks <= 1,
        });
        self.minors.totals.work_weeks += 1;
        self.move_opinion(owner, person, minors().half.opinion_per_week);
    }

    /// Their weekly turn has come again: the week they were working is over, and if it was the last
    /// one it is told.
    pub(in super::super) fn end_owed_week(&mut self, world: &World, person: usize) {
        let record = self.minors.records.get_mut(&person);
        let Some(week) = record.and_then(|record| record.week.take()) else {
            return;
        };
        if !week.last || !self.work_stands(world, person, week.owner, week.town) {
            return;
        }
        let name = |id: usize| world.people[id].name(id);
        let text = format!(
            "{} terminó las semanas de trabajo que debía a {}.",
            name(person),
            name(week.owner)
        );
        let actors = [person, week.owner];
        let (town, cause) = (Some(week.town), Some(week.sentence));
        self.event_add(EventKind::Justice, town, &actors, cause, text);
    }

    /// An order for a week that goes to work: it is told that it was not done, and why.
    pub(in super::super) fn order_lost(
        &mut self,
        world: &World,
        person: usize,
        order: Pending,
    ) -> Option<String> {
        let owner = self.works_for(person)?;
        let one = &world.people[person];
        let text = format!(
            "{} no pudo hacer «{}»: esta semana trabaja para {}, como mandó la guardia.",
            one.name(person),
            order.activity.name(),
            world.people[owner].name(owner)
        );
        let (kind, town) = (EventKind::Decision, Some(one.town));
        self.event_add(kind, town, &[person], Some(order.event), text.clone());
        Some(text)
    }

    /// The end of a day: what the dead had goes, debts that no longer stand end, and whoever is of
    /// age starts clean.
    pub(in super::super) fn close_records(&mut self, world: &World) {
        let month = self.day / DAYS_PER_MONTH;
        let people: Vec<usize> = self.minors.records.keys().copied().collect();
        for id in people {
            let person = &world.people[id];
            if person.died.is_some() {
                self.minors.records.remove(&id);
            } else if person.age(month) >= self.full_age(person.town) {
                self.clean_start(world, id);
            } else {
                let owed = self.work_owed(world, id);
                let week = self.minors.records[&id].week;
                let week = week.filter(|w| self.work_stands(world, id, w.owner, w.town));
                let record = self.minors.records.get_mut(&id).expect("its own key");
                (record.owed, record.week) = (owed, week);
            }
        }
    }

    /// The town forgets what somebody did when they were young: their cases, what they owed and
    /// the standing it cost. What people think of them and what anybody remembers stays.
    pub fn clean_start(&mut self, world: &World, person: usize) {
        let Some(record) = self.minors.records.remove(&person) else {
            return;
        };
        self.shift_standing(person, record.standing.map(i8::saturating_neg));
        let one = &world.people[person];
        let text = format!(
            "{} llega a la edad de responder por sí y {} olvida lo que hizo de {}.",
            one.name(person),
            TOWN_NAMES[one.town],
            if one.female { "niña" } else { "niño" }
        );
        let last = record.cases.last().copied();
        self.event_add(EventKind::Justice, Some(one.town), &[person], last, text);
    }

    /// What the law holds of the young, for the digest of a save: nothing without the layer.
    pub(crate) fn what_is_on_record(&self) -> Vec<u32> {
        let mut out = Vec::new();
        if !self.minors.on {
            return out;
        }
        out.push(self.minors.records.len() as u32);
        for (&person, record) in &self.minors.records {
            out.extend([person as u32, record.cases.len() as u32]);
            out.extend(record.cases.iter().map(|&case| case as u32));
            // What may be missing says first whether it is there: no two records give the same list.
            out.push(u32::from(record.owed.is_some()));
            out.extend(record.owed.iter().flat_map(|&(o, weeks)| [o as u32, weeks]));
            out.extend(record.standing.map(|taken| i32::from(taken) as u32));
            out.extend([record.work.0 as u32, record.work.1 as u32]);
            out.push(u32::from(record.week.is_some()));
            if let Some(week) = record.week {
                out.extend([week.owner, week.sentence, week.town].map(|part| part as u32));
                out.push(u32::from(week.last));
            }
        }
        out.push(self.minors.sentences.len() as u32);
        for (&event, &sentence) in &self.minors.sentences {
            let (kind, amount) = match sentence {
                Sentence::Warning => (0, 0),
                Sentence::Half { fine } => (1, fine as u32),
                Sentence::Work { weeks } => (2, weeks),
                Sentence::Full { fine } => (3, fine as u32),
            };
            out.extend([event as u32, kind, amount]);
        }
        for (&event, &reason) in &self.minors.thefts {
            let who = reason.whose().map_or(0, |id| id as u32 + 1);
            out.extend([event as u32, reason.place() as u32, who]);
        }
        out
    }
}
