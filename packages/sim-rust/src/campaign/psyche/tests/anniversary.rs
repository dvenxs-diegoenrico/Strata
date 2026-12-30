//! What a day of remembrance stirs in each of those who keep it (`remembrance.rs`).
use super::stress::feel;
use super::*;

/// The first town after a famine that took twelve of it, with a day of its own.
pub(super) struct Case {
    pub(super) world: World,
    /// What the day is of, and its date.
    pub(super) event: usize,
    pub(super) about: u32,
    /// Those of the town old enough to remember.
    pub(super) here: Vec<usize>,
}

/// They lived it, and lost somebody or did not.
pub(super) fn lived(event: usize, loss: bool) -> Held {
    let strength = if loss { 100 } else { 60 };
    Held {
        event,
        lived: true,
        loss,
        from: None,
        strength,
    }
}

pub(super) fn told(event: usize, from: usize) -> Held {
    Held {
        event,
        lived: false,
        loss: false,
        from: Some(from),
        strength: 40,
    }
}

pub(super) fn case() -> Case {
    famine_in(island(1_100), &[])
}

/// Twelve who are not these starve in the first town, and it is over.
pub(super) fn famine_in(mut world: World, but: &[usize]) -> Case {
    let day = world.campaign().unwrap().day;
    let town: Vec<usize> = world.residents(0).collect();
    let dead = town.iter().rev().filter(|id| !but.contains(id)).take(12);
    for &id in &dead.copied().collect::<Vec<_>>() {
        dies(&mut world, id, DeathCause::Hunger, None);
    }
    with(&mut world, |campaign, world| {
        campaign.day = day + 100;
        campaign.close_spells(world);
    });
    let here = world.residents(0);
    let here = here.filter(|&id| world.people[id].age(world.month) >= 5);
    let here: Vec<usize> = here.collect();
    let kept = world.campaign().unwrap().days_kept(0).next().unwrap();
    let (event, about) = (kept.event, kept.about);
    let campaign_ = campaign(&mut world);
    if campaign_.psyche_enabled() {
        campaign_.psyche_forget(&here);
        for &id in here.iter().filter(|id| !but.contains(id)) {
            campaign_.psyche.minds[id].griefs.clear();
        }
    }
    Case {
        world,
        event,
        about,
        here,
    }
}

impl Case {
    /// Only these hold anything of it.
    pub(super) fn hold(&mut self, holds: &[(usize, Held)]) {
        with(&mut self.world, |campaign, world| {
            campaign.test_holds(world, holds)
        });
    }

    /// So many years after, the town does what it does with the day. Gives its event.
    pub(super) fn keep(&mut self, years: u32) -> usize {
        self.comes(years);
        day_ends(&mut self.world);
        self.last()
    }

    /// The day comes, and it is not over yet.
    pub(super) fn comes(&mut self, years: u32) {
        self.falls(self.about + years * DAYS_PER_YEAR);
    }

    /// That date comes, for every town that keeps something on it.
    pub(super) fn falls(&mut self, day: u32) {
        with(&mut self.world, |campaign, world| {
            campaign.day = day;
            world.month = day / DAYS_PER_MONTH;
            campaign.keep_days(world);
        });
    }

    pub(super) fn last(&self) -> usize {
        let events = &self.world.campaign().unwrap().events;
        let last = events.iter().rfind(|of| of.kind == EventKind::Remembrance);
        last.unwrap().id
    }

    pub(super) fn felt(&self, person: usize) -> Vec<(Feeling, u8)> {
        let felt = Feeling::ALL
            .into_iter()
            .zip(mind(&self.world, person).feelings);
        felt.filter(|&(_, level)| level > 0).collect()
    }

    /// The first people of the town, all of them grown; none lives with the first.
    pub(super) fn grown(&mut self, count: usize) -> Vec<usize> {
        for &id in &self.here {
            aged(&mut self.world, id, 40);
        }
        let child = housemate(&self.world, self.here[0]);
        let people = self.here.iter().copied().filter(|&id| id != child);
        people.take(count).collect()
    }

    /// Everybody of the town but these holds it as told, so that there is a town to keep it.
    pub(super) fn hearsay(&self, but: &[usize]) -> Vec<(usize, Held)> {
        let others = self.here.iter().filter(|id| !but.contains(id));
        others.map(|&id| (id, told(self.event, but[0]))).collect()
    }

    /// The same, with enough of them who lived it for the day to be no feast yet.
    pub(super) fn half_lived(&self, but: &[usize]) -> Vec<(usize, Held)> {
        let mut holds = self.hearsay(but);
        for (_, held) in holds.iter_mut().step_by(2) {
            *held = lived(self.event, false);
        }
        holds
    }
}

use Feeling::{Fear, Gratitude, Grief, Joy, Loneliness};

/// They mourn together; whoever came through is thankful; a child hears of it for the first time and
/// is a little afraid. Whoever only knows it from hearing it, or does not know, goes on with their day.
#[test]
fn each_lives_the_day_as_what_it_was_to_them() {
    let mut case = case();
    let [mourner, witness, listener, stranger] = case.grown(4)[..] else {
        unreachable!()
    };
    let child = housemate(&case.world, mourner);
    let gone = case.here[20];
    assert!(![witness, listener, stranger, child].contains(&gone));
    let mut holds = case.half_lived(&[mourner, witness, child, stranger, listener]);
    holds.push((listener, told(case.event, mourner)));
    holds.extend([
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.hold(&holds);
    // Whoever moved away keeps it no more, whatever they hold.
    case.hold(&[&holds[..], &[(gone, lived(case.event, true))]].concat());
    case.world.people[gone].town = 1;
    aged(&mut case.world, child, 8);
    feel(&mut case.world, mourner, Loneliness, 50);
    let event = case.keep(1);
    let kept = case.world.campaign().unwrap().special_day(0).unwrap();
    assert!(!kept.ends && !kept.day.feast);
    assert_eq!(kept.part(mourner), Some(DayPart::Mourns));
    assert_eq!(kept.part(child), Some(DayPart::Hears));
    assert_eq!(kept.part(listener), Some(DayPart::Attends));
    assert_eq!(kept.part(stranger), None);
    assert_eq!(case.felt(mourner), [(Grief, 40), (Loneliness, 20)]);
    assert_eq!(case.felt(witness), [(Gratitude, 15)]);
    assert_eq!(case.felt(child), [(Fear, 15)]);
    for person in [listener, stranger, gone] {
        assert_eq!(case.felt(person), []);
    }
    // The leader, whom alone it names, feels what it was to them and no more.
    assert_eq!(case.world.campaign().unwrap().events[event].actors.len(), 1);
    // The next year it is nothing new to the child.
    feel(&mut case.world, child, Fear, 0);
    case.keep(2);
    assert_eq!(case.felt(child), []);
}

/// Four days kept and the fifth is as the fourth: it never goes away.
#[test]
fn it_hurts_less_each_year() {
    let mut case = case();
    let people = case.grown(2);
    let mut holds = case.hearsay(&people);
    holds.push((people[0], lived(case.event, true)));
    holds.extend((case.here.iter().skip(2)).map(|&id| (id, lived(case.event, false))));
    case.hold(&holds);
    let years = [1, 2, 3, 4, 5].map(|year| {
        feel(&mut case.world, people[0], Grief, 0);
        case.keep(year);
        feels(&case.world, people[0], Grief)
    });
    assert_eq!(years, [40, 32, 24, 16, 16]);
}

/// The town dances. Whoever lost somebody dances with nobody.
#[test]
fn at_the_feast_they_are_glad_but_for_whoever_lost_somebody() {
    let mut case = case();
    let [mourner, witness, listener, stranger] = case.grown(4)[..] else {
        unreachable!()
    };
    let mut holds = case.hearsay(&[mourner, witness, stranger]);
    holds.extend([
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.hold(&holds);
    for year in [1, 2] {
        campaign(&mut case.world).psyche_forget(&[mourner, witness, listener, stranger]);
        case.keep(year);
        let kept = case.world.campaign().unwrap().special_day(0).unwrap();
        assert!(kept.day.feast && kept.turns == (year == 1));
        assert_eq!(case.felt(mourner), [(Loneliness, 20)]);
        for person in [witness, listener, stranger] {
            assert_eq!(case.felt(person), [(Joy, 20)]);
        }
    }
}

/// Nobody else remembers: only whoever lived it minds.
#[test]
fn the_last_time_leaves_alone_whoever_lived_it() {
    let mut case = case();
    let [mourner, witness, listener, stranger] = case.grown(4)[..] else {
        unreachable!()
    };
    case.hold(&[
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
        (listener, told(case.event, mourner)),
    ]);
    case.keep(1);
    assert!(case.world.campaign().unwrap().special_day(0).unwrap().ends);
    for person in [mourner, witness] {
        assert_eq!(case.felt(person), [(Loneliness, 40)]);
    }
    for person in [listener, stranger] {
        assert_eq!(case.felt(person), []);
    }
}
