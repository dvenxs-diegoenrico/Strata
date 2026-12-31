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
    /// Whom they work for, and the weeks still owed.
    pub owed: Option<(usize, u32)>,
    /// Family and town standing the sentences took.
    pub standing: [i8; 2],
    /// The sentence the weeks are for, and the town it was given in.
    work: (usize, usize),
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
            record.owed = Some((case.owner, weeks));
            record.work = (case.event, case.town);
        }
    }

    /// The weeks of work someone still owes. Nothing once either of the two is gone from the town.
    pub(in super::super) fn weeks_of_work(&self, world: &World, person: usize) -> u32 {
        let Some(record) = self.record_of(person) else {
            return 0;
        };
        let here = |id: usize| {
            let person = &world.people[id];
            person.died.is_none() && person.town == record.work.1
        };
        match record.owed {
            Some((owner, weeks)) if here(person) && here(owner) => weeks,
            _ => 0,
        }
    }

    /// One week of the work they owe: the owner thinks better of them, and the last one is told.
    pub(in super::super) fn work_off(&mut self, world: &World, person: usize) {
        let Some(record) = self.minors.records.get_mut(&person) else {
            return;
        };
        let Some((owner, weeks)) = record.owed else {
            return;
        };
        record.owed = (weeks > 1).then(|| (owner, weeks - 1));
        let (sentence, town) = record.work;
        self.minors.totals.work_weeks += 1;
        self.move_opinion(owner, person, minors().half.opinion_per_week);
        if weeks <= 1 {
            let name = |id: usize| world.people[id].name(id);
            let text = format!(
                "{} terminó las semanas de trabajo que debía a {}.",
                name(person),
                name(owner)
            );
            let actors = [person, owner];
            self.event_add(
                EventKind::Justice,
                Some(town),
                &actors,
                Some(sentence),
                text,
            );
        }
    }

    /// The end of a day: what the dead had goes, debts end with whoever left, and whoever is of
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
            } else if self.weeks_of_work(world, id) == 0 {
                let record = self.minors.records.get_mut(&id).expect("its own key");
                record.owed = None;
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
        for (&person, record) in &self.minors.records {
            out.extend([person as u32, record.cases.len() as u32]);
            out.extend(record.cases.iter().map(|&case| case as u32));
            let (owner, weeks) = record.owed.unwrap_or((usize::MAX, 0));
            out.extend([owner as u32, weeks]);
            out.extend(record.standing.map(|taken| i32::from(taken) as u32));
            out.extend([record.work.0 as u32, record.work.1 as u32]);
        }
        for (&event, &sentence) in &self.minors.sentences {
            let (kind, amount) = match sentence {
                Sentence::Warning => (0, 0),
                Sentence::Half { fine } => (1, fine as u32),
                Sentence::Work { weeks } => (2, weeks),
                Sentence::Full { fine } => (3, fine as u32),
            };
            out.extend([event as u32, kind, amount]);
        }
        out
    }
}
