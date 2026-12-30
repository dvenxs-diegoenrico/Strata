//! What feelings do to the week: how they fade and weigh, how each person copes, and what breaks
//! them. The crises are in `tests/crises.rs`.
use super::super::stress::Tilt;
use super::*;
use crate::campaign::people::choose;
use crate::campaign::rules::life;
use crate::hash::Hasher;

use crate::rng::RngStreams;

/// The week five hundred people of every age and purse choose, as it was before there was a tilt.
#[test]
fn choose_is_untouched_by_a_zero_tilt() {
    let mut rngs = RngStreams::new(11).unwrap();
    let rng = rngs.stream("test").unwrap();
    let mut chosen = Hasher::default();
    for id in 0..500 {
        let age = id as u32 * 7 % 90;
        let mut someone = Life::founder(0, id, age, rng);
        someone.needs = std::array::from_fn(|need| (id * (31 + 12 * need) % 256) as u8);
        someone.mood = (id * 17 % 256) as u8;
        let coins = id as u64 * 13 % 400;
        chosen.bytes(&[choose(
            &someone,
            life().stage(age),
            coins,
            &[0; Activity::ALL.len()],
            None,
            rng,
        ) as u8]);
    }
    assert_eq!(chosen.digest_parts(), [2_517_178_013, 3_762_141_682]);
}

/// Someone of thirty with neighbours who think of them: nothing makes them lonely.
fn adult(world: &mut World) -> usize {
    let person = neighbours(world, 0, 1)[0];
    aged(world, person, 30);
    person
}

pub(super) fn week(world: &mut World, person: usize) -> Tilt {
    with(world, |campaign, world| campaign.psyche_week(world, person))
}

pub(super) fn feel(world: &mut World, person: usize, feeling: Feeling, level: u8) {
    campaign(world).psyche.minds[person].feelings[feeling as usize] = level;
}

pub(super) fn carry(world: &mut World, person: usize, stress: u16) {
    campaign(world).psyche.minds[person].stress = stress;
}

fn stress(world: &World, person: usize) -> u16 {
    mind(world, person).stress
}

/// The tilts there are, by the activity's id.
fn tilts(tilt: Tilt) -> Vec<(&'static str, i32)> {
    let all = Activity::ALL.into_iter().map(Activity::key).zip(tilt);
    all.filter(|&(_, tilt)| tilt != 0).collect()
}

fn weeks_to_forget(resilience: u8, devotion: u8) -> u32 {
    let mut world = island(1_100);
    let person = adult(&mut world);
    make(&mut world, person, Disposition::Resilience, resilience);
    make(&mut world, person, Disposition::Devotion, devotion);
    feel(&mut world, person, Feeling::Grief, 200);
    let mut weeks = 0;
    while feels(&world, person, Feeling::Grief) > 0 {
        week(&mut world, person);
        weeks += 1;
        assert!(weeks <= 200, "it never fades");
    }
    weeks
}

#[test]
fn grief_fades_faster_in_the_resilient() {
    // 3 a week for an ordinary person, 5 and 1 for these.
    assert_eq!(weeks_to_forget(128, 128), 67);
    assert_eq!(weeks_to_forget(200, 128), 40);
    assert_eq!(weeks_to_forget(60, 128), 200);
    assert_eq!(weeks_to_forget(0, 128), 200, "at least one");
    // Faith comforts: 2 more.
    assert_eq!(weeks_to_forget(128, 159), 67);
    assert_eq!(weeks_to_forget(128, 160), 40);
}

#[test]
fn every_feeling_fades_at_its_own_pace() {
    let mut world = island(1_100);
    let person = adult(&mut world);
    campaign(&mut world).psyche.minds[person].feelings = [100; 10];
    week(&mut world, person);
    assert_eq!(
        mind(&world, person).feelings,
        [88, 97, 92, 95, 96, 96, 97, 94, 95, 96]
    );
    campaign(&mut world).psyche.minds[person].feelings = [1; 10];
    week(&mut world, person);
    assert_eq!(mind(&world, person).feelings, [0; 10]);
}

#[test]
fn an_adult_with_nobody_grows_lonely() {
    let lonely = |alone: bool, years, opinion: Option<i8>, dead: bool| {
        let mut world = island(1_100);
        let people = neighbours(&world, 0, 2);
        let (person, friend) = (people[0], people[1]);
        aged(&mut world, person, years);
        if alone {
            let home = world.campaign().unwrap().lives[person].household;
            campaign(&mut world).homes[home].members = vec![person];
        }
        if let Some(opinion) = opinion {
            campaign(&mut world).lives[person].opinions = vec![(friend, opinion)];
        }
        if dead {
            world.people[friend].died = Some(0);
        }
        week(&mut world, person);
        feels(&world, person, Feeling::Loneliness)
    };
    assert_eq!(lonely(true, 30, None, false), 6);
    assert_eq!(lonely(true, 18, Some(29), false), 6);
    assert_eq!(lonely(true, 30, Some(30), false), 0);
    assert_eq!(lonely(true, 30, Some(90), true), 6, "a dead friend");
    assert_eq!(lonely(true, 17, None, false), 0);
    assert_eq!(lonely(false, 30, None, false), 0);
}

#[test]
fn stress_builds_from_what_hurts_and_drains_with_rest() {
    let after = |feelings: &[(Feeling, u8)], activity, devotion| {
        let mut world = island(1_100);
        let person = adult(&mut world);
        make(&mut world, person, Disposition::Devotion, devotion);
        campaign(&mut world).lives[person].activity = activity;
        carry(&mut world, person, 100);
        for &(feeling, level) in feelings {
            feel(&mut world, person, feeling, level);
        }
        week(&mut world, person);
        stress(&world, person)
    };
    use Activity::*;
    assert_eq!(after(&[], Work, 128), 92);
    // 197 + 192 once they have faded, by 24: 16, less 8.
    let blows = [(Feeling::Grief, 200), (Feeling::Fear, 200)];
    assert_eq!(after(&blows, Work, 128), 108);
    // Envy is no burden, and good news lightens: 88 + 114, by 16: 13 more.
    let good = [(Feeling::Joy, 100), (Feeling::Hope, 120)];
    assert_eq!(after(&good, Work, 128), 79);
    assert_eq!(after(&[(Feeling::Envy, 255)], Work, 128), 92);
    for (activity, devotion, left) in [
        (Rest, 128, 80),
        (Socialize, 128, 80),
        (Pray, 128, 80),
        (Pray, 127, 92),
        (Loaf, 128, 92),
    ] {
        assert_eq!(after(&[], activity, devotion), left, "{activity:?}");
    }
}

#[test]
fn stress_stays_between_nothing_and_a_thousand() {
    let mut world = island(1_100);
    let person = adult(&mut world);
    // Nobody this whole ever breaks.
    make(&mut world, person, Disposition::Resilience, 255);
    for _ in 0..60 {
        campaign(&mut world).psyche.minds[person].feelings = [255; 10];
        feel(&mut world, person, Feeling::Joy, 0);
        feel(&mut world, person, Feeling::Hope, 0);
        feel(&mut world, person, Feeling::Gratitude, 0);
        let before = stress(&world, person);
        week(&mut world, person);
        assert!(stress(&world, person) > before || before == 1_000);
    }
    assert_eq!(stress(&world, person), 1_000);
    carry(&mut world, person, 5);
    campaign(&mut world).psyche.minds[person].feelings = [0; 10];
    week(&mut world, person);
    assert_eq!(stress(&world, person), 0);
}

#[test]
fn people_cope_in_their_own_way() {
    let coping = |sides: &[(Disposition, u8)], anger, stress| {
        let mut world = island(1_100);
        let person = adult(&mut world);
        for &(side, level) in sides {
            make(&mut world, person, side, level);
        }
        feel(&mut world, person, Feeling::Anger, anger);
        carry(&mut world, person, stress);
        week(&mut world, person);
        mind(&world, person).coping
    };
    use Disposition::*;
    assert_eq!(coping(&[(Devotion, 230)], 0, 400), Some(Coping::Pray));
    assert_eq!(coping(&[(Discipline, 230)], 0, 400), Some(Coping::Work));
    assert_eq!(coping(&[(Discipline, 20)], 0, 400), Some(Coping::Idle));
    assert_eq!(coping(&[(Belonging, 20)], 0, 400), Some(Coping::Withdraw));
    assert_eq!(coping(&[(Pride, 230)], 200, 400), Some(Coping::Quarrel));
    assert_eq!(coping(&[(Belonging, 230)], 0, 400), Some(Coping::Lean));
    // Of two as strong, the first; and nothing to cope with under 300.
    assert_eq!(coping(&[], 0, 400), Some(Coping::Pray));
    assert_eq!(coping(&[(Devotion, 230)], 0, 308), Some(Coping::Pray));
    assert_eq!(coping(&[(Devotion, 230)], 0, 307), None);
}

#[test]
fn feelings_and_coping_tilt_the_week() {
    let mut world = island(1_100);
    let person = adult(&mut world);
    assert_eq!(week(&mut world, person), [0; Activity::ALL.len()]);
    // 128 of anger once it has faded: twice what the table says.
    feel(&mut world, person, Feeling::Anger, 133);
    assert_eq!(
        tilts(week(&mut world, person)),
        [("help", -8), ("quarrel", 16)]
    );
    // And envy as strong: 128 x (8 + 3) and 128 x (-4 - 3), with 128 x 3 of work.
    feel(&mut world, person, Feeling::Anger, 133);
    feel(&mut world, person, Feeling::Envy, 131);
    assert_eq!(
        tilts(week(&mut world, person)),
        [("work", 6), ("help", -14), ("quarrel", 22)]
    );
    // Someone who withdraws as strongly as 192: three times 6, and three times -8.
    campaign(&mut world).psyche.minds[person].feelings = [0; 10];
    make(&mut world, person, Disposition::Belonging, 63);
    carry(&mut world, person, 400);
    assert_eq!(
        tilts(week(&mut world, person)),
        [("rest", 18), ("socialize", -24)]
    );
}

/// Two hundred weeks of ten people, one at a time and as the game lives them, with a calm mind and
/// in mourning.
#[test]
fn mourning_changes_the_week() {
    let lived = |grief: u8| {
        let mut world = island(1_100);
        let (mut quiet, mut work) = (0, 0);
        for person in neighbours(&world, 0, 10) {
            aged(&mut world, person, 30);
            // Hard-working and a little hungry, or work would not be what they mostly do.
            let life = &mut campaign(&mut world).lives[person];
            (life.traits[1], life.hunger) = (80, 20);
            let weekday = life.offset;
            // Alone, so nobody comes by.
            world.living = vec![person];
            for week_no in 1..=200 {
                campaign(&mut world).day = week_no * DAYS_PER_WEEK + weekday;
                feel(&mut world, person, Feeling::Grief, grief);
                carry(&mut world, person, 0);
                with(&mut world, |campaign, world| campaign.make_decisions(world));
                match world.campaign().unwrap().lives[person].activity {
                    Activity::Rest | Activity::Pray => quiet += 1,
                    Activity::Work => work += 1,
                    _ => {}
                }
            }
        }
        (quiet, work)
    };
    let ((calm_quiet, calm_work), (quiet, work)) = (lived(0), lived(220));
    assert!(
        quiet > calm_quiet && work < calm_work,
        "rest and prayer {calm_quiet} to {quiet}, work {calm_work} to {work}"
    );
}
