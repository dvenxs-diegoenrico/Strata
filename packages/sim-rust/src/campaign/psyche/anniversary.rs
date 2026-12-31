//! What a day of remembrance stirs (`remembrance.rs`), in each as what that day is to them: whom it
//! mourns, whom it is glad for, who hears of it for the first time. It is felt and never remembered:
//! what they carry is the calamity itself. A page still says which day it was, for as long as
//! something of it is left. What is felt of a table (`table.rs`) and not remembered is kept here too.
use super::about::about;
use super::appraise::Appraised;
use super::rules::rules;
use super::view::sight;
use super::*;

/// How a day went, as its event is told (`Psyche::tones`).
const KEPT: i8 = -1;
const HEARD: i8 = -2;
const FORGOTTEN: i8 = -3;
const FEAST: i8 = 1;

/// Of a day judged this evening: what it was for, how many times the town had kept it, and who hears
/// of it for the first time.
#[derive(Clone, Debug)]
pub(super) struct Remembered {
    pub kind: Calamity,
    pub year: u32,
    pub before: u32,
    pub hears: Vec<usize>,
}

/// The last of these days, or of those of a table, that stirred somebody and left no memory: words for
/// a page, which no rule reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Stirred {
    pub event: usize,
    pub day: u32,
    pub feeling: Feeling,
    pub amount: u8,
    pub role: Role,
    pub tone: i8,
    pub kind: Calamity,
    pub year: u32,
}

impl Campaign {
    /// Says what the day a town has just kept is to each of those in it. Call it before anybody lets
    /// go of what they hold. Whoever only knows it from being told feels nothing: it is not theirs.
    /// Nothing with the layer off.
    pub(in super::super) fn psyche_keeps(&mut self, world: &World, event: usize, kept: &Keeping) {
        if !self.psyche.on {
            return;
        }
        let of = kept.day.event;
        let lived = |id: usize| {
            let mut holds = self.holds_of(id);
            holds.find(|held| held.event == of && held.lived).copied()
        };
        let in_it = kept.parts.iter().copied();
        let (mut people, mut others, mut hears) = (Vec::new(), Vec::new(), Vec::new());
        let tone = if kept.ends {
            let left = world.residents(kept.day.town);
            people.extend(left.filter(|&id| lived(id).is_some()));
            FORGOTTEN
        } else if kept.day.feast {
            let lost = |id: usize| lived(id).is_some_and(|held| held.loss);
            (people, others) = in_it.map(|(id, _)| id).partition(|&id| lost(id));
            FEAST
        } else {
            for (id, part) in in_it {
                match part {
                    DayPart::Mourns => people.push(id),
                    DayPart::Hears => hears.push(id),
                    DayPart::Attends if lived(id).is_some() => others.push(id),
                    DayPart::Attends => {}
                }
            }
            KEPT
        };
        self.psyche_between(event, people, others);
        self.psyche_tone(event, tone);
        let remembered = Remembered {
            kind: kept.day.kind,
            year: kept.day.year(),
            before: kept.day.times.saturating_sub(1),
            hears,
        };
        self.psyche.days.insert(event, remembered);
    }

    /// The same day once more, as it is to those who hear of it for the first time; nothing for any
    /// other event. Says whether there are any.
    pub(super) fn turn_to_who_hears(&mut self, event: usize) -> bool {
        let day = self.psyche.days.get_mut(&event);
        let hears = day.map(|day| std::mem::take(&mut day.hears));
        let Some(hears) = hears.filter(|hears| !hears.is_empty()) else {
            return false;
        };
        self.psyche_tone(event, HEARD);
        self.psyche.unnamed.insert(event, (hears, Vec::new()));
        true
    }

    /// Keeps which day it was that stirred this, unless they remember it, and then the memory says so,
    /// or there is more left of another. While something is left of a day of remembrance no table takes
    /// its place, however much that was, and it takes the place of any.
    pub(super) fn note_day(&mut self, role: Role, judgement: &Appraised) {
        let event = judgement.event;
        let Some(of) = self.psyche.days.get(&event) else {
            return;
        };
        let now = Stirred {
            event,
            day: self.day,
            feeling: judgement.feeling,
            amount: judgement.amount,
            role,
            tone: self.psyche.tones.get(&event).copied().unwrap_or(0),
            kind: of.kind,
            year: of.year,
        };
        let mind = &mut self.psyche.minds[judgement.person];
        if mind.memories.iter().any(|of| of.latest.event == event) {
            return;
        }
        let rank = |day: &Stirred| {
            let left = day.left(self.day);
            let kept = self.events[day.event].kind == EventKind::Remembrance;
            (kept && left > 0, left)
        };
        if mind
            .stirred
            .is_none_or(|before| rank(&before) <= rank(&now))
        {
            mind.stirred = Some(now);
        }
    }

    /// The day behind what somebody feels, and its words: when more of it is left than of the memory
    /// that would be. Whoever is in a long mourning grieves for whom they lost, that day like any.
    pub(super) fn day_behind(
        &self,
        person: usize,
        feeling: Feeling,
        memory: Option<&Memory>,
        until: u32,
    ) -> Option<(String, usize)> {
        let mind = &self.psyche.minds[person];
        let stirred = mind.stirred.filter(|day| day.feeling == feeling)?;
        let mourns = || mind.griefs.iter().any(|grief| grief.is_long());
        if feeling == Feeling::Grief && mourns() {
            return None;
        }
        let left = stirred.left(until);
        let more = memory.is_none_or(|memory| left > memory.left(until));
        let words = || stirred.words(person, &self.events[stirred.event]);
        (left > 0 && more).then(|| (words(), stirred.event))
    }
}

impl Stirred {
    /// How much of it is left, in sevenths.
    pub(super) fn left(&self, day: u32) -> i64 {
        left(self.feeling, self.amount.into(), self.day, day)
    }

    /// The words for it, as a memory of its event would have them.
    pub(super) fn words(&self, person: usize, of: &Event) -> String {
        let toned = about(of.kind).and_then(|about| about.tones.get(&self.tone));
        let own = of.actors.contains(&person);
        let words = toned.map_or("", |toned| match (self.role, &toned.wronged) {
            (Role::Subject, _) => &toned.own,
            (_, Some(beside)) if own => beside,
            _ => &toned.other,
        });
        let words = words.replace("{calamidad}", &self.kind.title(self.year));
        words.replace("{de_calamidad}", &self.kind.of_title(self.year))
    }

    /// The words for what it weighed on somebody who broke that day, if it was something: it came
    /// before, it hurts, it was as much as what is remembered, and some of it was left.
    pub(super) fn weighed(&self, person: usize, of: &Event, crisis: &Event) -> Option<String> {
        let hurts = rules().stress.burdens.contains(&self.feeling);
        let enough = hurts && self.amount >= rules().memory.keep_from;
        let there = self.event < crisis.id && self.left(crisis.day) > 0;
        let what = &sight().weighs[self.feeling as usize];
        (enough && there).then(|| format!("{what} {}", self.words(person, of)))
    }
}

/// What is left on a day of what was felt on another, in sevenths: under 0 when it has long gone.
pub(super) fn left(feeling: Feeling, amount: u32, since: u32, day: u32) -> i64 {
    let fade = i64::from(rules().stress.fade[feeling as usize]);
    i64::from(amount * DAYS_PER_WEEK) - fade * (i64::from(day) - i64::from(since))
}
