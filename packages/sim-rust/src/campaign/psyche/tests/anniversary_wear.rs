//! What wears off of a day of remembrance: each day by the times that it has been kept, whatever else
//! somebody has kept or heard; a story, a feast and a last time are always whole.
use super::anniversary::{case, lived, Case};
use super::*;
use Feeling::{Fear, Gratitude, Grief, Joy, Loneliness};

/// They kept the day for five years, one who lost somebody and one who did not.
fn five_years() -> (Case, usize, usize) {
    let mut case = case();
    let [mourner, witness] = case.grown(2)[..] else {
        unreachable!()
    };
    let mut holds = case.half_lived(&[mourner, witness]);
    holds.extend([
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.hold(&holds);
    let years = [1, 2, 3, 4, 5].map(|year| {
        campaign(&mut case.world).psyche_forget(&[mourner, witness]);
        case.keep(year);
        [mourner, witness].map(|id| case.felt(id)[0])
    });
    let of = |grief, thanks| [(Grief, grief), (Gratitude, thanks)];
    let worn = [of(40, 15), of(32, 12), of(24, 9), of(16, 6), of(16, 6)];
    assert_eq!(years, worn);
    campaign(&mut case.world).psyche_forget(&[mourner, witness]);
    (case, mourner, witness)
}

#[test]
fn a_feast_after_years_of_mourning_is_whole() {
    let (mut case, mourner, witness) = five_years();
    let mut holds = case.hearsay(&[mourner, witness]);
    holds.extend([
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.hold(&holds);
    case.keep(6);
    assert!(case.world.campaign().unwrap().special_day(0).unwrap().turns);
    assert_eq!(case.felt(mourner), [(Loneliness, 20)]);
    assert_eq!(case.felt(witness), [(Joy, 20)]);
}

#[test]
fn a_last_time_after_years_of_mourning_is_whole() {
    let (mut case, mourner, witness) = five_years();
    case.hold(&[
        (mourner, lived(case.event, true)),
        (witness, lived(case.event, false)),
    ]);
    case.keep(6);
    assert!(case.world.campaign().unwrap().special_day(0).unwrap().ends);
    for person in [mourner, witness] {
        assert_eq!(case.felt(person), [(Loneliness, 40)]);
    }
}

impl Case {
    /// Something strikes a town and takes twelve, none of the first sixty of it, and is over. Gives
    /// the day it leaves and what it is about.
    fn strike(&mut self, town: usize, event: usize) -> u32 {
        // On a date of its own.
        campaign(&mut self.world).day += 30;
        let there: Vec<usize> = self.world.residents(town).skip(60).collect();
        for &id in there.iter().rev().take(12) {
            dies(&mut self.world, id, DeathCause::Illness, Some(event));
        }
        with(&mut self.world, |campaign, world| {
            campaign.day += 100;
            campaign.close_spells(world);
        });
        let campaign_ = campaign(&mut self.world);
        let people: Vec<usize> = (0..campaign_.lives.len()).collect();
        campaign_.psyche_forget(&people);
        for mind in &mut campaign_.psyche.minds {
            mind.griefs.clear();
        }
        let mut days = campaign_.days_kept(town);
        let day = days.find(|day| day.event == event);
        day.expect("enough of them").about
    }

    /// What somebody feels of what is kept on that date and nothing else.
    fn alone(&mut self, person: usize, date: u32) -> Vec<(Feeling, u8)> {
        campaign(&mut self.world).psyche_forget(&[person]);
        self.falls(date);
        day_ends(&mut self.world);
        self.felt(person)
    }

    /// Everybody of those towns lived it all, and only this one lost somebody to it.
    fn all_hold(&mut self, towns: &[usize], events: &[usize], mourner: usize) {
        let mut holds = Vec::new();
        for id in towns.iter().flat_map(|&town| self.world.residents(town)) {
            for &event in events {
                holds.push((id, lived(event, id == mourner)));
            }
        }
        self.hold(&holds);
    }
}

/// A child dead of the plague is not mourned the less for four years of mourning the famine.
#[test]
fn another_calamity_starts_whole_and_the_older_goes_on_wearing_off() {
    let mut case = case();
    let person = case.here[0];
    case.all_hold(&[0], &[case.event], person);
    let year = |day: u32, count: u32| day + count * DAYS_PER_YEAR;
    let old = case.about;
    let felt = [1, 2, 3].map(|count| case.alone(person, year(old, count))[0].1);
    assert_eq!(felt, [40, 32, 24]);
    let plague = tell(&mut case.world, EventKind::Epidemic, 0, &[]);
    let about = case.strike(0, plague);
    case.all_hold(&[0], &[case.event, plague], person);
    assert_eq!(case.alone(person, year(old, 4)), [(Grief, 16)]);
    assert_eq!(case.alone(person, year(about, 1)), [(Grief, 40)]);
    assert_eq!(case.alone(person, year(old, 5)), [(Grief, 16)]);
    assert_eq!(case.alone(person, year(about, 2)), [(Grief, 32)]);
}

/// The same war took people of two towns, years apart: each counts its own.
#[test]
fn each_town_counts_its_own_years() {
    let mut case = case();
    let war = tell(&mut case.world, EventKind::War, 0, &[]);
    let first = case.strike(0, war);
    let person = case.here[0];
    case.all_hold(&[0], &[war], person);
    let year = |day: u32, count: u32| day + count * DAYS_PER_YEAR;
    let felt = [1, 2, 3].map(|count| case.alone(person, year(first, count))[0].1);
    assert_eq!(felt, [40, 32, 24]);
    let second = case.strike(1, war);
    // They move there: it is the same war to them, on a day of its own.
    case.world.people[person].town = 1;
    case.all_hold(&[0, 1], &[war], person);
    assert_eq!(case.alone(person, year(second, 1)), [(Grief, 40)]);
    assert_eq!(case.alone(person, year(second, 2)), [(Grief, 32)]);
}

/// A story frightens a child as the first one did, and none of them hardens whoever grows up.
#[test]
fn whoever_heard_many_stories_mourns_whole() {
    let mut case = case();
    let child = housemate(&case.world, case.here[0]);
    aged(&mut case.world, child, 8);
    let kinds = [EventKind::Epidemic, EventKind::War];
    let others = kinds.map(|kind| {
        let event = tell(&mut case.world, kind, 0, &[]);
        (event, case.strike(0, event))
    });
    let days = [(case.event, case.about), others[0], others[1]];
    let events = days.map(|(event, _)| event);
    // To the child it is all news.
    let mut holds = Vec::new();
    for id in case.world.residents(0).filter(|&id| id != child) {
        holds.extend(events.map(|event| (id, lived(event, false))));
    }
    case.hold(&holds);
    for (_, about) in days {
        let heard = case.alone(child, about + 2 * DAYS_PER_YEAR);
        assert_eq!(heard, [(Fear, 15)]);
    }
    let flood = tell(&mut case.world, EventKind::Flood, 1, &[]);
    let about = case.strike(1, flood);
    case.world.people[child].town = 1;
    case.all_hold(&[1], &[flood], child);
    let mourns = case.alone(child, about + DAYS_PER_YEAR);
    assert_eq!(mourns, [(Grief, 40)]);
}
