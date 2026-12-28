//! A tale put in place by hand about the followed adult, so each answer can be compared with the
//! act it stands for.
use super::super::tests::{opinion, scenario, state};
use super::*;

struct Case {
    world: World,
    suspect: usize,
    accuser: usize,
    /// Two neighbours who heard the tale.
    heard: [usize; 2],
    tale: usize,
}

/// What the accusation of `case` turns on.
const TAKEN: u64 = 100;

/// The followed adult took coins nobody saw missing until now; the owner suspects them, rightly
/// or not, and two neighbours heard so.
fn case(guilty: bool) -> Case {
    let (mut world, suspect, victim) = scenario();
    let mut campaign = world.campaign.take().unwrap();
    let town = world.people[suspect].town;
    let accuser = campaign.homes[victim].members[0];
    let mine = campaign.lives[suspect].household;
    campaign.homes[mine].coins = 5_000;
    let mut others = world.living.iter().copied().filter(|&id| {
        let home = campaign.lives[id].household;
        world.people[id].town == town && home != mine && home != victim
    });
    let heard = [others.next().unwrap(), others.next().unwrap()];
    let thief = if guilty {
        suspect
    } else {
        others.next().unwrap()
    };
    let who = [accuser, suspect];
    let event = campaign.event_add(EventKind::Rumor, Some(town), &who, None, String::new());
    campaign.tales.push(Tale {
        subject: suspect,
        culprit: thief,
        origin: event,
        believers: 0,
        event,
    });
    let tale = campaign.tales.len() - 1;
    for id in [accuser, heard[0], heard[1]] {
        campaign.learn(id, tale, 70);
    }
    world.campaign = Some(campaign);
    Case {
        world,
        suspect,
        accuser,
        heard,
        tale,
    }
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    /// The accusation comes up, character taking `usual`.
    fn accuse(&mut self, believed: bool, usual: usize) {
        let moment = Moment {
            person: self.suspect,
            usual,
            about: About::Accusation {
                tale: self.tale,
                taken: TAKEN,
                believed,
            },
        };
        let mut campaign = self.world.campaign.take().unwrap();
        campaign.arise(&mut self.world, moment);
        self.world.campaign = Some(campaign);
    }

    /// Nobody is followed, so the suspect acts alone.
    fn alone(mut self) -> Self {
        self.world.campaign.as_mut().unwrap().followed = None;
        self
    }

    fn answer(&mut self, option: usize) -> Result<(), &'static str> {
        self.world.answer(self.suspect, Some(option))
    }

    fn belief(&self) -> [u8; 3] {
        [self.accuser, self.heard[0], self.heard[1]].map(|id| self.campaign().belief(id, self.tale))
    }

    fn opinion(&self) -> i8 {
        opinion(&self.world, self.accuser, self.suspect)
    }

    /// Everything an answer can touch, and what is told of it.
    fn after(&self) -> impl PartialEq + std::fmt::Debug {
        let texts: Vec<_> = self.campaign().events().map(|e| e.text.clone()).collect();
        (
            state(&self.world, self.suspect),
            self.belief(),
            self.opinion(),
            texts,
            crate::replay::state_digest(&self.world),
        )
    }
}

fn surprise_stream(world: &mut World) -> [u32; 4] {
    world.rng.stream("campaign.surprises").unwrap().state()
}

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
    assert_eq!(campaign.choice_totals().asked, [0; 8]);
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

#[test]
fn the_dice_are_the_same_whoever_is_accused() {
    let thrown = [true, false].map(|named| {
        let mut case = case(true);
        if !named {
            // A child, who is not asked.
            case.world.people[case.suspect].born = case.world.month as i32 - 10 * 12;
        }
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.accused(&mut case.world, case.tale, TAKEN);
        case.world.campaign = Some(campaign);
        assert_eq!(case.world.moment(case.suspect).is_some(), named);
        surprise_stream(&mut case.world)
    });
    assert_eq!(thrown[0], thrown[1]);
}

#[test]
fn without_the_layer_nobody_is_accused() {
    let mut case = case(true);
    let before = surprise_stream(&mut case.world);
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.surprises_on = false;
    campaign.accused(&mut case.world, case.tale, TAKEN);
    case.world.campaign = Some(campaign);
    assert!(case.world.moment(case.suspect).is_none());
    assert_eq!(surprise_stream(&mut case.world), before);
}

#[test]
fn keeping_quiet_equals_today() {
    let mut worlds = [0, 1, 2].map(|_| case(true));
    // The first is never accused, as today; the second is and keeps quiet; character answers for
    // the third.
    worlds[1].accuse(true, QUIET);
    worlds[1].answer(QUIET).unwrap();
    worlds[2].accuse(true, QUIET);
    worlds[2].world.answer(worlds[2].suspect, None).unwrap();
    for case in &mut worlds {
        for _ in 0..14 {
            case.world.advance_day();
        }
    }
    assert_eq!(worlds[1].after(), worlds[0].after());
    assert_eq!(worlds[2].after(), worlds[0].after());
}

#[test]
fn paying_back_ends_the_tale_for_everyone() {
    let mut case = case(true);
    let coins = case.campaign().total_coins();
    let home = |case: &Case, id: usize| {
        let campaign = case.campaign();
        campaign.homes[campaign.lives[id].household].coins
    };
    let before = [case.suspect, case.accuser].map(|id| home(&case, id));
    let standing = case.campaign().standing(case.suspect);
    case.accuse(false, QUIET);
    case.answer(PAY_BACK).unwrap();
    assert_eq!(case.belief(), [0; 3]);
    assert_eq!(home(&case, case.suspect), before[0] - TAKEN);
    assert_eq!(home(&case, case.accuser), before[1] + TAKEN);
    assert_eq!(case.campaign().total_coins(), coins);
    let after = case.campaign().standing(case.suspect);
    assert_eq!(after, [standing[0], standing[1] - 3]);
    // It is told as following from the suspicion.
    let last = case.campaign().events().next_back().unwrap();
    let rumor = case.campaign().tales[case.tale].event;
    assert_eq!((last.kind, last.cause), (EventKind::Choice, Some(rumor)));
}

#[test]
fn paying_back_without_coin_is_refused() {
    let mut case = case(true);
    case.accuse(true, PAY_BACK);
    let home = case.campaign().lives[case.suspect].household;
    // The coin goes between the question and the answer.
    case.world.campaign.as_mut().unwrap().homes[home].coins = TAKEN - 1;
    let reason = "En casa no hay tantas monedas.";
    let options = case.world.moment(case.suspect).unwrap().options;
    let blocked: Vec<_> = options.iter().map(|option| option.blocked).collect();
    assert_eq!(blocked, [None, None, Some(reason)]);
    let before = case.after();
    let saved = crate::replay::encode(&case.world);
    assert_eq!(case.answer(PAY_BACK), Err(reason));
    assert_eq!(case.after(), before);
    assert_eq!(crate::replay::encode(&case.world), saved, "no order noted");
    assert!(case.world.moment(case.suspect).is_some(), "still waiting");
    // Left to character, who meant to pay, it comes to keeping quiet.
    case.world.answer(case.suspect, None).unwrap();
    assert_eq!(case.after(), before);
    assert!(case.world.moment(case.suspect).is_none());
}

#[test]
fn a_believed_denial_clears_only_the_accuser() {
    let mut case = case(false);
    let before = case.opinion();
    case.accuse(true, QUIET);
    case.answer(DENY).unwrap();
    assert_eq!(case.belief(), [0, 70, 70]);
    assert_eq!(case.opinion(), before);
}

#[test]
fn a_denial_not_believed_costs_the_accusers_opinion() {
    let mut case = case(false);
    let before = case.opinion();
    case.accuse(false, QUIET);
    case.answer(DENY).unwrap();
    assert_eq!(case.belief(), [70; 3]);
    assert_eq!(case.opinion(), before - 5);
}

#[test]
fn the_accuser_dies_and_it_is_withdrawn() {
    let gone: [fn(&mut Case); 3] = [
        |case| {
            let mut campaign = case.world.campaign.take().unwrap();
            campaign.die(&mut case.world, case.accuser, DeathCause::Accident, None);
            case.world.campaign = Some(campaign);
        },
        |case| case.world.people[case.accuser].town ^= 1,
        |case| {
            let campaign = case.world.campaign.as_mut().unwrap();
            campaign.hearsay.remove(&case.accuser);
        },
    ];
    for leave in gone {
        let mut case = case(true);
        case.accuse(true, PAY_BACK);
        assert!(case.world.moment(case.suspect).is_some());
        leave(&mut case);
        assert!(case.world.moment(case.suspect).is_none());
        let year = case.world.year_due(case.suspect);
        assert_eq!(case.world.waiting(), year, "only the year's page may wait");
        let before = case.after();
        assert_eq!(case.answer(PAY_BACK), Err("La ocasión ya pasó."));
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.settle_moments(&mut case.world);
        assert!(campaign.moments.waiting.is_empty());
        case.world.campaign = Some(campaign);
        assert_eq!(case.after(), before);
    }
}

#[test]
fn a_resident_and_a_player_leave_the_same_state() {
    for option in [QUIET, DENY, PAY_BACK] {
        for believed in [false, true] {
            let mut resident = case(true).alone();
            let before = resident.after();
            resident.accuse(believed, option);
            assert_eq!(resident.after() == before, option == QUIET);
            let mut player = case(true);
            player.accuse(believed, QUIET);
            assert_eq!(player.after(), before, "it waits");
            player.answer(option).unwrap();
            assert_eq!(player.after(), resident.after(), "{option} {believed}");
        }
    }
}

#[test]
fn the_card_says_who_and_what_you_know_but_not_what_they_would_believe() {
    for (guilty, truth) in [(true, " Fuiste tú."), (false, " No fuiste tú.")] {
        let shown = [true, false].map(|believed| {
            let mut case = case(guilty);
            case.accuse(believed, if believed { DENY } else { QUIET });
            let card = case.world.moment(case.suspect).unwrap();
            let accuser = case.world.people[case.accuser].name(case.accuser);
            assert!(card.situation.contains(&accuser), "{}", card.situation);
            assert!(card.situation.ends_with(truth), "{}", card.situation);
            assert_eq!(card.options[0].risk, Risk::Medium);
            // The usual answer differs, so only what the moment is about is printed.
            let about = &case.campaign().moments.waiting[0].about;
            (card, format!("{about:?}"))
        });
        assert_eq!(shown[0], shown[1]);
        assert!(shown[0].1.contains("Accusation"));
    }
}

#[test]
fn a_friend_is_believed_more_and_a_lie_less() {
    let chance = |opinion, guilty| {
        rules::surprises()
            .accusation
            .believe_chance(opinion, guilty)
    };
    assert_eq!(chance(0, false), 400);
    assert_eq!(chance(0, true), 200);
    assert_eq!(chance(50, true), 400);
    assert_eq!(chance(100, false), 800);
    assert_eq!(chance(-100, true), 50);
}

#[test]
fn residents_answer_by_temperament() {
    let mut case = case(true);
    let life = &mut case.world.campaign.as_mut().unwrap().lives[case.suspect];
    life.traits = [255; 7];
    life.values = [255; 10];
    let usual =
        |case: &Case, guilty, dice| case.campaign().usual_defence(case.suspect, guilty, dice);
    assert_eq!([0, 149].map(|r| usual(&case, true, r)), [DENY; 2]);
    assert_eq!([150, 209].map(|r| usual(&case, true, r)), [PAY_BACK; 2]);
    assert_eq!(usual(&case, true, 210), QUIET);
    assert_eq!([150, 209].map(|r| usual(&case, false, r)), [QUIET; 2]);
    // The shy and unscrupulous say nothing.
    let life = &mut case.world.campaign.as_mut().unwrap().lives[case.suspect];
    life.traits = [0; 7];
    life.values = [0; 10];
    assert_eq!(usual(&case, true, 0), QUIET);
}
