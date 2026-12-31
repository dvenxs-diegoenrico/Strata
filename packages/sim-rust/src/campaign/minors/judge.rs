//! Who judges the young, how hard, and what the town says of a sentence harder than others.
use super::rules::minors;
use super::*;
use std::cmp::Reverse;

/// How a case was judged.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Judgement {
    pub sentence: Sentence,
    /// `None`: nobody could, and each age was given what the law says.
    pub judge: Option<usize>,
    pub weighing: Weighing,
    /// The event of the sentence.
    pub event: usize,
    /// Somebody else was given less for the same.
    pub unjust: bool,
}

impl Judgement {
    /// Every field of it for the digest, taken apart whole.
    pub(super) fn write(&self, out: &mut Vec<u32>) {
        let Self {
            sentence,
            judge,
            weighing: Weighing { parts },
            event,
            unjust,
        } = self;
        out.extend(sentence.written());
        out.push(judge.map_or(0, |id| id as u32 + 1));
        out.extend([*event as u32, u32::from(*unjust), parts.len() as u32]);
        for &(what, points) in parts {
            out.extend([what as u32, points as u32]);
        }
    }
}

/// What makes two cases alike, and how hard this one's sentence was.
struct Alike {
    /// Under twelve or not, for need or not, the first time or not.
    kind: [bool; 3],
    hardness: u8,
}

/// Who was given less than somebody else, and how little.
struct Milder {
    child: usize,
    hardness: u8,
}

impl Campaign {
    /// Who judges what this child did to this owner: the highest of the town's judges, or else
    /// whoever rules; never anybody it touches. `None` when nobody is left. The town is that of the
    /// case, wherever they live now.
    pub fn judge_for(&self, world: &World, town: usize, parties: [usize; 2]) -> Option<usize> {
        let fits = |id: usize| {
            self.is_grown(world, id)
                && parties
                    .iter()
                    .all(|&party| !self.is_close(world, id, party))
        };
        let track = careers::track_index("judge");
        let ladder = track.map_or(Vec::new(), |track| self.group(world, town, track as u8));
        let judge = (ladder.into_iter())
            .filter(|&(id, job)| job.rank >= minors().judge.from_rank && fits(id))
            .max_by_key(|&(id, job)| (job.rank, Reverse(id)))
            .map(|(id, _)| id);
        let ruler = || self.seat(town).map(|seat| seat.ruler);
        judge.or_else(|| ruler().filter(|&id| fits(id)))
    }

    /// Whether they live and are old enough to answer for others.
    fn is_grown(&self, world: &World, person: usize) -> bool {
        let one = &world.people[person];
        one.died.is_none() && one.age(self.day / DAYS_PER_MONTH) >= justice::adult_age()
    }

    /// Whether they are the same person, live together, are a couple or are family.
    fn is_close(&self, world: &World, one: usize, other: usize) -> bool {
        one == other
            || self.lives[one].household == self.lives[other].household
            || world.people[one].partner == Some(other)
            || refuge::kinship(world, one, other) != refuge::Bond::None
    }

    /// Judges a child's theft: the sentence is told and carried out, and it goes on record. Gives
    /// back its event. Whoever answers as an adult is given what adults are.
    pub(in super::super) fn judge_case(&mut self, world: &World, hearing: Hearing) -> usize {
        let theft = hearing.theft;
        let file = &self.minors.files[&theft];
        let (child, owner, town, took) = (file.child, file.owner, file.town, file.took);
        let cause = file.steps.last().map_or(theft, |&(event, _)| event);
        let age = world.people[child].age(self.day / DAYS_PER_MONTH);
        let judge = (age < self.full_age(town))
            .then(|| self.judge_for(world, town, [child, owner]))
            .flatten();
        let weighing = judge.map(|judge| self.weigh_case(world, judge, &hearing));
        let sentence = match &weighing {
            Some(weighing) => self.sentence_weighed(world, theft, weighing.total()),
            None => self.sentence_for(world, child, town, took),
        };
        let weighing = weighing.unwrap_or_default();
        let text = self.judged_text(world, theft, judge, sentence, &weighing);
        let cost = self.carry_out(child, town, sentence);
        let actors = [child, owner];
        let event = self.add_step(theft, Step::Judged, &actors, cause, text);
        if let Some(tone) = sentence.tone() {
            self.psyche_tone(event, tone);
        }
        self.keep_case(Case {
            thief: child,
            owner,
            town,
            sentence,
            cost,
            event,
        });
        let file = self.minors.files.get_mut(&theft).expect("read above");
        file.judged = Some(Judgement {
            sentence,
            judge,
            weighing,
            event,
            unjust: false,
        });
        if let Some(judge) = judge.filter(|_| sentence == Sentence::Pardon) {
            self.think(child, judge, event, minors().judge.pardoned_opinion);
        }
        self.compare_with_others(world, theft);
        event
    }

    /// What a person thinks of another moves because of an event, which is its whole reason.
    fn think(&mut self, person: usize, peer: usize, event: usize, change: i8) {
        self.move_opinion(person, peer, change);
        self.psyche_opined(person, peer, event, change);
    }

    /// What a judged case can be compared by; `None` for what no other sentence is harder than.
    fn alike(&self, world: &World, file: &CaseFile) -> Option<Alike> {
        let judged = file.judged.as_ref()?;
        let hardness = judged.sentence.hardness()?;
        let day = self.events[judged.event].day;
        // Their age that day: `Person::age` stops the clock of whoever has died since.
        let born = world.people[file.child].born;
        let age = ((day / DAYS_PER_MONTH) as i32 - born) as u32 / 12;
        let kind = [
            age < minors().half_from_age,
            file.reason.is_need(),
            self.judged_before(file.child, judged.event, day) > 0,
        ];
        Some(Alike { kind, hardness })
    }

    /// Holds the case just judged against those like it in the town within the year: the harder
    /// of two is unjust, whichever came last.
    fn compare_with_others(&mut self, world: &World, theft: usize) {
        let file = &self.minors.files[&theft];
        let Some(this) = self.alike(world, file) else {
            return;
        };
        let (child, town, hardness) = (file.child, file.town, this.hardness);
        let mut harder = Vec::new();
        let mut milder = None;
        for (&id, other) in &self.minors.files {
            // Nobody is told that they were given more than themselves.
            if other.town != town || other.child == child {
                continue;
            }
            let Some(judged) = &other.judged else {
                continue;
            };
            if self.events[judged.event].day + minors().judge.unjust_days < self.day {
                continue;
            }
            let Some(one) = self.alike(world, other).filter(|one| one.kind == this.kind) else {
                continue;
            };
            if one.hardness > this.hardness {
                harder.push(id);
            } else if one.hardness < this.hardness {
                // Of those given less, the one given the least, and the last of them.
                let least = (one.hardness, Reverse(judged.event), other.child);
                milder = milder.filter(|&best| best <= least).or(Some(least));
            }
        }
        for id in harder {
            self.tell_unjust(world, id, Milder { child, hardness });
        }
        if let Some((hardness, _, child)) = milder {
            self.tell_unjust(world, theft, Milder { child, hardness });
        }
    }

    /// The town talks of a sentence harder than another child's, and those close to who was given
    /// it lose trust in the judge. It is said once, while both live and only until the town forgets
    /// what the child did; where nobody judged there is nobody to lose trust in.
    fn tell_unjust(&mut self, world: &World, theft: usize, milder: Milder) {
        let file = &self.minors.files[&theft];
        let (child, town) = (file.child, file.town);
        let Some(judged) = file.judged.as_ref().filter(|judged| !judged.unjust) else {
            return;
        };
        let cause = judged.event;
        let Some(judge) = judged.judge.filter(|&id| self.is_grown(world, id)) else {
            return;
        };
        let one = &world.people[child];
        let age = one.age(self.day / DAYS_PER_MONTH);
        if one.died.is_some() || age >= self.full_age(town) {
            return;
        }
        let name = |id: usize| world.people[id].name(id);
        let (child_name, other) = (name(child), name(milder.child));
        // Beside a pardon there is no other punishment to compare with, and a warning is none.
        let what = match (milder.hardness, judged.sentence) {
            (0, Sentence::Warning) => format!("una advertencia y a {other} nada"),
            (0, _) => format!("un castigo y a {other} ninguno"),
            _ => format!("un castigo más duro que a {other}"),
        };
        let text = format!(
            "En {} se comenta que a {child_name} le tocó {what} por algo parecido.",
            TOWN_NAMES[town],
        );
        let event = self.add_step(theft, Step::Unjust, &[child, judge], cause, text);
        self.psyche_tone(event, -4);
        let file = self.minors.files.get_mut(&theft).expect("read above");
        file.judged.as_mut().expect("read above").unjust = true;

        let rule = &minors().judge;
        let home = self.lives[child].household;
        let family = one.parents.into_iter().flatten().chain([child]);
        let family: Vec<usize> = family.collect();
        // Only who has a good opinion of them already: a list of opinions is short, and a
        // stranger's would push out a friend.
        let fond = |id: usize| {
            let mut of = family.iter();
            of.any(|&peer| self.opinion_of(id, peer) >= rule.friend_from)
        };
        let people = world.living.iter().copied();
        let changes: Vec<(usize, i8)> = people
            .filter(|&id| id != judge && self.is_grown(world, id))
            .filter_map(|id| {
                if self.lives[id].household == home {
                    return Some((id, rule.unjust_home));
                }
                (world.people[id].town == town && fond(id)).then_some((id, rule.unjust_friends))
            })
            .collect();
        for (id, change) in changes {
            self.think(id, judge, event, change);
        }
    }
}
