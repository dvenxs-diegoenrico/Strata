//! What weighed on somebody when they broke, for the line beside a crisis.
use super::about::about;
use super::rules::rules;
use super::view::sight;
use super::*;

impl Campaign {
    /// What weighed on someone when a crisis of theirs broke them, beside what caused it: the
    /// heaviest of what had befallen them within the year, no more than two and each a different
    /// feeling, or else what hurts them
    /// the most while it has just happened. `None` when there is nothing to add.
    pub fn weighed_lately(&self, world: &World, person: usize, crisis: usize) -> Option<String> {
        self.crisis_told(crisis)?;
        let told = self.event(crisis)?;
        let mind = self.mind(person).filter(|_| told.actors[0] == person)?;
        let within = |event: usize, day: u32| event < crisis && day + DAYS_PER_YEAR > told.day;
        let mut recent: Vec<Memory> = mind
            .memories
            .iter()
            .filter(|memory| memory.is_burden())
            .filter_map(|memory| {
                if within(memory.latest.event, memory.latest.day) {
                    return Some(memory.clone());
                }
                // It has come back since: what it was then, unless its words were lost with its tone.
                // Those of a kind with tones are, but for an adult's sentence: its tone has none.
                let first = self.event(memory.event)?;
                let kept = about(memory.kind).is_some_and(|about| about.tones.is_empty())
                    || self.is_adult_sentence(first);
                (kept && within(memory.event, memory.day)).then(|| {
                    let mut then = memory.clone();
                    // Not the words of what came later.
                    then.latest.tone = 0;
                    (then.latest.event, then.latest.role) = (memory.event, memory.role);
                    then.latest.blame = memory.blame;
                    then
                })
            })
            .collect();
        recent.sort_by_key(|memory| std::cmp::Reverse(memory.weight));
        let (sight, words) = (sight(), sight().lines(world.alive(person)));
        let mut weighs: Vec<String> = Vec::new();
        let mut felt: Vec<Feeling> = Vec::new();
        // What is said to have caused it is not said again.
        let cause = told.cause.and_then(|cause| self.known(person, cause));
        for memory in &recent {
            let what = &sight.weighs[memory.feeling as usize];
            let line = format!("{what} {}", self.about(world, person, memory, true));
            let line = line.trim_end().to_owned();
            if cause != Some(memory.latest.event) && !felt.contains(&memory.feeling) {
                felt.push(memory.feeling);
                weighs.push(line);
            }
        }
        // A day of remembrance, or of a table, may not be remembered and still have been too much.
        let day = mind.stirred;
        let day = day.filter(|day| !felt.contains(&day.feeling) && cause != Some(day.event));
        weighs.extend(day.and_then(|day| day.weighed(person, &self.events[day.event], told)));
        if recent.is_empty() && weighs.is_empty() && self.day < told.day + DAYS_PER_MONTH {
            let burdens = rules().stress.burdens.iter().rev();
            // Not what they feel for something that came later, nor what is behind the crisis itself.
            let said = |feeling: Feeling| {
                let mut of = mind.memories.iter().filter(|m| m.feeling == feeling);
                let cause = |event: usize| Some(event) == told.cause;
                of.any(|m| m.latest.event > crisis || cause(m.event) || cause(m.latest.event))
            };
            let burdens = burdens.filter(|&&feeling| !said(feeling));
            let most = burdens.max_by_key(|&&feeling| mind.feelings[feeling as usize]);
            let most = most.filter(|&&feeling| mind.feelings[feeling as usize] >= sight.feel_from);
            weighs.extend(most.map(|&feeling| sight.weighs[feeling as usize].clone()));
        }
        let mut weighs = weighs.into_iter();
        let first = weighs.next()?;
        let both = match weighs.next() {
            Some(other) => words.and.replace("{uno}", &first).replace("{otro}", &other),
            None => first,
        };
        Some(words.lately.replace("{texto}", &both))
    }
}
