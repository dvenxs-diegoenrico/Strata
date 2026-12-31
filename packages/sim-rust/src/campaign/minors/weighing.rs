//! What somebody decides about a case, as a sum of named parts: a page can say why, and nothing
//! weighs that is not in the sum. A positive part is hard on the child.
use super::rules::minors;
use super::*;

/// Where these stand among the traits and the values.
const CONSCIENTIOUSNESS: usize = 1;
const AGREEABLENESS: usize = 3;
const ORDER: usize = 5;
const FAIRNESS: usize = 6;

/// What can weigh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weighed {
    /// What any theft weighs.
    Usual,
    /// Who decides is hard or kind.
    Character,
    /// Hunger led to it.
    Need,
    /// The child is small.
    Small,
    /// The child, or a friend, told the truth.
    Truth,
    /// It had happened before.
    Again,
    /// Their home denied it.
    Denied,
    /// What whoever decides thinks of the child and of their parents.
    Family,
    /// Their home has little.
    Poor,
}

/// A decision, part by part. Those that weigh nothing are left out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Weighing {
    pub parts: Vec<(Weighed, i32)>,
}

impl Weighing {
    /// The sum of the parts and nothing else.
    pub fn total(&self) -> i32 {
        self.parts.iter().map(|&(_, points)| points).sum()
    }

    pub(super) fn add(&mut self, what: Weighed, points: i32) {
        if points != 0 {
            self.parts.push((what, points));
        }
    }

    /// What weighed the most on one side. Of two alike, the one that can be told.
    fn strongest(&self, hard: bool, told: impl Fn(Weighed) -> bool) -> Option<Weighed> {
        let side = self.parts.iter().filter(|(_, p)| (*p > 0) == hard);
        side.max_by_key(|&&(what, points)| (points.abs(), told(what)))
            .map(|&(what, _)| what)
    }
}

/// What a judge is told of a case besides its file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hearing {
    pub theft: usize,
    /// Their home said it was not them.
    pub denied: bool,
    /// A friend owned up to their part.
    pub helped: bool,
}

impl Campaign {
    /// How hard somebody is by nature, and how much of it counts: 0 for whoever is neither hard
    /// nor kind.
    pub(super) fn severity(&self, person: usize, percent: i32) -> i32 {
        let life = &self.lives[person];
        (middled(life.values[ORDER]) - middled(life.traits[AGREEABLENESS])) * percent / 100
    }

    /// Whether this child says it was them when asked.
    pub(super) fn owns_up(&self, child: usize) -> bool {
        let life = &self.lives[child];
        let honest = [life.traits[CONSCIENTIOUSNESS], life.values[FAIRNESS]];
        let sum: u32 = honest.iter().map(|&part| u32::from(part.min(100))).sum();
        sum >= 2 * minors().judge.truth_from
    }

    /// How many times a child had been judged before this event, no longer ago than counts.
    pub(super) fn judged_before(&self, child: usize, event: usize, day: u32) -> usize {
        let lasts = minors().judge.again_weeks * DAYS_PER_WEEK;
        (self.minors.files.values())
            .filter(|file| file.child == child)
            .filter_map(|file| Some(file.judged.as_ref()?.event))
            .filter(|&judged| judged < event && self.events[judged].day + lasts >= day)
            .count()
    }

    /// What a judge thinks of a child, or of the parent they think the most of if that is stronger.
    fn regard_for_family(&self, world: &World, judge: usize, child: usize) -> i32 {
        let of = |id: usize| i32::from(self.opinion_of(judge, id));
        let parents = world.people[child].parents.into_iter().flatten();
        let parent = parents.map(of).max().unwrap_or(0);
        let own = of(child);
        if parent.abs() > own.abs() {
            parent
        } else {
            own
        }
    }

    /// How a judge weighs a case.
    pub(super) fn weigh_case(&self, world: &World, judge: usize, hearing: &Hearing) -> Weighing {
        let rule = &minors().judge;
        let file = &self.minors.files[&hearing.theft];
        let child = file.child;
        let mut out = Weighing::default();
        out.add(Weighed::Usual, rule.usual);
        out.add(
            Weighed::Character,
            self.severity(judge, rule.character_percent),
        );
        if file.reason.is_need() {
            out.add(Weighed::Need, rule.need);
        }
        let told = i32::from(self.owns_up(child)) + i32::from(hearing.helped);
        out.add(Weighed::Truth, told * rule.truth);
        let before = self.judged_before(child, self.events.len(), self.day) as i32;
        out.add(
            Weighed::Again,
            before.saturating_mul(rule.again).min(rule.again_most),
        );
        if hearing.denied {
            out.add(Weighed::Denied, rule.denied);
        }
        // Whoever is fair does not let it count.
        let fairness = i32::from(self.lives[judge].values[FAIRNESS].min(100));
        let regard = self.regard_for_family(world, judge, child);
        out.add(Weighed::Family, -(regard * (100 - fairness)) / 200);
        out
    }

    /// Why, as it is told: what weighed the most on the side of the sentence. When that is who the
    /// judge is, or what they think of the family, nothing is said: nobody confesses it.
    pub(super) fn why(&self, child: usize, weighing: &Weighing, hard: bool) -> &'static str {
        let words = |what: Weighed| match what {
            Weighed::Need => " porque en su casa se pasa hambre",
            // It can have been only a friend who did.
            Weighed::Truth if self.owns_up(child) => " porque dijo la verdad",
            Weighed::Again => " porque ya había pasado antes",
            Weighed::Denied => " porque en su casa lo negaron",
            _ => "",
        };
        let most = weighing.strongest(hard, |what| !words(what).is_empty());
        most.map_or("", words)
    }
}

/// How far from the middle something from 0 to 100 is.
fn middled(value: u8) -> i32 {
    i32::from(value.min(100)) - 50
}
