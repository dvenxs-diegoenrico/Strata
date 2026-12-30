//! How each person mourns somebody close: most hold up, some fall and recover, a few stay in it for
//! years. Which it is comes from a sum (`Grieving::sum`): who they were born, whom they lost and how,
//! and whom they have left; never from dice. A long mourning hardly fades until something lifts it:
//! a birth or a wedding at home, a new friend, coming to terms, or many years. What a few of them
//! come to is in `extremes.rs`, and the rarest end in `worst.rs`. Everything is in the data
//! (`rules/mourning.rs`).
use super::appraise::Appraised;
use super::extremes::Extreme;
use super::rules::rules;
use super::ties::Tie;
use super::*;

/// The most griefs kept: past that the oldest that is over goes, or the oldest.
const MOST: usize = 6;

/// How somebody goes through a loss, from the lightest to the longest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Course {
    /// It fades sooner; what they remember stays whole.
    HoldsUp,
    Recovers,
    /// It hardly fades for years.
    Long,
}

/// Somebody close they have lost, and how they are taking it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Grief {
    pub(super) dead: usize,
    /// The death.
    pub(super) event: usize,
    pub(super) day: u32,
    pub(super) course: Course,
    /// Grief, or the anger it became.
    pub(super) feeling: Feeling,
    /// What they were to the dead.
    pub(super) role: Role,
    /// Whom they blamed for this death when it came, and who ruled its town that day: neither what
    /// they make of another nor whoever comes to rule later changes it.
    pub(super) blame: Blame,
    pub(super) ruler: Option<usize>,
    /// When a long one began to lift, and what did it: their death itself when it was the years.
    pub(super) lifted: Option<(u32, usize)>,
    /// What it has come to, and the event that told it.
    pub(super) extreme: Option<(Extreme, usize)>,
    /// Whom they live for, when it is their blame of somebody.
    pub(super) guilty: Option<usize>,
    /// The grief they felt when they came to it, which living for it does not deepen.
    pub(super) most: u8,
}

impl Grief {
    /// How it goes now: a long mourning that lifts goes like any other.
    fn now(&self, day: u32) -> Option<Course> {
        let from = self.lifted.map_or(self.day, |(day, _)| day);
        let years = |years: u32| day < from + years * DAYS_PER_YEAR;
        match (self.course, self.lifted) {
            (Course::Long, None) => Some(Course::Long),
            (Course::HoldsUp, _) => years(1).then_some(Course::HoldsUp),
            _ => years(2).then_some(Course::Recovers),
        }
    }

    /// What a page says of it.
    pub(super) fn line(&self, day: u32) -> MourningLine {
        let years = (day - self.day) / DAYS_PER_YEAR;
        let lifting = self.now(day) != Some(Course::Long) && (years > 0 || self.lifted.is_some());
        // Their death itself is no reason for it to lift: the years are.
        let since = self.lifted.map(|(_, why)| why);
        MourningLine {
            dead: self.dead,
            years,
            lifting,
            since: since.filter(|&why| why != self.event),
            by_years: since == Some(self.event),
            extreme: self.extreme.filter(|_| self.lifted.is_none()),
            guilty: self.guilty,
        }
    }

    pub(super) fn is_long(&self) -> bool {
        self.course == Course::Long && self.lifted.is_none()
    }

    /// Nothing asks about it any more: it is over, and no longer one of the losses of these years.
    fn is_past(&self, day: u32) -> bool {
        self.now(day).is_none() && day >= self.day + rules().mourning.losses_days
    }
}

/// How the losses of an island were taken, counted as they come (`Campaign::mourning_totals`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MourningTotals {
    /// By `Course`.
    pub courses: [u32; 3],
    /// By `Extreme`.
    pub extremes: [u32; 3],
    /// Long mournings lifted: by a birth, a wedding, a friend, whoever stayed, coming to terms and
    /// the years.
    pub lifted: [u32; 6],
    /// People somebody stayed with at their worst, and those who had nobody.
    pub stayed: u32,
    pub lost: u32,
}

impl Campaign {
    pub fn mourning_totals(&self) -> MourningTotals {
        self.psyche.mourning
    }

    /// Somebody hears of a death: if it is somebody of theirs, it takes its course from today.
    pub(super) fn begin_mourning(
        &mut self,
        world: &World,
        person: usize,
        role: Role,
        judgement: &Appraised,
    ) {
        let rule = &rules().mourning;
        let &Appraised {
            event,
            feeling,
            blame,
            amount,
            ..
        } = judgement;
        let Some(&dead) = self.events[event].actors.first() else {
            return;
        };
        if world.people[person].age(self.day / DAYS_PER_MONTH) < rule.from_age {
            return;
        }
        let tie = match role {
            Role::Partner => Some(Tie::Partner),
            _ => self.dear(world, person, dead),
        };
        let opinion = self.opinion(person, dead);
        let Some(tie) = tie.filter(|tie| {
            *tie != Tie::Friend || opinion.is_some_and(|opinion| opinion >= rule.friend_from)
        }) else {
            return;
        };
        let sum = self.grief_sum(world, person, dead, (tie, opinion));
        // So little is felt of it that there is nothing to last.
        let felt = &self.psyche.minds[person].feelings;
        let light = felt[feeling as usize].max(felt[Feeling::Grief as usize]) < rule.faded_under;
        // What came as grief is felt already; what came as something else is grief to come.
        let to_come = if feeling == Feeling::Grief { 0 } else { amount };
        let deep = felt[Feeling::Grief as usize].saturating_add(to_come);
        let course = match sum {
            sum if sum >= rule.long_from && !light => Course::Long,
            sum if sum >= rule.recovers_from => Course::Recovers,
            _ => Course::HoldsUp,
        };
        self.psyche.mourning.courses[course as usize] += 1;
        let (day, ruler) = (self.day, self.psyche.rulers.get(&event).copied());
        let griefs = &mut self.psyche.minds[person].griefs;
        griefs.retain(|grief| !grief.is_past(day));
        if griefs.len() >= MOST {
            // The oldest of those that weigh the least now; never a mourning they are still in while
            // there is another, nor what one has come to: its end would go untold.
            let weighs =
                |grief: &Grief| (grief.now(day), grief.is_long() && grief.extreme.is_some());
            let least = (0..griefs.len()).min_by_key(|&i| weighs(&griefs[i]));
            griefs.remove(least.expect("there are some"));
        }
        // It takes them further than they were when they came to an extreme, up to the grief there is.
        for extreme in griefs.iter_mut().filter(|grief| grief.extreme.is_some()) {
            extreme.most = extreme.most.max(deep);
        }
        griefs.push(Grief {
            dead,
            event,
            day,
            course,
            feeling,
            role,
            // What they do not hold against anybody is nobody's.
            blame: if feeling == Feeling::Anger {
                blame
            } else {
                Blame::Nobody
            },
            ruler,
            lifted: None,
            extreme: None,
            guilty: None,
            most: 0,
        });
    }

    /// How deep a loss goes: the more, the longer.
    fn grief_sum(
        &self,
        world: &World,
        person: usize,
        dead: usize,
        (tie, opinion): (Tie, Option<i8>),
    ) -> i32 {
        let sum = &rules().mourning.sum;
        let mind = &self.psyche.minds[person];
        let born = |side: Disposition, percent: i32| {
            (i32::from(mind.born[side as usize]) - 128) * percent / 100
        };
        let recent = |grief: &&Grief| self.day < grief.day + rules().mourning.losses_days;
        let losses = mind.griefs.iter().filter(recent).count().min(3) as i32;
        let death = self.lives[dead].death;
        let sudden = death.is_some_and(|cause| sum.sudden_causes.contains(&cause));
        born(Disposition::Resilience, sum.resilience)
            + born(Disposition::Belonging, sum.belonging)
            + opinion.map_or(sum.unknown, i32::from) * sum.opinion / 100
            + sum.ties[tie as usize]
            + i32::from(!self.has_dear_at_home(world, person)) * sum.alone
            + i32::from(sudden) * sum.sudden
            + losses * sum.loss
    }

    pub(super) fn has_dear_at_home(&self, world: &World, person: usize) -> bool {
        let home = &self.homes[self.lives[person].household];
        let mut others = home.members.iter().filter(|&&member| member != person);
        others.any(|&member| self.dear(world, person, member).is_some())
    }

    /// Something good befalls whoever has mourned for some time: if it is of what lifts a mourning,
    /// theirs begins to.
    pub(super) fn console(
        &mut self,
        world: &World,
        person: usize,
        role: Role,
        (event, feeling): (usize, Feeling),
    ) {
        let kind = self.events[event].kind;
        let mut lifts = rules().mourning.lifts.iter();
        let place = lifts
            .position(|lift| lift.kind == kind && lift.feel == feeling && lift.who.contains(&role));
        if let Some(place) = place {
            self.lift_old_mourning(world, person, (event, place));
        }
    }

    /// What anybody or anything good can do for a mourning: nothing in its first year.
    pub(super) fn lift_old_mourning(&mut self, world: &World, person: usize, why: (usize, usize)) {
        let (day, from) = (self.day, rules().mourning.lift_after);
        self.lift_mourning(world, person, why, |grief| day >= grief.day + from);
    }

    /// Every long mourning of theirs of which that is true begins to lift, for that reason: the
    /// event, and its place in `MourningTotals::lifted`.
    pub(super) fn lift_mourning(
        &mut self,
        world: &World,
        person: usize,
        why: (usize, usize),
        which: impl Fn(&Grief) -> bool,
    ) {
        for i in 0..self.psyche.minds[person].griefs.len() {
            let grief = &self.psyche.minds[person].griefs[i];
            if grief.is_long() && which(grief) {
                self.lift(world, person, i, why);
            }
        }
    }

    /// That mourning of theirs begins to lift, and what it had come to ends.
    fn lift(&mut self, world: &World, person: usize, grief: usize, (why, place): (usize, usize)) {
        let grief = &mut self.psyche.minds[person].griefs[grief];
        grief.lifted = Some((self.day, why));
        let grief = *grief;
        // Over within the year, it went as those who recover go.
        if self.day < grief.day + DAYS_PER_YEAR {
            let courses = &mut self.psyche.mourning.courses;
            courses[Course::Long as usize] -= 1;
            courses[Course::Recovers as usize] += 1;
        }
        self.psyche.mourning.lifted[place] += 1;
        if let Some((extreme, _)) = grief.extreme {
            self.end_extreme(world, person, &grief, extreme, why);
        }
    }

    /// A week of whoever mourns: the years lift it in the end, sooner when little of it is left.
    pub(super) fn mourn(&mut self, world: &World, person: usize) {
        let rule = &rules().mourning;
        for i in 0..self.psyche.minds[person].griefs.len() {
            let mind = &self.psyche.minds[person];
            let grief = &mind.griefs[i];
            // All of it: what is still anger and what has turned to grief.
            let mut felt = [grief.feeling, Feeling::Grief].into_iter();
            let little = felt.all(|feeling| mind.feelings[feeling as usize] < rule.faded_under);
            let over = self.day >= grief.day + rule.faded_years * DAYS_PER_YEAR && little
                || self.day >= grief.day + rule.years * DAYS_PER_YEAR;
            if grief.is_long() && over {
                let why = (grief.event, LIFTED_BY_YEARS);
                self.lift(world, person, i, why);
            }
        }
    }
}

/// The places in `MourningTotals::lifted` after those of the data's `lifts`.
pub(super) const LIFTED_BY_COMPANY: usize = 3;
pub(super) const LIFTED_BY_TERMS: usize = 4;
const LIFTED_BY_YEARS: usize = 5;

impl Mind {
    /// How a feeling of loss fades this week: the longest course rules. `None` for any other.
    fn course_of(&self, feeling: Feeling, day: u32) -> Option<Course> {
        let theirs = self.griefs.iter().filter(|grief| grief.feeling == feeling);
        theirs.filter_map(|grief| grief.now(day)).max()
    }

    /// What a feeling loses this week, when it is of a loss, of what it would lose of anything else.
    pub(super) fn mourns_at(&self, feeling: Feeling, day: u32, fades: i32) -> i32 {
        let rule = &rules().mourning;
        // The grief under the anger of a long mourning is as long as it.
        let under = feeling == Feeling::Grief && self.griefs.iter().any(Grief::is_long);
        let course = if under {
            Some(Course::Long)
        } else {
            self.course_of(feeling, day)
        };
        match course {
            None => fades,
            // The anger it became cools as any other.
            Some(Course::Long) if feeling != Feeling::Grief => fades,
            // The first blow eases as any does; what it settles at hardly leaves them.
            Some(Course::Long) => {
                let slow = i32::from((day / DAYS_PER_WEEK).is_multiple_of(rule.long_weeks));
                let over = i32::from(self.feelings[feeling as usize]) - i32::from(rule.settles_at);
                fades.min(over).max(slow)
            }
            Some(course) => (fades * rule.fade[course as usize] as i32 / 100).max(1),
        }
    }

    /// Under the anger of a long mourning there is grief: as the one cools, the other comes out. Not
    /// the anger that whoever lives for it feeds again the same week (`hold_on`), nor beyond the grief
    /// they had when they came to an extreme: only another loss takes it further.
    pub(super) fn turn_to_grief(&mut self, lost: &[u8; 10]) {
        let rule = &rules().mourning;
        let extreme = self
            .extreme()
            .map(|(extreme, grief, _)| (extreme, grief.most));
        let mut long = self.griefs.iter_mut().filter(|grief| grief.is_long());
        let Some(grief) = long.find(|grief| grief.feeling != Feeling::Grief) else {
            return;
        };
        let from = grief.feeling as usize;
        let left = self.feelings[from];
        if left < rule.faded_under {
            grief.feeling = Feeling::Grief;
        }
        let fed = matches!(extreme, Some((Extreme::Blame, _))) && from == Feeling::Anger as usize;
        let kept = if fed { left.max(rule.anger) } else { left };
        let gone = (left + lost[from]).saturating_sub(kept);
        let felt = &mut self.feelings[Feeling::Grief as usize];
        let turned = felt.saturating_add(gone);
        *felt = match extreme {
            Some((_, most)) => turned.min(most.max(*felt)),
            None => turned,
        };
    }

    /// Something eases a feeling. A long mourning goes on when the day is over: it does not take its
    /// grief below where it settles.
    pub(super) fn ease(&mut self, feeling: Feeling, amount: u8) {
        let long = feeling == Feeling::Grief && self.griefs.iter().any(Grief::is_long);
        let felt = &mut self.feelings[feeling as usize];
        let least = if long { rules().mourning.settles_at } else { 0 };
        *felt = felt.saturating_sub(amount).max(least.min(*felt));
    }

    /// The grief a page tells of: the longest course, and of those the oldest.
    pub(super) fn grief_in_course(&self, day: u32) -> Option<&Grief> {
        let told = |grief: &&Grief| {
            grief
                .now(day)
                .is_some_and(|course| course != Course::HoldsUp)
        };
        let mut found: Option<&Grief> = None;
        for grief in self.griefs.iter().filter(told) {
            if found.is_none_or(|of| grief.now(day) > of.now(day)) {
                found = Some(grief);
            }
        }
        found
    }

    /// The deaths that still weigh on them: the first and the last of each memory, mostly the same.
    pub(super) fn deaths_carried(&self) -> Vec<[usize; 2]> {
        let memories = self.memories.iter();
        memories
            .filter(|memory| memory.kind == EventKind::Death && memory.is_burden())
            .filter(|memory| !memory.settled)
            .map(|memory| [memory.event, memory.latest.event])
            .collect()
    }
}
