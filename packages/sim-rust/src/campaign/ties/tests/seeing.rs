//! Whom the player picks to be seen often.
use super::acts::seat;
use super::*;

impl Case {
    fn see(&mut self, peer: usize, on: bool) -> Result<(), &'static str> {
        self.world.see(self.id, peer, on)
    }

    fn next(&mut self, activity: Activity) -> Option<usize> {
        let mut campaign = self.world.campaign.take().unwrap();
        let next = campaign.picked(&self.world, self.id, activity);
        self.world.campaign = Some(campaign);
        next
    }
}

fn picked(count: usize) -> Case {
    let mut case = seat();
    for at in 0..count {
        let peer = case.others[at];
        case.regard(peer, 10, 10);
        case.see(peer, true).unwrap();
    }
    case
}

/// Spread over three, a year of visits only makes up for what fades: they are won one by one.
#[test]
fn three_are_won_one_by_one_and_a_fourth_is_refused() {
    let mut case = picked(3);
    let [a, b, c] = [case.others[0], case.others[1], case.others[2]];
    case.regard(b, 30, 10);
    assert_eq!(case.next(Activity::Socialize), Some(b));
    case.regard(b, 80, 10);
    assert_eq!(
        case.next(Activity::Socialize),
        Some(a),
        "the first picked of two alike"
    );
    case.regard(a, 90, 10);
    case.regard(c, 85, 10);
    assert_eq!(
        case.next(Activity::Help),
        None,
        "all won: the week is for others"
    );
    case.regard(c, 79, 10);
    assert_eq!(
        case.next(Activity::Help),
        Some(c),
        "until one of them cools"
    );
    assert_eq!(case.next(Activity::Quarrel), None);
    let fourth = case.others[3];
    case.regard(fourth, 10, 10);
    let orders = case.campaign().inputs.len();
    assert!(case.see(fourth, true).is_err());
    let first = case.others[0];
    assert!(case.see(first, true).is_err());
    assert_eq!(case.campaign().inputs.len(), orders);
    case.see(first, false).unwrap();
    case.see(fourth, true).unwrap();
    assert_eq!(
        case.campaign().seeing(),
        [case.others[1], case.others[2], fourth]
    );
}

#[test]
fn the_gone_leave_the_list() {
    let mut case = picked(3);
    let [a, b, c] = [case.others[0], case.others[1], case.others[2]];
    case.world.people[a].died = Some(0);
    case.regard(b, -60, 0);
    assert_eq!(case.next(Activity::Help), Some(c));
    assert_eq!(case.campaign().seeing(), [c]);
    let stranger = case.others[4];
    assert!(case.see(stranger, true).is_err());
    assert!(case.see(a, true).is_err());
}

#[test]
fn a_place_left_by_the_dead_is_free_at_once() {
    let mut case = picked(3);
    let (dead, fourth) = (case.others[0], case.others[3]);
    case.world.people[dead].died = Some(0);
    case.regard(fourth, 10, 10);
    let before = case.campaign().seeing().to_vec();
    assert!(case.see(dead, true).is_err() && case.see(case.id, true).is_err());
    assert_eq!(
        case.campaign().seeing(),
        before,
        "a refused order is not saved"
    );
    case.see(fourth, true).unwrap();
    assert_eq!(
        case.campaign().seeing(),
        [case.others[1], case.others[2], fourth]
    );
}

#[test]
fn without_the_layer_the_year_names_nobody() {
    let mut case = super::acts::seat_with(CampaignOptions {
        choices: true,
        ties: false,
        ..CampaignOptions::GAME
    });
    case.world.lean(case.id, 3, true).unwrap_or(());
    let mut pages = 0;
    for _ in 0..3 * DAYS_PER_YEAR {
        if case.world.year_due(case.id) {
            let page = case.world.year_page(case.id).unwrap();
            assert!(page.last_year.iter().all(|line| !line.contains("Viste")));
            pages += 1;
            case.world.lean(case.id, 3, true).unwrap();
            case.world.begin_year(case.id).unwrap();
        }
        case.world.advance_day();
    }
    assert!(pages > 1);
}

#[test]
fn a_planned_week_goes_to_who_was_picked() {
    let mut case = picked(1);
    let (id, peer) = (case.id, case.others[0]);
    // A whole year, to have the days.
    while !case.world.year_due(id) {
        case.world.advance_day();
    }
    case.regard(peer, 10, 10);
    case.world.lean(id, 3, true).unwrap();
    case.world.begin_year(id).unwrap();
    for _ in 0..DAYS_PER_YEAR / 2 {
        case.world.advance_day();
    }
    let visits = case.campaign().ties.seat.visits.clone();
    let most = visits.iter().max_by_key(|(_, times)| **times).unwrap();
    assert_eq!((*most.0, *most.1 >= 2), (peer, true), "{visits:?}");
}

/// Picking someone throws no dice: the streams of the island stand where they did.
#[test]
fn picking_someone_moves_no_dice() {
    let mut case = seat();
    let peer = case.others[0];
    case.regard(peer, 10, 10);
    let mut without = case.world.clone();
    case.see(peer, true).unwrap();
    for _ in 0..DAYS_PER_WEEK {
        case.world.advance_day();
        without.advance_day();
    }
    assert_eq!(case.world.rng.export_states(), without.rng.export_states());
}

#[test]
fn another_seat_starts_with_nobody_picked() {
    let mut case = picked(2);
    let other = case.others[5];
    case.world.follow(other).unwrap();
    assert!(case.campaign().seeing().is_empty());
}
