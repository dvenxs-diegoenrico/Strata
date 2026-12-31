//! Appraisal: at the end of a day each person judges the events that reached them (`reach.rs`),
//! by who they were in them, how used to it they are, and whom they hold answerable. The judgement,
//! and not the event, says what they feel. Every weight is in the data (`rules/appraisals.rs`).
use super::character::{Lesson, Turn};
use super::reach::{Neighbourhood, Reached, Role};
use super::rules::{rules, Blow, Candidate, Entry, Tuning};
use super::ties::Tie;
use super::*;

/// What one person made of one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Appraised {
    pub person: usize,
    pub event: usize,
    pub feeling: Feeling,
    pub amount: u8,
    pub blame: Blame,
    /// What it weighs as a memory.
    pub weight: u8,
    /// What whoever is blamed was to them, when that makes it a betrayal.
    pub dear: Option<Tie>,
    /// Which of its kind it is, when it is remembered apart (`Memory::apart`).
    pub apart: u8,
    /// The weight from which it is remembered for life, if it can be.
    pub for_life: Option<u8>,
}

impl Campaign {
    /// Says whether an event is good (1) or bad (-1) news for its subject, for the kinds that can
    /// be both. Nothing with the layer off.
    pub(in super::super) fn psyche_tone(&mut self, event: usize, tone: i8) {
        if self.psyche.on {
            self.psyche.tones.insert(event, tone);
            #[cfg(test)]
            self.psyche.given.push((event, tone));
        }
    }

    /// The event of this kind and tone that waits to be judged today and names somebody last.
    pub(in super::super) fn psyche_waits(
        &self,
        kind: EventKind,
        tone: i8,
        person: usize,
    ) -> Option<usize> {
        let mut told = self.psyche.tones.iter();
        let found = told.find(|&(&event, &given)| {
            let event = &self.events[event];
            given == tone && event.kind == kind && event.actors.last() == Some(&person)
        });
        found.map(|(&event, _)| event)
    }

    /// An event is no news after all: better news of the same thing came the same day.
    pub(in super::super) fn psyche_hush(&mut self, event: usize) {
        self.psyche.tones.remove(&event);
        #[cfg(test)]
        self.psyche.given.retain(|&(told, _)| told != event);
    }

    /// Says whom an event befell when it names nobody. Nothing with the layer off.
    pub(in super::super) fn psyche_befell(&mut self, event: usize, people: Vec<usize>) {
        self.psyche_between(event, people, Vec::new());
    }

    /// Says whom an event befell and who else was in it, whatever the order it names them in.
    pub(in super::super) fn psyche_between(
        &mut self,
        event: usize,
        people: Vec<usize>,
        others: Vec<usize>,
    ) {
        if self.psyche.on {
            self.psyche.unnamed.insert(event, (people, others));
        }
    }

    /// Tells that somebody begins a house of their own, which only this layer has a use for.
    pub(in super::super) fn psyche_own_home(
        &mut self,
        town: usize,
        heads: &[usize],
        name: &str,
    ) -> Option<usize> {
        let text = (self.psyche.on).then(|| rules().own_home.replace("{nombre}", name))?;
        let text = text.replace("{pueblo}", TOWN_NAMES[town]);
        Some(self.event_add(EventKind::Holding, Some(town), heads, None, text))
    }

    #[cfg(test)]
    pub(in super::super) fn psyche_unnamed(&self, event: usize) -> &[usize] {
        self.psyche
            .unnamed
            .get(&event)
            .map_or(&[], |(people, _)| people)
    }

    /// Whether everything that has happened is judged.
    #[cfg(test)]
    pub(in super::super) fn psyche_judged(&self) -> bool {
        !self.psyche.late && self.psyche.seen == self.events.len()
    }

    /// The day is over. While the followed life still has something to answer it is judged after
    /// that, so an answer is felt on the day it is given, like what a resident does at once. On the
    /// last evening of a game nobody can answer any more, and nothing waits.
    pub(in super::super) fn psyche_evening(&mut self, world: &World) {
        let over = self.day >= self.end_day() || world.living.is_empty();
        self.psyche.late = !over && self.followed.is_some_and(|id| self.has_card(world, id));
        if !self.psyche.late {
            self.psyche_day(world);
        }
    }

    /// The followed life has answered: with nothing more to answer, the day is judged.
    pub(in super::super) fn psyche_answered(&mut self, world: &World) {
        if self.psyche.late {
            self.psyche_evening(world);
        }
    }

    /// The next day begins: a day that waited for an answer nobody gave is judged without it.
    pub(in super::super) fn psyche_dawn(&mut self, world: &World) {
        if self.psyche.late {
            self.psyche_day(world);
        }
    }

    /// The end of the day: everyone judges what has happened since the last one.
    pub(in super::super) fn psyche_day(&mut self, world: &World) {
        self.psyche.late = false;
        if !self.psyche.on {
            return;
        }
        let today = self.psyche.seen..self.events.len();
        let around = self.neighbourhood(world, today.clone());
        let mut turns = Vec::new();
        for event in today {
            for part in self.parts_of_custom(world, event) {
                self.turn_to_part(event, part);
                self.hear(world, event, &around, &mut turns);
            }
            if self.events[event].kind == EventKind::Custom {
                continue;
            }
            self.hear(world, event, &around, &mut turns);
            if self.turn_to_who_hears(event) {
                self.hear(world, event, &around, &mut turns);
            }
        }
        self.psyche.tones.clear();
        self.psyche.unnamed.clear();
        self.psyche.before.clear();
        self.psyche.opined.clear();
        self.psyche.rulers.clear();
        self.psyche.days.clear();
        for turn in turns {
            self.tell_turn(world, &turn);
        }
        // What has just been told is nobody's news: it has no entry in the data.
        self.psyche.seen = self.events.len();
        self.fade_memories(&around.turn);
    }

    /// Everyone an event reaches judges it.
    fn hear(&mut self, world: &World, event: usize, around: &Neighbourhood, turns: &mut Vec<Turn>) {
        let Some(entry) = self.entry(event) else {
            return;
        };
        for reached in self.reached(world, entry, event, around) {
            let Some(effect) = &entry.reach[reached.role as usize] else {
                continue;
            };
            if reached.role == Role::Town {
                self.reopen_wounds(reached.person, event);
            }
            if let Some((feeling, amount)) = effect.ease {
                self.psyche.minds[reached.person].ease(feeling, amount);
            }
            if let Some(blow) = &effect.blow {
                let amount = self.amount(entry, event, &reached, blow);
                if amount == 0 {
                    // Most of a town's news: one more of the kind, and nothing to feel.
                    self.psyche.minds[reached.person].grow_used(entry, reached.role);
                    continue;
                }
                let judgement = self.judge_news(world, entry, event, &reached, blow, amount);
                self.live_through(world, entry, reached.role, &judgement, turns);
                self.note_day(reached.role, &judgement);
            }
        }
    }

    /// Everything a judgement leaves in whoever made it, and the marked changes it ends in.
    fn live_through(
        &mut self,
        world: &World,
        entry: &Entry,
        role: Role,
        judgement: &Appraised,
        turns: &mut Vec<Turn>,
    ) {
        let person = judgement.person;
        // Asked only of what is remembered: most of a town's news is not.
        let light = self.psyche.minds[person].lets_go(judgement, entry.kind);
        let month = self.day / DAYS_PER_MONTH;
        let age = || world.people[person].age(month);
        let then = if light {
            Then::default()
        } else {
            self.stood(world, person)
        };
        let before = self.psyche.minds[person].character;
        let times = self.psyche.minds[person].take(entry, role, judgement);
        self.hold_to_account(judgement, entry.thanks);
        let first = !light && self.psyche.minds[person].is_first(entry.kind, judgement);
        let left = self.remember(
            world,
            judgement,
            (role, then, first),
            (entry.is_own_news(role), times),
            age,
        );
        if entry.kind == EventKind::Death && role != Role::Subject && role != Role::Rival {
            self.begin_mourning(world, person, role, judgement);
        } else if !self.psyche.minds[person].griefs.is_empty() {
            self.console(world, person, role, (judgement.event, judgement.feeling));
        }
        let mind = &mut self.psyche.minds[person];
        if let Some((weight, again)) = left {
            let lesson = Lesson {
                kind: entry.kind,
                feeling: judgement.feeling,
                blame: judgement.blame,
                role,
                proud: mind.is_proud(),
                betrayed: judgement.dear.is_some(),
                first,
                times,
                age: age(),
                born: mind.born,
                then,
                again,
            };
            mind.bend(&lesson, weight);
        }
        if mind.character != before {
            mind.mark(person, judgement.event, turns);
        }
    }

    /// What everyone it reaches would make of an event now, by ascending id.
    #[cfg(test)]
    pub(super) fn appraise(&self, world: &World, event: usize) -> Vec<Appraised> {
        let Some(entry) = self.entry(event) else {
            return Vec::new();
        };
        let around = self.neighbourhood_asked(world, event..event + 1);
        self.reached(world, entry, event, &around)
            .iter()
            .filter_map(|reached| {
                let blow = entry.reach[reached.role as usize].as_ref()?.blow.as_ref()?;
                let amount = self.amount(entry, event, reached, blow);
                Some(self.judge_news(world, entry, event, reached, blow, amount))
            })
            .collect()
    }

    pub(super) fn entry(&self, event: usize) -> Option<&'static Entry> {
        let kind = self.events[event].kind;
        let tone = self.psyche.tones.get(&event).copied().unwrap_or(0);
        rules()
            .appraisals
            .iter()
            .find(|entry| entry.kind == kind && entry.tone == tone)
    }

    /// How hard an event lands on someone it reaches.
    fn amount(&self, entry: &Entry, event: usize, reached: &Reached, blow: &Blow) -> u8 {
        let person = reached.person;
        let tuning = &rules().appraisal;
        let bond = match (reached.role, reached.subject) {
            (Role::Partner | Role::Household | Role::Kin | Role::Friend, Some(subject)) => self
                .opinion(person, subject)
                .map_or(100, |opinion| (100 + i64::from(opinion)).clamp(0, 200)),
            _ => 100,
        };
        // Nobody is used to what stands apart from the rest of its kind.
        let apart = self.stands_apart(person, event, &blow.marks);
        let times = self.times_before(person, entry, reached.role, event) * u32::from(!apart);
        let news = i64::from(
            100_u32
                .saturating_sub(tuning.step * times)
                .max(tuning.floor),
        );
        // 50 is an ordinary temperament (`character.rs`).
        let nerves = 100 + i64::from(self.lives[person].traits[4]) - 50;
        let amount = i64::from(blow.amount) * bond * news * nerves / 1_000_000;
        amount.min(255) as u8
    }

    fn judge_news(
        &self,
        world: &World,
        entry: &Entry,
        event: usize,
        reached: &Reached,
        blow: &Blow,
        amount: u8,
    ) -> Appraised {
        let person = reached.person;
        let mind = &self.psyche.minds[person];
        let blame = self.blame(world, entry, event, reached, blow);
        let feeling = match blame {
            _ if entry.thanks => blow.feel,
            // Whoever thinks a disgrace their own doing is ashamed; of any other harm, guilty.
            Blame::Myself if blow.feel == Feeling::Shame => Feeling::Shame,
            Blame::Myself => Feeling::Guilt,
            Blame::Person(_) | Blame::Group | Blame::Ruler => Feeling::Anger,
            Blame::God if !mind.accepts_god() => Feeling::Anger,
            Blame::God | Blame::Nobody => blow.feel,
        };
        let (mut weighing, mut apart) = self.marked_weight(person, event, &blow.marks);
        if blow.apart && apart == 0 {
            apart = u8::MAX;
        }
        let dear = match blame {
            Blame::Person(other) if blow.betrays && !self.had_it_coming(person, event) => {
                self.dear(world, person, other)
            }
            _ => None,
        };
        if dear.is_some() {
            weighing = weighing.and(rules().appraisal.betrayal);
        }
        let amount = (u32::from(amount) * weighing.feel / 100).min(255);
        let weight = amount * blow.weigh / 100 * weighing.weigh / 100;
        Appraised {
            person,
            event,
            feeling,
            amount: amount as u8,
            blame,
            weight: weight.min(255) as u8,
            dear,
            apart,
            for_life: blow.for_life,
        }
    }

    /// Whom this person holds answerable: of those the event offers, the one their character
    /// leans to most, and the first listed when it leans to several.
    fn blame(
        &self,
        world: &World,
        entry: &Entry,
        event: usize,
        reached: &Reached,
        blow: &Blow,
    ) -> Blame {
        if blow.blame.is_empty() {
            return Blame::Nobody;
        }
        let steps = rules().appraisal.cause_steps;
        // The event itself, then its causes, the nearest first.
        let chain = || {
            let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
            std::iter::successors(Some(&self.events[event]), next).take(1 + steps)
        };
        let candidates = chain()
            .skip(1)
            .find_map(|cause| entry.if_cause.iter().find(|(kind, _)| *kind == cause.kind))
            .map_or(&blow.blame, |(_, candidates)| candidates);
        let person = reached.person;
        // The subject's own people do not blame them for what they suffered. Another person the
        // event names may: the robbed blame the suspect, or the thief the guards punished.
        let sufferer = reached.subject.filter(|_| reached.role != Role::Other);
        let character = &self.psyche.minds[person].character;
        let is = |disposition: Disposition| character[disposition as usize];
        let mut most: Option<(u8, Blame)> = None;
        for candidate in candidates {
            let found = match candidate {
                Candidate::Myself => Some((255 - is(Disposition::SelfEsteem), Blame::Myself)),
                // A theft names whoever did it, and an answered moment whoever chose, seen or not:
                // nobody learns a name by following causes back to one of those.
                // A choice judged for itself was made to their face, or for all to see.
                Candidate::Person => {
                    let theirs = |&actor: &usize| actor != person && Some(actor) != sufferer;
                    let mut told = chain()
                        .enumerate()
                        .filter(|(back, event)| match event.kind {
                            EventKind::Crime => false,
                            EventKind::Choice => *back == 0,
                            _ => true,
                        })
                        .map(|(_, event)| event.actors.iter().copied().filter(theirs));
                    let actor = if entry.last_answers {
                        told.find_map(Iterator::last)
                    } else {
                        told.find_map(|mut actors| actors.next())
                    };
                    actor.map(|actor| (is(Disposition::Pride), Blame::Person(actor)))
                }
                Candidate::Group => Some((255 - is(Disposition::Belonging), Blame::Group)),
                Candidate::Ruler => self
                    .ruled_at(world, person, event)
                    .filter(|&ruler| ruler != person && world.people[ruler].died.is_none())
                    .map(|_| (255 - is(Disposition::Trust), Blame::Ruler)),
                Candidate::God => Some((is(Disposition::Devotion), Blame::God)),
                Candidate::Nobody => Some((is(Disposition::Resilience), Blame::Nobody)),
            };
            if let Some(found) = found {
                if most.is_none_or(|(lean, _)| found.0 > lean) {
                    most = Some(found);
                }
            }
        }
        most.map_or(Blame::Nobody, |(_, blame)| blame)
    }

    /// Who answers for an event as the ruler of its town: today's, but a death is held against
    /// whoever ruled when it came, not that evening.
    pub(super) fn ruled_at(&self, world: &World, person: usize, event: usize) -> Option<usize> {
        let town = self.events[event].town.unwrap_or(world.people[person].town);
        match self.events[event].kind {
            EventKind::Death => self.psyche.rulers.get(&event).copied(),
            _ => self.seat(town).map(|seat| seat.ruler),
        }
    }
}

impl Mind {
    /// Whether they take what God sends as God's will.
    fn accepts_god(&self) -> bool {
        self.character[Disposition::Devotion as usize]
            >= self.character[Disposition::Doubt as usize]
    }

    /// A judgement sinks in: the feeling, the habit, and the faith it touches. Says how many of the
    /// kind they have lived in that role, this one included.
    fn take(&mut self, entry: &Entry, role: Role, judgement: &Appraised) -> u8 {
        let times = self.grow_used(entry, role);
        let felt = &mut self.feelings[judgement.feeling as usize];
        *felt = felt.saturating_add(judgement.amount);
        // Faith answers to what befalls a person and their own, and not to news too small to feel.
        if judgement.blame == Blame::God && judgement.amount > 0 && role.is_close() {
            self.touch_faith(entry.thanks, &rules().appraisal);
        }
        times
    }

    /// What laying something at God's door moves at once, remembered or not.
    pub(super) fn touch_faith(&mut self, thanks: bool, tuning: &Tuning) {
        let (moved, by) = if thanks || self.accepts_god() {
            (Disposition::Devotion, tuning.god_accepted)
        } else {
            (Disposition::Doubt, tuning.god_doubted)
        };
        let level = &mut self.character[moved as usize];
        *level = level.saturating_add(by);
    }
}
