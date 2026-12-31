//! Work under a boss of one's own home, and a workshop left to whoever runs it next: whoever an event
//! names is not of the home it befell, and one good thing is felt once.
use super::work::{mill, Mill, HARD, KIND};
use super::*;

/// The mill, where the last who came is of the boss's home.
fn mill_at_home(greed: u8) -> Mill {
    let mut mill = mill(greed);
    let mate = housemate(&mill.world, mill.boss);
    let campaign = campaign(&mut mill.world);
    campaign.test_also_works(0, mate);
    campaign.lives[mate].condition = None;
    mill.worker = mate;
    mill
}

/// What somebody thinks of others, feels and remembers.
type Inside = (Vec<(usize, i8)>, Vec<(Feeling, u8)>, Vec<Memory>);

/// What an event could have moved in somebody.
fn inside(mill: &Mill, person: usize) -> Inside {
    (
        mill.world.campaign().unwrap().lives[person]
            .opinions
            .clone(),
        mill.heart(person),
        mind(&mill.world, person).memories.to_vec(),
    )
}

/// The others of a home of the boss.
fn others(mill: &Mill, but: usize) -> Vec<usize> {
    let campaign = mill.world.campaign().unwrap();
    let home = &campaign.homes[campaign.lives[mill.boss].household];
    let members = home.members.iter().copied();
    members.filter(|&id| id != mill.boss && id != but).collect()
}

/// The boss did it: they owe themselves nothing, nor to whom the worker mourns, and fear nothing.
#[test]
fn a_boss_is_not_of_the_home_of_whom_they_keep_or_replace() {
    for (greed, says) in [(KIND, " guarda a "), (HARD, " busca a otra persona ")] {
        for mourning in [true, false] {
            let mut mill = mill_at_home(greed);
            let (boss, worker) = (mill.boss, mill.worker);
            if mourning {
                let dead = *others(&mill, worker).last().unwrap();
                dies(&mut mill.world, dead, DeathCause::OldAge, None);
                day_ends(&mut mill.world);
            } else {
                campaign(&mut mill.world).lives[worker].condition = Some(Condition::Fever);
            }
            let feeling = [Feeling::Fear, Feeling::Gratitude][usize::from(greed == KIND)];
            let other = others(&mill, worker)[0];
            let felt = feels(&mill.world, other, feeling);
            let before = inside(&mill, boss);
            let told = mill.lives(None, |campaign, world| {
                campaign.test_long_away(world, worker)
            });
            let event = &mill.world.campaign().unwrap().events[told];
            assert!(event.text.contains(says), "{}", event.text);
            assert_eq!(event.actors, [boss, worker]);
            assert_eq!(inside(&mill, boss), before, "{says}{mourning}");
            // Whoever is not named is of the home as ever.
            assert_eq!(feels(&mill.world, other, feeling) - felt, 20);
        }
    }
}

#[test]
fn whoever_ran_it_is_not_of_the_home_of_whom_takes_over() {
    let mut mill = mill_at_home(50);
    let boss = mill.boss;
    campaign(&mut mill.world).lives[boss].condition = Some(Condition::Fever);
    let before = inside(&mill, boss);
    let (_, new) = next_boss(&mut mill);
    let lives = &mill.world.campaign().unwrap().lives;
    assert_eq!(lives[new].household, lives[boss].household);
    day_ends(&mut mill.world);
    assert_eq!(feels(&mill.world, new, Feeling::Joy), 35);
    assert_eq!(inside(&mill, boss), before);
    let other = others(&mill, new)[0];
    assert_eq!(feels(&mill.world, other, Feeling::Joy), 10);
}

/// Somebody takes over: the event and who.
fn next_boss(mill: &mut Mill) -> (usize, usize) {
    with(&mut mill.world, |campaign, world| {
        campaign.name_bosses(world, 0)
    });
    let events = &mill.world.campaign().unwrap().events;
    let event = events.last().unwrap();
    assert!(event.text.contains(" se hace cargo de"), "{}", event.text);
    (event.id, event.actors[1])
}

/// The owner dies in the middle of the month and it is felt; at its end, with nothing else to be
/// glad of, somebody takes over. Returns who, and the joy it gives them.
fn after_the_owner(mut mill: Mill) -> (usize, u8) {
    let boss = mill.boss;
    dies(&mut mill.world, boss, DeathCause::OldAge, None);
    day_ends(&mut mill.world);
    campaign(&mut mill.world).day += 15;
    let event = mill.world.campaign().unwrap().events.len();
    let (told, new) = next_boss(&mut mill);
    assert_eq!(told, event);
    campaign(&mut mill.world).psyche.minds[new].feelings = Default::default();
    day_ends(&mut mill.world);
    (new, feels(&mill.world, new, Feeling::Joy))
}

/// The owner has these children and no partner, somebody may have learnt with them, and somebody else
/// may own a part. All are of age.
fn leaves(mill: &mut Mill, children: &[usize], learnt: Option<usize>, with: Option<usize>) {
    let boss = mill.boss;
    mill.world.people[boss].partner = None;
    aged(&mut mill.world, mill.worker, 30);
    let campaign = campaign(&mut mill.world);
    campaign.lives[boss].children = children.to_vec();
    campaign.test_mill_of(boss, learnt, with);
}

/// Left to them days before: that was the good news, whoever they were to the owner and whatever part
/// they had.
#[test]
fn whoever_is_left_a_workshop_does_not_earn_it_at_the_months_end() {
    for had_a_part in [false, true] {
        let mut mill = mill_at_home(50);
        let child = mill.worker;
        leaves(&mut mill, &[child], None, had_a_part.then_some(child));
        assert_eq!(after_the_owner(mill), (child, 0));
    }
    let mut mill = mill(50);
    let learner = mill.worker;
    leaves(&mut mill, &[], Some(learner), None);
    assert_eq!(after_the_owner(mill), (learner, 0));
}

/// Theirs in part already, and nothing was left to them: running it is their merit.
#[test]
fn an_owner_who_inherits_nothing_earns_it() {
    let mut mill = mill(50);
    let partner = mill.worker;
    leaves(&mut mill, &[], None, Some(partner));
    assert_eq!(after_the_owner(mill), (partner, 35));
}
