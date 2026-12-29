//! Accusations as the week's gossip brings them.
use super::*;

/// A theft of the followed adult at the neighbour's, handed to the gossip of the day.
fn gossip(world: &mut World, thief: usize, victim: usize, noticed: bool) {
    let mut campaign = world.campaign.take().unwrap();
    let offence = campaign.steal(world, thief, victim, noticed, None).unwrap();
    assert_eq!(offence.taken == 0, noticed);
    campaign.weekly_rumors(world, vec![offence]);
    world.campaign = Some(campaign);
}

#[test]
fn a_caught_thief_is_not_asked() {
    let (mut world, thief, victim) = scenario();
    let before = surprise_stream(&mut world);
    gossip(&mut world, thief, victim, true);
    let campaign = world.campaign.as_ref().unwrap();
    assert_eq!(campaign.tales.last().unwrap().subject, thief);
    assert_eq!(world.moment_kind(thief), None);
    assert_eq!(campaign.choice_totals().asked, [0; MomentKind::COUNT]);
    assert_eq!(surprise_stream(&mut world), before);
}

#[test]
fn a_thief_nobody_saw_is_asked_once_suspected() {
    let (mut world, thief, victim) = scenario();
    let owner = world.campaign.as_ref().unwrap().homes[victim].members[0];
    for _ in 0..40 {
        let campaign = world.campaign.as_mut().unwrap();
        campaign.hearsay.clear();
        let tales = campaign.tales.len();
        let before = surprise_stream(&mut world);
        gossip(&mut world, thief, victim, false);
        let campaign = world.campaign.as_ref().unwrap();
        let born = campaign.tales.len() > tales;
        let named = born && campaign.tales[tales].subject == thief;
        assert_eq!(world.moment_kind(thief).is_some(), named);
        // Whoever is named, the same dice are thrown; and none when nobody is.
        let after = surprise_stream(&mut world);
        assert_eq!(after != before, born);
        if named {
            assert_eq!(world.moment_kind(thief), Some(MomentKind::Accusation));
            let campaign = world.campaign.as_ref().unwrap();
            assert_eq!(campaign.accuser(tales), owner);
            let kind = MomentKind::Accusation as usize;
            assert_eq!(campaign.choice_totals().asked[kind], 1);
            return;
        }
    }
    panic!("never suspected");
}

/// What came of an accusation, by the words told of it.
const ENDS: [(usize, &str); 4] = [
    (QUIET, ""),
    (DENY, "que le creyó"),
    (DENY, "que no le creyó"),
    (PAY_BACK, "pagó a"),
];

/// A day of gossip that is also the day beliefs fade: the followed adult robbed someone who talks
/// today and has one acquaintance. The streams of rumors and surprises are ahead by `skip`.
fn talk(skip: [u32; 2], followed: bool) -> (World, usize, usize) {
    let (mut world, thief, victim) = scenario();
    for (name, count) in ["campaign.rumor", "campaign.surprises"].iter().zip(skip) {
        let rng = world.rng.stream(name).unwrap();
        for _ in 0..count {
            roll(rng, 1_000);
        }
    }
    let campaign = world.campaign.as_mut().unwrap();
    campaign.day = DAYS_PER_WEEK;
    let owner = campaign.homes[victim].members[0];
    let mine = campaign.lives[thief].household;
    let friend = *world
        .living
        .iter()
        .find(|&&id| {
            let home = campaign.lives[id].household;
            world.people[id].town == world.people[thief].town && home != mine && home != victim
        })
        .unwrap();
    campaign.homes[mine].coins = 5_000;
    campaign.lives[owner].offset = 0;
    campaign.lives[owner].opinions = vec![(friend, 20)];
    // As ready to deny or to pay as anyone can be.
    campaign.lives[thief].traits = [255; 7];
    campaign.lives[thief].values = [255; 10];
    if !followed {
        campaign.followed = None;
    }
    gossip(&mut world, thief, victim, false);
    (world, thief, friend)
}

/// Everything a day of gossip and an answer can touch.
fn whole(world: &World, thief: usize) -> impl PartialEq + std::fmt::Debug {
    let campaign = world.campaign.as_ref().unwrap();
    let opinions: Vec<_> = campaign.lives.iter().map(|l| l.opinions.clone()).collect();
    let texts: Vec<_> = campaign.events().map(|e| e.text.clone()).collect();
    (
        state(world, thief),
        (opinions, texts),
        (campaign.hearsay.clone(), campaign.tales.clone()),
        campaign.rumor_totals(),
        crate::replay::state_digest(world),
    )
}

#[test]
fn an_answer_does_what_a_resident_did_in_the_gossip_of_that_day() {
    // Dice with which the owner suspects the thief and tells a friend, who believes it.
    let rumor = (0..200)
        .find(|&skip| {
            let (world, thief, friend) = talk([skip, 0], true);
            let campaign = world.campaign.as_ref().unwrap();
            world.moment_kind(thief) == Some(MomentKind::Accusation)
                && campaign.belief(friend, 0) > 0
        })
        .expect("a tale told on its first day");
    for (option, end) in ENDS {
        // And dice with which the resident, and the accuser, do this.
        let (dice, resident) = (0..400)
            .map(|dice| (dice, talk([rumor, dice], false).0))
            .find(|(_, world)| {
                let campaign = world.campaign.as_ref().unwrap();
                let last = campaign.events().next_back().unwrap();
                if option == QUIET {
                    last.kind != EventKind::Choice
                } else {
                    last.kind == EventKind::Choice && last.text.contains(end)
                }
            })
            .expect("a resident who does it");
        let (mut player, thief, _) = talk([rumor, dice], true);
        assert!(player.moment(thief).is_some());
        player.answer(thief, Some(option)).unwrap();
        assert_eq!(whole(&player, thief), whole(&resident, thief), "{end}");
    }
}

#[test]
fn the_tales_of_a_day_are_answered_in_the_order_they_were_born() {
    let (mut world, thief, victim) = scenario();
    let mut campaign = world.campaign.take().unwrap();
    let thefts: Vec<_> = (0..12)
        .filter_map(|_| campaign.steal(&world, thief, victim, false, None))
        .collect();
    campaign.weekly_rumors(&mut world, thefts);
    let born = campaign.tales.len();
    let asked: Vec<usize> = campaign
        .moments
        .waiting
        .iter()
        .map(|moment| match moment.about {
            About::Accusation { tale, .. } => tale,
            _ => panic!("only accusations"),
        })
        .collect();
    assert!(asked.len() > 1 && asked.is_sorted(), "{asked:?}");
    // Two dice for each tale, asked or not.
    let (mut fresh, ..) = scenario();
    for _ in 0..2 * born {
        roll(fresh.rng.stream("campaign.surprises").unwrap(), 1_000);
    }
    assert_eq!(surprise_stream(&mut world), surprise_stream(&mut fresh));
}

#[test]
fn the_dice_are_the_same_whoever_is_accused() {
    let thrown = [true, false].map(|named| {
        let mut case = case(true);
        if !named {
            // A child, who is not asked.
            case.world.people[case.suspect].born = case.world.month as i32 - 10 * 12;
        }
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.accused(&mut case.world, case.tale, case.accuser);
        case.world.campaign = Some(campaign);
        assert_eq!(case.world.moment(case.suspect).is_some(), named);
        surprise_stream(&mut case.world)
    });
    assert_eq!(thrown[0], thrown[1]);
}

/// The tale of `case`, believed by so many, told by its accuser to one more; whether the town asks.
fn told_to_one_more(case: &mut Case, believers: u32) -> bool {
    let friend = case.heard[0];
    let tale = case.tale;
    let campaign = case.world.campaign.as_mut().unwrap();
    campaign.hearsay.clear();
    campaign.learn(case.accuser, tale, 100);
    campaign.tales[tale].believers = believers;
    campaign.lives[case.accuser].opinions = vec![(friend, 20)];
    campaign.lives[case.accuser].offset = 1;
    campaign.day = 1;
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.weekly_rumors(&mut case.world, Vec::new());
    assert_eq!(
        campaign.belief(friend, tale) > 0,
        campaign.tales[tale].believers > believers
    );
    let asks = !campaign.moments.waiting.is_empty();
    case.world.campaign = Some(campaign);
    asks
}

#[test]
fn the_fifth_who_believes_it_asks_too() {
    for (believers, taken, level, asks) in [
        (4, TAKEN, 1, true),
        (3, TAKEN, 1, false),
        (5, TAKEN, 1, false),
        // The guards saw the thief: there is nothing to ask.
        (4, 0, 1, false),
        // Games from before.
        (4, TAKEN, 0, false),
    ] {
        let mut case = case(true);
        let friend = case.heard[0];
        case.world.people[friend].born = case.world.month as i32 - 30 * 12;
        let campaign = case.world.campaign.as_mut().unwrap();
        campaign.surprise_level = level;
        campaign.tales[case.tale].taken = taken;
        assert_eq!(
            told_to_one_more(&mut case, believers),
            asks,
            "{believers} {taken} {level}"
        );
        if !asks {
            continue;
        }
        let card = case.world.moment(case.suspect).unwrap();
        for id in [friend, case.accuser] {
            let name = case.world.people[id].name(id);
            assert!(card.situation.contains(&name), "{}", card.situation);
        }
        assert!(card.situation.contains("ha oído"), "{}", card.situation);
        assert!(!card.situation.contains('{'), "{}", card.situation);
        // Whoever draws it is told who asks, not who was robbed.
        let about = case.world.concern(case.suspect);
        let (accuser, coins) = (friend, TAKEN);
        assert_eq!(about, Some(Concern::Accusation { accuser, coins }));
        // A child does not ask.
        let mut child = self::case(true);
        child.world.people[friend].born = child.world.month as i32 - 10 * 12;
        assert!(!told_to_one_more(&mut child, believers));
    }
}

/// Whoever asks is who believes the denial or not; the coins go to the one robbed.
#[test]
fn the_town_is_answered_through_whoever_asks() {
    for option in [DENY, PAY_BACK] {
        for believed in [false, true] {
            let mut player = case(true);
            let [asker, _] = player.heard;
            let mut resident = case(true).alone();
            for case in [&mut player, &mut resident] {
                let moment = Moment {
                    person: case.suspect,
                    usual: option,
                    about: About::Accusation {
                        tale: case.tale,
                        asker,
                        believed,
                    },
                };
                let mut campaign = case.world.campaign.take().unwrap();
                campaign.arise(&mut case.world, moment);
                case.world.campaign = Some(campaign);
            }
            let regard = opinion(&player.world, asker, player.suspect);
            let robbed = |case: &Case| {
                let campaign = case.campaign();
                campaign.homes[campaign.lives[case.accuser].household].coins
            };
            let coins = robbed(&player);
            player.answer(option).unwrap();
            assert_eq!(player.after(), resident.after(), "{option} {believed}");
            if option == PAY_BACK {
                assert_eq!(player.belief(), [0; 3]);
                assert_eq!(robbed(&player), coins + TAKEN);
                continue;
            }
            let held = if believed { 0 } else { 70 };
            assert_eq!(player.belief(), [70, held, 70]);
            let now = opinion(&player.world, asker, player.suspect);
            assert_eq!(now, regard - if believed { 0 } else { 5 });
            let text = &player.campaign().events().next_back().unwrap().text;
            for id in [asker, player.accuser] {
                assert!(text.contains(&player.world.people[id].name(id)), "{text}");
            }
        }
    }
}

/// One asker with two tales about the suspect, on one evening: what they think of the suspect before
/// either answer decides how both are taken.
#[test]
fn two_tales_of_an_evening_are_weighed_before_either_is_answered() {
    // Dice that deny both, the first in vain, and the second believed only by the opinion of
    // before it. A denial in vain costs 5 points, of 4 permille each.
    let ready = || {
        let mut case = case(true);
        let campaign = case.world.campaign.as_mut().unwrap();
        campaign.lives[case.suspect].traits[2] = 255;
        campaign.lives[case.accuser].opinions = vec![(case.suspect, 0)];
        let tale = campaign.tales[case.tale].clone();
        campaign.tales.push(tale);
        campaign.learn(case.accuser, case.tale + 1, 70);
        case
    };
    let mut fresh = ready();
    let rng = fresh.world.rng.stream("campaign.surprises").unwrap();
    let dice: Vec<u64> = (0..60_000).map(|_| roll(rng, 1_000).into()).collect();
    let chance = rules::surprises().accusation.believe_chance(0, true).into();
    let skip = dice
        .windows(4)
        .position(|four| {
            let denied = four[1] < 150 && four[3] < 150;
            denied && four[0] >= chance && (chance - 20..chance).contains(&four[2])
        })
        .expect("such dice");
    for level in [0, 1] {
        let evening = |followed: bool| {
            let mut case = if followed { ready() } else { ready().alone() };
            let rng = case.world.rng.stream("campaign.surprises").unwrap();
            for _ in 0..skip {
                roll(rng, 1_000);
            }
            let mut campaign = case.world.campaign.take().unwrap();
            campaign.surprise_level = level;
            let asked = [case.tale, case.tale + 1].map(|tale| (tale, case.accuser));
            campaign.ask_the_accused(&mut case.world, asked.to_vec());
            case.world.campaign = Some(campaign);
            while followed && case.world.moment(case.suspect).is_some() {
                case.world.answer(case.suspect, None).unwrap();
            }
            let second = case.campaign().belief(case.accuser, case.tale + 1);
            (whole(&case.world, case.suspect), second)
        };
        let [player, resident] = [true, false].map(evening);
        assert_eq!(player.1, 0, "believed");
        // The first rules weighed a resident's second denial after their first.
        assert_eq!(player == resident, level > 0, "level {level}");
    }
}

/// Paying the one who was robbed ends a tale that two people ask about the same evening.
#[test]
fn a_tale_paid_for_is_not_asked_about_again_that_evening() {
    let mut case = case(true).alone();
    let campaign = case.world.campaign.as_mut().unwrap();
    campaign.lives[case.suspect].values = [255; 10];
    campaign.lives[case.suspect].traits[2] = 255;
    let mut both = 0;
    for skip in 0..600 {
        let mut world = case.world.clone();
        let rng = world.rng.stream("campaign.surprises").unwrap();
        for _ in 0..skip {
            roll(rng, 1_000);
        }
        let mut campaign = world.campaign.take().unwrap();
        let asked = [case.accuser, case.heard[0]].map(|asker| (case.tale, asker));
        campaign.ask_the_accused(&mut world, asked.to_vec());
        let paid = campaign.events().position(|e| e.text.contains(" pagó a "));
        if let Some(paid) = paid {
            assert_eq!(paid + 1, campaign.events().count(), "nothing follows");
            both += 1;
        }
    }
    assert!(both > 10, "{both}");
}

/// Without the one who was robbed there is nobody to pay, and nobody asks.
#[test]
fn nobody_asks_for_someone_who_left() {
    let mut case = case(true);
    case.world.people[case.accuser].town ^= 1;
    let campaign = case.campaign();
    let [asker, _] = case.heard;
    assert!(!campaign.accusation_stands(&case.world, case.suspect, case.tale, asker));
}

#[test]
fn without_the_layer_nobody_is_accused() {
    let mut case = case(true);
    let before = surprise_stream(&mut case.world);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.surprises_on = false;
    campaign.accused(&mut case.world, case.tale, case.accuser);
    case.world.campaign = Some(campaign);
    assert!(case.world.moment(case.suspect).is_none());
    assert_eq!(surprise_stream(&mut case.world), before);
}
