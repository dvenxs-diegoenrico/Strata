//! A tale put in place by hand about the followed adult, so each answer can be compared with the
//! act it stands for.
use super::super::tests::{opinion, scenario, state};
use super::*;

mod gossip;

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
        taken: TAKEN,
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
                asker: self.accuser,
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

/// The accuser moves in with the suspect.
fn share_home(case: &mut Case) {
    let campaign = case.world.campaign.as_mut().unwrap();
    let old = campaign.lives[case.accuser].household;
    let home = campaign.lives[case.suspect].household;
    campaign.homes[old].members.retain(|&id| id != case.accuser);
    campaign.homes[home].members.push(case.accuser);
    campaign.lives[case.accuser].household = home;
}

#[test]
fn nobody_answers_to_someone_of_their_own_home() {
    // The outgoing deny most, so in as many throws some would.
    let thrown = [true, false].map(|together| {
        let mut case = case(true);
        case.world.campaign.as_mut().unwrap().lives[case.suspect].traits[2] = 255;
        if together {
            share_home(&mut case);
        }
        let mut case = case.alone();
        let before = case.after();
        for _ in 0..40 {
            let mut campaign = case.world.campaign.take().unwrap();
            campaign.accused(&mut case.world, case.tale, case.accuser);
            campaign.followed = Some(case.suspect);
            campaign.accused(&mut case.world, case.tale, case.accuser);
            assert_eq!(campaign.moments.waiting.is_empty(), together);
            campaign.moments.waiting.clear();
            campaign.followed = None;
            case.world.campaign = Some(campaign);
            if case.belief()[0] == 0 {
                break;
            }
        }
        assert_eq!(case.after() == before, together);
        case
    });
    // The dice are thrown all the same.
    let [mut together, _] = thrown;
    let (mut fresh, ..) = scenario();
    for _ in 0..160 {
        let own = fresh.rng.stream("campaign.surprises").unwrap();
        roll(own, 1_000);
    }
    assert_eq!(
        surprise_stream(&mut together.world),
        surprise_stream(&mut fresh)
    );
}

#[test]
fn no_later_fall_is_blamed_on_the_answer() {
    for (option, believed) in [(DENY, true), (DENY, false), (PAY_BACK, false)] {
        for payer in [true, false] {
            let mut case = case(true);
            let who = if payer { case.suspect } else { case.accuser };
            let mut campaign = case.world.campaign.take().unwrap();
            let town = Some(case.world.people[who].town);
            // Something they did before that anybody could hold against them.
            let old = campaign.event_add(EventKind::Choice, town, &[who], None, String::new());
            let job = Job {
                track: 0,
                rank: 3,
                skill: 0,
                since: 0,
            };
            campaign.jobs.insert(who, job);
            campaign.shift_standing(who, [0, -40]);
            case.world.campaign = Some(campaign);
            case.accuse(believed, QUIET);
            case.answer(option).unwrap();
            let mut campaign = case.world.campaign.take().unwrap();
            campaign.monthly_careers(&mut case.world);
            let fall = campaign
                .events()
                .find(|event| event.actors[..] == [who] && event.text.contains("confianza"))
                .expect("they lose the rank");
            assert_eq!(fall.cause, Some(old), "{option} {believed} {payer}");
        }
    }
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
    let gone: [fn(&mut Case); 4] = [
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
        share_home,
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
            // Paying says it was them: the town thinks less of them, and the card does not say how much.
            assert_eq!(card.options[2].cost, "−100 monedas de tu casa, y mala fama");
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
