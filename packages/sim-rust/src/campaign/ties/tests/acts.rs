//! The acts: when each can be done, what it moves, and the days it takes.
use super::*;
use crate::replay;

/// The same with the person followed and their year begun.
pub(super) fn seat() -> Case {
    seat_with(CampaignOptions {
        ties: true,
        choices: true,
        ..CampaignOptions::GAME
    })
}

pub(super) fn seat_with(options: CampaignOptions) -> Case {
    let mut case = case_with(options);
    case.world.follow(case.id).unwrap();
    case.world.begin_year(case.id).unwrap();
    case
}

impl Case {
    fn talk(&mut self, peer: usize, act: Act) -> Result<(), &'static str> {
        self.world.talk(self.id, peer, act)
    }

    fn theirs(&self, peer: usize) -> i8 {
        self.campaign().opinion_of(peer, self.id)
    }

    fn mine(&self, peer: usize) -> i8 {
        self.campaign().opinion_of(self.id, peer)
    }

    fn coins(&self, id: usize) -> u64 {
        let campaign = self.campaign();
        campaign.homes[campaign.lives[id].household].coins
    }

    fn set_coins(&mut self, id: usize, coins: u64) {
        let campaign = self.edit();
        let home = campaign.lives[id].household;
        campaign.homes[home].coins = coins;
    }

    fn left(&self) -> u32 {
        self.world.year_page(self.id).unwrap().left_days
    }

    fn single(&mut self, id: usize, female: bool) {
        self.world.people[id].partner = None;
        self.world.people[id].female = female;
    }
}

#[test]
fn a_talk_brings_both_closer_and_takes_a_week_of_the_year() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    let left = case.left();
    case.talk(peer, Act::Talk).unwrap();
    assert_eq!((case.theirs(peer), case.mine(peer)), (16, 13));
    assert_eq!(case.left(), left - DAYS_PER_WEEK);
    let page = case.world.year_page(case.id).unwrap();
    assert_eq!(page.days_left(0), Some(page.left_days));
}

#[test]
fn only_who_trusts_you_is_confided_in() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 29, 60);
    assert!(case.talk(peer, Act::Confide).is_err());
    case.regard(peer, 30, 10);
    case.talk(peer, Act::Confide).unwrap();
    assert_eq!((case.theirs(peer), case.mine(peer)), (39, 16));
}

#[test]
fn only_who_has_a_trouble_is_comforted_and_once_a_season() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    assert!(case.talk(peer, Act::Comfort).is_err());
    case.edit().lives[peer].condition = Some(Condition::Fever);
    case.talk(peer, Act::Comfort).unwrap();
    assert_eq!((case.theirs(peer), case.mine(peer)), (22, 14));
    let event = case.campaign().events().last().unwrap();
    assert_eq!(event.kind, EventKind::Talk);
    assert_eq!(event.actors, [case.id, peer]);
    case.edit().ties.seat.met.clear();
    assert!(case.talk(peer, Act::Comfort).is_err());
}

#[test]
fn a_death_in_the_family_is_a_trouble_for_ninety_days() {
    let mut case = seat();
    let campaign = case.campaign();
    let of = |id: usize| campaign.homes[campaign.lives[id].household].members.clone();
    let peer = *case.others.iter().find(|&&id| of(id).len() > 1).unwrap();
    let dead = *of(peer).iter().find(|&&id| id != peer).unwrap();
    let mut campaign = case.world.campaign.take().unwrap();
    campaign.die(&mut case.world, dead, DeathCause::OldAge, None);
    case.world.campaign = Some(campaign);
    let death = case.campaign().events().last().unwrap().id;
    assert_eq!(case.campaign().trouble(peer), Some(Some(death)));
    case.edit().day += 89;
    assert!(case.campaign().trouble(peer).is_some());
    case.edit().day += 1;
    assert!(case.campaign().trouble(peer).is_none());
}

#[test]
fn a_gift_moves_the_coins_of_a_helping_hand() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 0, 0);
    case.set_coins(case.id, 1_000);
    let (before, total) = (case.coins(peer), case.campaign().total_coins());
    case.talk(peer, Act::Gift).unwrap();
    assert_eq!(case.coins(case.id), 950);
    assert_eq!(case.coins(peer), before + 50);
    assert_eq!(case.campaign().total_coins(), total);
    assert_eq!((case.theirs(peer), case.mine(peer)), (12, 6));
    let other = case.others[1];
    case.regard(other, 0, 0);
    case.set_coins(case.id, 100);
    assert!(case.talk(other, Act::Gift).is_err());
}

#[test]
fn coin_is_asked_only_for_bread() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 80, 80);
    assert!(case.talk(peer, Act::AskCoin).is_err());
    case.set_coins(case.id, 0);
    case.set_coins(peer, 100_000);
    let id = case.id;
    case.edit().lives[id].hunger = 30;
    case.edit().lives[id].unfed_unaffordable = 5;
    let total = case.campaign().total_coins();
    case.talk(peer, Act::AskCoin).unwrap();
    assert_eq!(case.campaign().total_coins(), total);
    assert_eq!(case.coins(id) + case.coins(peer), 100_000);
    // Whoever thinks nothing of them gives nothing.
    let other = case.others[1];
    case.regard(other, 0, 80);
    case.set_coins(other, 100_000);
    let had = case.coins(id);
    case.talk(other, Act::AskCoin).unwrap();
    assert_eq!(case.coins(id), had);
}

/// The rules of a life that decides, surprises included.
const DECIDES: CampaignOptions = CampaignOptions {
    ties: true,
    choices: true,
    surprises: true,
    ..CampaignOptions::GAME
};

/// A home without bread or coin asking, one after another, neighbours who think the world of them.
/// Each holds twice the bread of three days, so three days is what they can spare.
fn asked_for_bread(options: CampaignOptions, owes: bool) -> (u64, Vec<(u64, u64)>) {
    let first = seat_with(options);
    let id = first.id;
    let home = first.campaign().lives[id].household;
    let day = first.campaign().day_cost(home, &first.world);
    let ask = |&peer: &usize| {
        let mut case = Case {
            world: first.world.clone(),
            others: Vec::new(),
            id,
        };
        case.regard(peer, 80, 80);
        case.set_coins(id, 0);
        case.set_coins(peer, 6 * day);
        let campaign = case.edit();
        campaign.lives[id].hunger = 30;
        campaign.lives[id].unfed_unaffordable = 5;
        if owes {
            let terms = crate::campaign::cards::neighbour_loan();
            campaign.owe(id, peer, 10, 0, terms);
        }
        case.talk(peer, Act::AskCoin).unwrap();
        let owed = case.campaign().obligations.get(&id);
        (case.coins(id), owed.map_or(0, |debt| debt.amount))
    };
    (day, first.others.iter().take(40).map(ask).collect())
}

#[test]
fn a_neighbour_gives_the_days_of_bread_they_can_spare() {
    let (day, told) = asked_for_bread(DECIDES, false);
    assert!(told.iter().any(|(got, _)| *got > 0), "{told:?}");
    assert!(
        told.iter().all(|(got, _)| [0, 3 * day].contains(got)),
        "{told:?}"
    );
}

#[test]
fn a_home_in_debt_can_ask_and_is_given_or_refused_but_never_lent() {
    let (_, told) = asked_for_bread(DECIDES, true);
    assert!(told.iter().any(|(got, _)| *got > 0), "{told:?}");
    assert!(told.iter().all(|(_, owed)| *owed == told[0].1), "{told:?}");
}

#[test]
fn whoever_is_the_fifth_to_believe_a_tale_told_by_the_seat_asks_about_it() {
    // Most keep quiet, which nothing tells: among forty outgoing people somebody denies it.
    let first = seat_with(DECIDES);
    let answered = |believers: u32| {
        (2..42).any(|place| {
            let thief = first.others[place];
            let mut case = Case {
                world: first.world.clone(),
                others: Vec::new(),
                id: first.id,
            };
            let (peer, robbed) = (first.others[0], first.others[1]);
            // Other dice for each.
            let own = case.world.rng.stream("campaign.surprises").unwrap();
            for _ in 0..place {
                roll(own, 1_000);
            }
            case.regard(peer, 10, 10);
            let campaign = case.edit();
            campaign.lives[thief].traits[2] = 255;
            let who = [robbed];
            let event = campaign.event_add(EventKind::Crime, Some(TOWN), &who, None, String::new());
            campaign.tales.push(Tale {
                subject: thief,
                culprit: thief,
                origin: 0,
                believers,
                event,
                taken: 100,
            });
            campaign.learn(first.id, 0, 100);
            let before = case.campaign().events().count();
            case.talk(peer, Act::Gossip).unwrap();
            let mut news = case.campaign().events().skip(before);
            news.any(|event| event.kind == EventKind::Choice && event.actors == [thief, peer])
        })
    };
    assert!(answered(3));
    assert!(!answered(2), "four believe it: nobody asks yet");
}

#[test]
fn a_wedding_takes_courting_and_affection() {
    let mut case = seat();
    let id = case.id;
    let ages =
        |a: usize, b: usize, w: &World| w.people[a].age(0).abs_diff(w.people[b].age(0)) <= 12;
    let near = |&&o: &&usize| ages(id, o, &case.world) && !related(id, o, &case.world.people);
    let peer = *case.others.iter().find(near).unwrap();
    case.regard(peer, 60, 60);
    assert!(case.talk(peer, Act::Court).is_err() || case.world.people[id].partner.is_none());
    case.single(id, false);
    case.single(peer, true);
    case.edit().ties = Default::default();
    case.edit().ties.on = true;
    assert!(case.talk(peer, Act::Propose).is_err());
    for _ in 0..3 {
        case.edit().ties.seat.met.clear();
        case.talk(peer, Act::Court).unwrap();
    }
    case.edit().ties.seat.met.clear();
    case.regard(peer, 49, 60);
    assert!(case.talk(peer, Act::Propose).is_err());
    case.regard(peer, 50, 60);
    case.edit().ties.seat.owed = 0;
    case.talk(peer, Act::Propose).unwrap();
    // Almost everyone says yes; whatever they say, nothing is asked twice on the same day.
    let married = case.world.people[id].partner == Some(peer);
    let told = &case.campaign().events().last().unwrap().text;
    assert!(
        married || told.contains("esperar") || told.contains("no quiso"),
        "{told}"
    );
    assert!(case.talk(peer, Act::Propose).is_err());
}

#[test]
fn a_rival_only_takes_an_argument() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, -50, 0);
    assert_eq!(case.talk(peer, Act::Talk), Err("No quiere verte."));
    assert_eq!(case.talk(peer, Act::Gift), Err("No quiere verte."));
    case.talk(peer, Act::Argue).unwrap();
    assert_eq!((case.theirs(peer), case.mine(peer)), (-64, -7));
}

#[test]
fn a_tale_never_heard_cannot_be_told() {
    let mut case = seat();
    let (peer, thief) = (case.others[0], case.others[1]);
    case.regard(peer, 10, 10);
    assert!(case.talk(peer, Act::Gossip).is_err());
    let id = case.id;
    let campaign = case.edit();
    campaign.tales.push(Tale {
        subject: thief,
        culprit: thief,
        origin: 0,
        believers: 0,
        event: 0,
        taken: 0,
    });
    campaign.learn(id, 0, 100);
    // Nobody is told a tale about themselves.
    case.regard(thief, 10, 10);
    assert!(case.talk(thief, Act::Gossip).is_err());
    case.talk(peer, Act::Gossip).unwrap();
    assert_eq!(case.campaign().belief(peer, 0), 70);
    assert!(case.campaign().opinion_of(peer, thief) < 0);
    case.edit().ties.seat.met.clear();
    assert!(
        case.talk(peer, Act::Gossip).is_err(),
        "they know it already"
    );
}

#[test]
fn at_home_people_talk_comfort_and_argue() {
    let mut case = seat();
    let campaign = case.campaign();
    let home = &campaign.homes[campaign.lives[case.id].household];
    let grown = |&&id: &&usize| id != case.id && case.world.people[id].age(0) >= 5;
    let own = *home.members.iter().find(grown).unwrap();
    assert!(case.talk(own, Act::Gift).is_err());
    assert!(case.talk(own, Act::Court).is_err());
    case.talk(own, Act::Talk).unwrap();
}

#[test]
fn the_same_person_tires_of_you() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    case.talk(peer, Act::Talk).unwrap();
    let orders = case.campaign().inputs.len();
    assert_eq!(
        case.talk(peer, Act::Talk),
        Err("Esta semana ya le diste un rato.")
    );
    assert_eq!(case.campaign().inputs.len(), orders);
    for _ in 0..DAYS_PER_WEEK {
        case.world.advance_day();
    }
    case.talk(peer, Act::Talk).unwrap();
}

#[test]
fn four_weeks_can_be_owed_and_no_more() {
    let mut case = seat();
    for at in 0..5 {
        let peer = case.others[at];
        case.regard(peer, 10, 10);
        assert_eq!(case.talk(peer, Act::Talk).is_ok(), at < 4, "{at}");
    }
}

#[test]
fn the_dead_the_gone_and_strangers_cannot_be_visited() {
    let mut case = seat();
    let [a, b, c] = [case.others[0], case.others[1], case.others[2]];
    case.regard(a, 10, 10);
    case.regard(b, 10, 10);
    case.world.people[a].died = Some(0);
    case.world.people[b].town = 1;
    let (left, orders) = (case.left(), case.campaign().inputs.len());
    for peer in [a, b, c, case.id, usize::MAX] {
        assert!(case.talk(peer, Act::Talk).is_err(), "{peer}");
    }
    assert_eq!((case.left(), case.campaign().inputs.len()), (left, orders));
}

#[test]
fn an_act_takes_the_next_free_week() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    case.talk(peer, Act::Talk).unwrap();
    let (id, owed) = (case.id, |case: &Case| case.campaign().ties.seat.owed);
    // A sick week does not pay for a visit.
    case.edit().lives[id].condition = Some(Condition::Fever);
    case.edit().lives[id].illness_until = 10_000;
    for _ in 0..DAYS_PER_WEEK {
        case.world.advance_day();
    }
    assert_eq!(owed(&case), 1);
    case.edit().lives[id].condition = None;
    case.edit().lives[id].hunger = 0;
    let known = case.campaign().lives[id].opinions.len();
    for _ in 0..DAYS_PER_WEEK {
        case.world.advance_day();
    }
    assert_eq!(owed(&case), 0);
    assert!(!case.campaign().lives[id].activity.works());
    assert_eq!(case.campaign().lives[id].opinions.len(), known);
}

/// What a resident does in their week and what the player orders leave the same behind.
#[test]
fn the_same_act_leaves_the_same_state() {
    for act in [Act::Talk, Act::Confide, Act::Comfort, Act::Gift, Act::Argue] {
        let mut case = seat();
        let peer = case.others[0];
        let fond = if act == Act::Talk { 40 } else { 60 };
        case.regard(peer, fond, 60);
        case.set_coins(case.id, 5_000);
        case.edit().lives[peer].condition = (act == Act::Comfort).then_some(Condition::Fever);
        let mut alone = case.world.clone();
        let mut campaign = alone.campaign.take().unwrap();
        let does = act.activity();
        assert_eq!(campaign.week_act(&alone, case.id, does, peer), Some(act));
        campaign.gain(case.id, peer, act);
        campaign.after(&alone, case.id, peer, act, None);
        case.talk(peer, act).unwrap();
        let after = case.campaign();
        assert_eq!(after.lives[case.id].needs, campaign.lives[case.id].needs);
        assert_eq!(after.lives[case.id].mood, campaign.lives[case.id].mood);
        for id in [case.id, peer] {
            assert_eq!(after.lives[id].opinions, campaign.lives[id].opinions);
        }
        for (a, b) in after.homes.iter().zip(&campaign.homes) {
            assert_eq!(a.coins, b.coins);
        }
    }
}

/// Years of doing whatever can be done, with every month's coin counted, and the same again from
/// the save.
#[test]
fn acts_replay_and_keep_every_coin() {
    let mut case = seat();
    let total = case.campaign().total_coins();
    let mut done = [0; Act::ALL.len()];
    for day in 0..4 * DAYS_PER_YEAR {
        if case.world.people[case.id].died.is_some() {
            break;
        }
        if case.world.year_due(case.id) {
            case.world.begin_year(case.id).unwrap();
        }
        let act = Act::ALL[day as usize % Act::ALL.len()];
        let known = case.campaign().lives[case.id].opinions.clone();
        for (peer, _) in known {
            done[act as usize] += u32::from(case.talk(peer, act).is_ok());
        }
        case.world.advance_day();
        assert_eq!(case.campaign().total_coins(), total, "day {day}");
    }
    assert!(
        done[Act::Talk as usize] > 5 && done[Act::Argue as usize] > 5,
        "{done:?}"
    );
    let bytes = replay::encode(&case.world);
    let (back, fidelity) = replay::restore_checked(&bytes).unwrap();
    assert_eq!(fidelity, replay::Fidelity::Verified);
    let there = back.campaign().unwrap();
    assert!(case.campaign().events().eq(there.events()));
    assert_eq!(case.campaign().ties, there.ties);
}

#[test]
fn without_the_layer_or_its_seat_no_order_is_taken() {
    // Without a seat there is none of what asks its life anything: any of them would bring it back.
    let options = CampaignOptions {
        ties: true,
        choices: false,
        surprises: false,
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        ..CampaignOptions::GAME
    };
    let without = CampaignOptions {
        choices: true,
        ties: false,
        ..CampaignOptions::GAME
    };
    for options in [options, without] {
        let mut case = case_with(options);
        case.world.follow(case.id).unwrap();
        let _ = case.world.begin_year(case.id);
        let peer = case.others[0];
        case.regard(peer, 10, 10);
        let orders = case.campaign().inputs.len();
        assert!(case.talk(peer, Act::Talk).is_err());
        assert_eq!(case.campaign().inputs.len(), orders);
    }
}

/// The game stands still while something waits, but its pages can still be opened.
#[test]
fn nothing_is_done_with_anyone_while_an_answer_waits() {
    let mut case = seat();
    let (friend, other) = (case.others[0], case.others[1]);
    case.regard(friend, 60, 10);
    case.regard(other, 10, 10);
    case.edit().lives[friend].condition = Some(Condition::Fever);
    case.edit().lives[friend].illness_until = 10_000;
    let mut campaign = case.world.campaign.take().unwrap();
    assert!(campaign.comes_to(&case.world, friend, case.id, Activity::Socialize));
    campaign.daily_visits(&mut case.world);
    case.world.campaign = Some(campaign);
    assert!(case.world.moment(case.id).is_some());
    let orders = case.campaign().inputs.len();
    for peer in [friend, other] {
        assert_eq!(
            case.talk(peer, Act::Talk),
            Err("Antes tienes algo que responder.")
        );
    }
    assert!(case.talk(friend, Act::Comfort).is_err());
    assert_eq!(case.campaign().inputs.len(), orders);
    let known = case.world.people_known(case.id);
    let shown = known.iter().flat_map(|known| &known.acts);
    assert!(shown.clone().count() > 0 && shown.clone().all(|(_, why)| why.is_some()));
    case.world.answer(case.id, Some(0)).unwrap();
    case.talk(other, Act::Talk).unwrap();
}

#[test]
fn one_coin_is_told_as_one() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    case.set_coins(case.id, 101);
    case.talk(peer, Act::Gift).unwrap();
    let text = &case.campaign().events().last().unwrap().text;
    assert!(
        text.contains("1 moneda") && !text.contains("monedas"),
        "{text}"
    );
}

#[test]
fn a_friendship_made_by_comforting_points_at_it() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 45, 45);
    case.edit().lives[peer].condition = Some(Condition::Fever);
    case.talk(peer, Act::Comfort).unwrap();
    let mut told = case.campaign().events();
    let comfort = told.find(|event| event.kind == EventKind::Talk).unwrap().id;
    let friends = told.find(|event| event.text.contains("amistad")).unwrap();
    assert_eq!(friends.cause, Some(comfort));
}
