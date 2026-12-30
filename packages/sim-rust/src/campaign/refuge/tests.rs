use super::*;

/// A home of brothers with nobody else, its town, and three other homes with bread to spare whose
/// keepers are strangers, neither kind nor greedy enough to be asked twice.
struct Case {
    world: World,
    home: usize,
    children: Vec<usize>,
    others: Vec<usize>,
}

fn case(ages: &[i32]) -> Case {
    let options = CampaignOptions {
        refuge: true,
        survival: true,
        ..CampaignOptions::GAME
    };
    let mut world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, options);
    let mut campaign = world.campaign.take().unwrap();
    campaign.survival_day(&mut world);
    let kept: Vec<usize> = campaign
        .active_homes
        .iter()
        .copied()
        .filter(|&home| {
            campaign.homes[home].town == 0 && campaign.homes[home].members.len() >= ages.len()
        })
        .collect();
    let home = kept[0];
    // Only this many live there; the rest go to the next home.
    while campaign.homes[home].members.len() > ages.len() {
        let id = *campaign.homes[home].members.last().unwrap();
        campaign.move_home(id, kept[1]);
    }
    let children = campaign.homes[home].members.clone();
    for (&id, age) in children.iter().zip(ages) {
        world.people[id].born = -age * 12;
        world.people[id].parents = None;
        campaign.lives[id].values[FREEDOM] = 0;
    }
    for life in &mut campaign.lives {
        life.opinions.clear();
        // Greedy, all of them.
        (life.values[0], life.values[6], life.traits[3]) = (90, 10, 10);
    }
    let coins = campaign.homes[home].coins;
    campaign.homes[home].coins = 0;
    campaign.markets[0].firm += coins;
    let rich = |home: &usize| campaign.keeper(&world, *home).is_some();
    let others: Vec<usize> = kept[2..].iter().copied().filter(rich).take(3).collect();
    for &other in &others {
        let need = campaign.bread_cost(other) * 200;
        campaign.markets[0].firm -= need;
        campaign.homes[other].coins += need;
    }
    world.campaign = Some(campaign);
    Case {
        world,
        home,
        children,
        others,
    }
}

impl Case {
    fn campaign(&self) -> &Campaign {
        self.world.campaign.as_ref().unwrap()
    }

    fn keeper(&self, home: usize) -> usize {
        self.campaign().keeper(&self.world, home).unwrap()
    }

    fn kind(&mut self, id: usize) {
        let life = &mut self.world.campaign.as_mut().unwrap().lives[id];
        (life.values[0], life.values[6], life.traits[3]) = (10, 90, 90);
    }

    fn month(&mut self) {
        let mut campaign = self.world.campaign.take().unwrap();
        let whole = campaign.total_coins();
        campaign.shelter(&self.world, None);
        assert_eq!(campaign.total_coins(), whole);
        self.world.campaign = Some(campaign);
    }

    fn lives_in(&self, id: usize) -> usize {
        self.campaign().lives[id].household
    }

    /// Makes `old` a parent of a parent of these children.
    fn grandparent(&mut self, old: usize) {
        let dead = self.world.people.iter().position(|p| p.town != 0).unwrap();
        self.world.people[dead].parents = Some([old, old]);
        self.world.people[dead].died = Some(0);
        for &id in &self.children {
            self.world.people[id].parents = Some([dead, dead]);
        }
    }
}

#[test]
fn a_grandparent_takes_them_all_in_before_a_kind_neighbour() {
    let mut case = case(&[9, 6]);
    let (grandmother, neighbour) = (case.keeper(case.others[1]), case.keeper(case.others[0]));
    case.grandparent(grandmother);
    case.kind(neighbour);
    // Not as greedy as the rest.
    case.world.campaign.as_mut().unwrap().lives[grandmother].values[6] = 60;
    case.month();
    for &id in &case.children {
        assert_eq!(case.lives_in(id), case.others[1]);
        assert!(case.campaign().opinion_of(id, grandmother) > 0);
    }
    assert_eq!(case.campaign().refuge_totals().family, 2);
    let mut told = case.campaign().events();
    assert!(told.any(|event| event.kind == EventKind::Refuge && event.actors[0] == grandmother));
}

#[test]
fn a_greedy_family_refuses_and_a_kind_neighbour_opens_the_door() {
    let mut case = case(&[9]);
    let (grandmother, neighbour) = (case.keeper(case.others[1]), case.keeper(case.others[0]));
    case.grandparent(grandmother);
    let life = &mut case.world.campaign.as_mut().unwrap().lives[grandmother];
    (life.values[0], life.values[6], life.traits[3]) = (100, 0, 0);
    case.kind(neighbour);
    case.month();
    assert_eq!(case.lives_in(case.children[0]), case.others[0]);
    assert_eq!(case.campaign().refuge_totals().neighbours, 1);
}

#[test]
fn nobody_takes_in_whom_they_cannot_feed() {
    let mut case = case(&[11]);
    let neighbour = case.keeper(case.others[0]);
    case.kind(neighbour);
    let campaign = case.world.campaign.as_mut().unwrap();
    let coins = std::mem::take(&mut campaign.homes[case.others[0]].coins);
    campaign.markets[0].firm += coins;
    case.month();
    assert_eq!(case.lives_in(case.children[0]), case.home);
    let mut told = case.campaign().events();
    assert!(told.any(|event| event.kind == EventKind::Refuge && event.actors == case.children));
}

#[test]
fn a_child_too_small_to_be_alone_goes_to_the_home_with_most() {
    let mut case = case(&[6]);
    case.month();
    assert_ne!(case.lives_in(case.children[0]), case.home);
    assert_eq!(case.campaign().refuge_totals().sent, 1);
}

#[test]
fn who_can_find_food_and_loves_being_free_stays_alone() {
    for (free, stays) in [(90, true), (10, false)] {
        let mut case = case(&[14]);
        let (id, neighbour) = (case.children[0], case.keeper(case.others[0]));
        case.kind(neighbour);
        let campaign = case.world.campaign.as_mut().unwrap();
        campaign.lives[id].values[FREEDOM] = free;
        campaign.lives[id].genes = [230; 7];
        campaign.lives[id].hunger = 0;
        campaign.lives[id].condition = None;
        campaign.survival_teach(id, 900);
        case.month();
        assert_eq!(case.lives_in(id) == case.home, stays);
        assert_eq!(case.campaign().refuge_totals().proud, u32::from(stays));
    }
}

#[test]
fn the_player_decides_for_the_life_they_follow() {
    for (choice, stays) in [(Fend::Alone, true), (Fend::TakenIn, false)] {
        let mut case = case(&[11]);
        let (id, neighbour) = (case.children[0], case.keeper(case.others[0]));
        case.kind(neighbour);
        case.world.follow(id).unwrap();
        case.world.fend(id, choice).unwrap();
        case.month();
        assert_eq!(case.lives_in(id) == case.home, stays);
    }
}

#[test]
fn the_poor_old_go_to_their_children() {
    let mut case = case(&[66]);
    let child = case.keeper(case.others[2]);
    let old = case.children[0];
    case.world.people[child].parents = Some([old, old]);
    case.kind(child);
    case.month();
    assert_eq!(case.lives_in(old), case.others[2]);
}

#[test]
fn the_house_pays_the_bread_and_who_pays_follows_who_rules() {
    for group in 0..3 {
        let mut case = case(&[12, 11]);
        let home = case.home;
        let mut campaign = case.world.campaign.take().unwrap();
        campaign.provision.pinned = Some([group; MAX_TOWNS]);
        campaign.refuge.houses[0] = Some(0);
        for &other in &case.others {
            let head = campaign.keeper(&case.world, other).unwrap();
            campaign.lives[head].values[3] = 90;
        }
        let firm = campaign.markets[0].firm;
        campaign.pay_the_house(&case.world, 0, &[home]);
        let paid = campaign.refuge_totals().paid;
        assert!(paid > 0 && campaign.homes[home].coins == paid, "{group}");
        assert_eq!(
            firm - campaign.markets[0].firm,
            if group == 0 { paid } else { 0 }
        );
        assert_eq!(campaign.refuge_wards(), [home]);
    }
}

#[test]
fn the_house_opens_with_the_knowledge_and_closes_without_it() {
    let mut case = case(&[30]);
    case.month();
    assert!(!case.campaign().refuge_house(0));
    let campaign = case.world.campaign.as_mut().unwrap();
    campaign.medicine_tier = rules().medicine;
    let known = discoveries::technique_ids();
    let law = known.iter().position(|id| **id == rules().law).unwrap();
    campaign.discovery.as_mut().unwrap().held[law][0] = Some(0);
    case.month();
    assert!(case.campaign().refuge_house(0) && !case.campaign().refuge_house(1));
    case.world.campaign.as_mut().unwrap().medicine_tier = 0;
    case.month();
    assert!(!case.campaign().refuge_house(0));
}
