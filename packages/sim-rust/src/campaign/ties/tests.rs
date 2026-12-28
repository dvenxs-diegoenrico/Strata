use super::*;

mod acts;
mod seeing;
mod view;

pub(super) const TOWN: usize = 0;

pub(super) struct Case {
    pub world: World,
    pub id: usize,
    /// Adults of other homes of the same town, in ascending id.
    pub others: Vec<usize>,
}

/// A game on its first day where nobody thinks anything of anybody.
pub(super) fn case_with(options: CampaignOptions) -> Case {
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    let campaign = world.campaign.as_mut().unwrap();
    for life in &mut campaign.lives {
        life.opinions.clear();
    }
    let adult = |id: &usize| {
        let person = &world.people[*id];
        person.town == TOWN && (20..50).contains(&person.age(0))
    };
    let adults: Vec<usize> = world.living.iter().copied().filter(adult).collect();
    let id = adults[0];
    let campaign = world.campaign.as_ref().unwrap();
    let home = |id: usize| campaign.lives[id].household;
    let others = adults.iter().copied().filter(|&o| home(o) != home(id));
    let others = others.collect();
    Case { world, id, others }
}

pub(super) fn case() -> Case {
    case_with(CampaignOptions {
        ties: true,
        ..CampaignOptions::GAME
    })
}

impl Case {
    pub fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    pub fn edit(&mut self) -> &mut Campaign {
        self.world.campaign.as_mut().unwrap()
    }

    /// What `peer` thinks of the person, and the person of them.
    pub fn regard(&mut self, peer: usize, theirs: i8, own: i8) {
        let id = self.id;
        for (of, about, value) in [(peer, id, theirs), (id, peer, own)] {
            let opinions = &mut self.edit().lives[of].opinions;
            opinions.retain(|(known, _)| *known != about);
            opinions.push((about, value));
        }
    }

    fn closest(&self, activity: Activity) -> Option<usize> {
        self.campaign()
            .closest(&self.world.people, self.id, activity)
    }
}

#[test]
fn a_visit_goes_to_the_closest_until_they_are_a_friend() {
    let mut case = case();
    let [a, b, c] = [case.others[0], case.others[1], case.others[2]];
    case.regard(a, 10, 90);
    case.regard(b, 60, 5);
    case.regard(c, 30, 5);
    assert_eq!(case.closest(Activity::Socialize), Some(b));
    assert_eq!(case.closest(Activity::Help), Some(b));
    case.regard(b, 79, 5);
    assert_eq!(case.closest(Activity::Socialize), Some(b));
    // A friend for good: now the next.
    case.regard(b, 80, 5);
    assert_eq!(case.closest(Activity::Socialize), Some(c));
}

#[test]
fn with_only_friends_the_one_who_cools_is_visited() {
    let mut case = case();
    let [a, b] = [case.others[0], case.others[1]];
    case.regard(a, 95, 50);
    case.regard(b, 85, 50);
    assert_eq!(case.closest(Activity::Socialize), Some(b));
    case.regard(a, 85, 50);
    assert_eq!(case.closest(Activity::Socialize), Some(a.min(b)));
}

#[test]
fn nobody_visits_a_rival() {
    let mut case = case();
    let [a, b] = [case.others[0], case.others[1]];
    case.regard(a, 20, -50);
    case.regard(b, -50, 20);
    assert_eq!(case.closest(Activity::Socialize), None);
    case.regard(a, 20, -49);
    assert_eq!(case.closest(Activity::Socialize), Some(a));
}

#[test]
fn a_quarrel_goes_to_whoever_is_liked_least() {
    let mut case = case();
    let [a, b] = [case.others[0], case.others[1]];
    case.regard(a, 90, -5);
    case.regard(b, 0, -40);
    assert_eq!(case.closest(Activity::Quarrel), Some(b));
}

#[test]
fn someone_with_nobody_in_town_keeps_company_at_home() {
    let mut case = case();
    let (id, home) = (case.id, case.campaign().lives[case.id].household);
    let spouse = case.world.people.iter().position(|p| p.partner == Some(id));
    let family = &case.campaign().homes[home].members;
    assert!(family.len() > 1 && spouse.is_none_or(|peer| family.contains(&peer)));
    let at_home = case.campaign().at_home(&case.world.people, id).unwrap();
    assert!(case.campaign().homes[home].members.contains(&at_home) && at_home != id);
    let alone = [id];
    let rng = case.world.rng.stream("campaign.seat").unwrap();
    let campaign = case.world.campaign.as_ref().unwrap();
    let people = &case.world.people;
    let mut found = |activity| campaign.neighbour(people, &alone, id, activity, rng);
    assert_eq!(found(Activity::Socialize), Some(at_home));
    assert_eq!(found(Activity::Quarrel), None);
    assert_eq!(found(Activity::Help), None);
}

#[test]
fn the_dead_and_the_gone_are_not_visited() {
    let mut case = case();
    let [a, b] = [case.others[0], case.others[1]];
    case.regard(a, 60, 60);
    case.regard(b, 50, 50);
    case.world.people[a].died = Some(0);
    case.world.people[b].town = 1;
    assert_eq!(case.closest(Activity::Socialize), None);
}

/// What is left of an opinion after two weekly turns.
fn after_two_turns(theirs: i8) -> i8 {
    let mut case = case();
    let (id, peer) = (case.id, case.others[0]);
    case.regard(peer, 0, theirs);
    let kept = |case: &Case| {
        let mut opinions = case.campaign().lives[id].opinions.iter();
        opinions.find(|(o, _)| *o == peer).unwrap().1
    };
    let mut world = case.world.clone();
    let mut campaign = world.campaign.take().unwrap();
    for day in [7, 14] {
        campaign.day = day;
        campaign.fade_opinions(id);
    }
    world.campaign = Some(campaign);
    case.world = world;
    kept(&case)
}

#[test]
fn warmth_fades_at_half_the_pace_and_a_grudge_as_before() {
    assert_eq!(after_two_turns(30), 29);
    assert_eq!(after_two_turns(-30), -28);
}

#[test]
fn friends_marry_first() {
    let mut case = case();
    let [a, b] = [case.others[0], case.others[1]];
    case.regard(b, 50, 50);
    assert_eq!(
        case.campaign().sweetheart(case.id, &[a, b], |_| true),
        Some(1)
    );
    assert_eq!(
        case.campaign().sweetheart(case.id, &[a, b], |_| false),
        None
    );
    case.regard(b, 50, 49);
    assert_eq!(case.campaign().sweetheart(case.id, &[a, b], |_| true), None);
}

/// People go out of their way for those they know: after some years more of them have a friend.
#[test]
fn friendships_last_longer_in_a_whole_town() {
    let friends = |ties: bool| {
        let mut world = World::new_seeded_campaign(
            3,
            1_100,
            Difficulty::Gentle,
            CampaignOptions {
                ties,
                ..CampaignOptions::GAME
            },
        );
        for _ in 0..12 * DAYS_PER_YEAR {
            world.advance_day();
        }
        let campaign = world.campaign.as_ref().unwrap();
        let fond = |id: usize| campaign.lives[id].opinions.iter().filter(|(_, o)| *o >= 50);
        let count: usize = world.living.iter().map(|&id| fond(id).count()).sum();
        count * 100 / world.living.len()
    };
    let (with, without) = (friends(true), friends(false));
    assert!(with > without * 2, "{with} against {without} per hundred");
}
