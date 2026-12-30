//! What being left alone, being taken in and going without bread leave in people, told as their own
//! layers tell it (`refuge.rs`, `survival/tell.rs`). Nobody is held to account who had no part.
use super::stress::feel;
use super::view::{name, view};
use super::*;

/// A home of the first town with nobody but these ages, brothers of nobody else, without a coin; who
/// rules the town, whom everybody would blame for anything; and a home that could keep them all.
struct Case {
    world: World,
    left: Vec<usize>,
    keeper: usize,
}

fn case(ages: &[i32]) -> Case {
    let mut world = island(1_100);
    let ruler = *neighbours(&world, 0, 9).last().unwrap();
    seat(&mut world, 0, ruler);
    let campaign = campaign(&mut world);
    let homes: Vec<usize> = (campaign.active_homes.iter().copied())
        .filter(|&home| {
            let members = &campaign.homes[home].members;
            campaign.homes[home].town == 0
                && members.len() >= ages.len()
                && !members.contains(&ruler)
        })
        .collect();
    let (home, next, rich) = (homes[0], homes[1], homes[2]);
    while campaign.homes[home].members.len() > ages.len() {
        let id = *campaign.homes[home].members.last().unwrap();
        campaign.move_home(id, next);
    }
    let left = campaign.homes[home].members.clone();
    let coins = std::mem::take(&mut campaign.homes[home].coins);
    campaign.homes[rich].coins += coins + std::mem::take(&mut campaign.markets[0].firm);
    for life in &mut campaign.lives {
        // Nobody opens their door to a stranger, nor would rather be alone.
        (life.values[0], life.values[6], life.traits[3]) = (90, 10, 10);
        life.values[4] = 0;
    }
    for mind in &mut campaign.psyche.minds {
        mind.character[Disposition::Trust as usize] = 0;
        mind.character[Disposition::Resilience as usize] = 100;
    }
    for (&id, &age) in left.iter().zip(ages) {
        aged(&mut world, id, age);
        world.people[id].parents = None;
    }
    let members = &world.campaign().unwrap().homes[rich].members;
    let keeper = *(members.iter())
        .min_by_key(|&&id| (world.people[id].born, id))
        .unwrap();
    Case {
        world,
        left,
        keeper,
    }
}

impl Case {
    /// The layer finds them a place, and the day is judged. Gives what it told.
    fn month(&mut self) -> String {
        let first = self.world.campaign().unwrap().events.len();
        with(&mut self.world, |campaign, world| {
            campaign.shelter(world, None);
        });
        day_ends(&mut self.world);
        let told = &self.world.campaign().unwrap().events[first..];
        let theirs = |event: &&Event| {
            event.kind == EventKind::Refuge && event.actors.contains(&self.left[0])
        };
        told.iter().find(theirs).expect("told").text.clone()
    }

    fn angry(&self, person: usize) -> u8 {
        feels(&self.world, person, Feeling::Anger)
    }

    /// The words of the page for what somebody feels most.
    fn about(&self, person: usize) -> String {
        view(&self.world, person).feelings[0].about.clone()
    }
}

#[test]
fn whom_nobody_can_take_in_is_lonely_and_angry_with_nobody() {
    let mut case = case(&[14, 12]);
    let text = case.month();
    assert!(text.starts_with("Nadie puede acoger a "), "{text}");
    for &child in &case.left {
        assert_eq!(feels(&case.world, child, Feeling::Loneliness), 80);
        assert_eq!(case.angry(child), 0);
        assert_eq!(case.about(child), "porque nadie le abrió su casa");
    }
}

/// They have a roof, where nobody wanted them: that home is angry with the town that sent them, a
/// little, and not with the children.
#[test]
fn whoever_is_sent_where_nobody_wanted_them_is_lonely_and_that_home_angry() {
    let mut case = case(&[8, 6]);
    let text = case.month();
    assert!(text.starts_with("El pueblo manda a "), "{text}");
    for &child in &case.left {
        assert_eq!(feels(&case.world, child, Feeling::Loneliness), 60);
        assert_eq!(case.angry(child), 0);
        assert_eq!(case.about(child), "por tener que vivir en casa ajena");
    }
    let home = case.world.campaign().unwrap().lives[case.left[0]].household;
    let hosts = case.world.campaign().unwrap().homes[home].members.clone();
    let hosts = hosts.iter().filter(|id| !case.left.contains(id));
    for &host in hosts {
        assert_eq!(case.angry(host), 20, "{}", name(&case.world, host));
        let opinions = &case.world.campaign().unwrap().lives[host].opinions;
        assert!(opinions.iter().all(|(peer, _)| !case.left.contains(peer)));
    }
}

#[test]
fn whoever_is_taken_in_thanks_who_opened_the_door_and_not_a_brother() {
    let mut case = case(&[8, 6]);
    let keeper = case.keeper;
    let life = &mut campaign(&mut case.world).lives[keeper];
    (life.values[0], life.values[6], life.traits[3]) = (10, 90, 90);
    let text = case.month();
    assert!(text.contains(" abre su casa a "), "{text}");
    for &child in &case.left {
        assert_eq!(feels(&case.world, child, Feeling::Gratitude), 90);
        let memory = mind(&case.world, child).memories[0].clone();
        assert_eq!(memory.latest.blame, Blame::Person(keeper));
        let about = case.about(child);
        let opened = format!("{}, por abrirle su casa", name(&case.world, keeper));
        assert!(about.contains(&opened), "{about}");
    }
    assert_eq!(feels(&case.world, keeper, Feeling::Gratitude), 0);
}

/// A mother opens no door to her own: they are glad to have her left.
#[test]
fn going_to_the_parent_they_have_left_is_a_comfort_and_no_favour() {
    let mut case = case(&[8, 6]);
    for &child in &case.left {
        case.world.people[child].parents = Some([case.keeper; 2]);
    }
    let text = case.month();
    assert!(text.contains("con quien le queda de sus padres"), "{text}");
    for &child in &case.left {
        assert_eq!(feels(&case.world, child, Feeling::Gratitude), 0);
        assert_eq!(feels(&case.world, child, Feeling::Hope), 50);
        assert_eq!(
            case.about(child),
            "por irse a vivir con quien le quedaba de sus padres"
        );
    }
}

/// Those who keep the bread of a town's house do not feel it; whoever eats it does.
#[test]
fn the_house_of_a_town_is_owed_to_who_rules_or_to_god() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 3);
    seat(&mut world, 0, people[0]);
    let event = tell(&mut world, EventKind::Refuge, 0, &people[1..]);
    campaign(&mut world).psyche_tone(event, 2);
    for &child in &people[1..] {
        let judgement = judged(&world, event, child).unwrap();
        assert_eq!(judgement.feeling, Feeling::Gratitude);
        assert!(matches!(judgement.blame, Blame::Ruler | Blame::God));
    }
}

/// A day of need of a home, told by its layer in the name of `teller`.
fn seeks(case: &mut Case, teller: usize) -> String {
    with(&mut case.world, |campaign, world| {
        campaign.survival_day(world);
        campaign.test_tells_need(world, teller);
    });
    day_ends(&mut case.world);
    let events = &case.world.campaign().unwrap().events;
    let told = events
        .iter()
        .rfind(|event| event.kind == EventKind::Survival);
    told.unwrap().text.clone()
}

#[test]
fn children_alone_are_all_afraid_and_angry_with_nobody() {
    let mut case = case(&[14, 12]);
    let (eldest, other) = (case.left[0], case.left[1]);
    let text = seeks(&mut case, eldest);
    assert!(text.starts_with("Sin nadie mayor en casa, "), "{text}");
    assert_eq!(feels(&case.world, eldest, Feeling::Fear), 70);
    assert_eq!(feels(&case.world, other, Feeling::Fear), 50);
    assert_eq!(case.angry(eldest) + case.angry(other), 0);
    assert_eq!(case.about(eldest), "por tener que buscarse la vida");
    // Years later, or once she is dead, it is still true.
    let eldest = name(&case.world, eldest);
    let said = format!("por los días en que {eldest} tuvo que buscarse la vida");
    assert_eq!(case.about(other), said);
}

/// Whoever is told of may be a child sent out for bread: earning it is not theirs to be blamed for.
#[test]
fn a_home_short_of_bread_shames_those_who_earn_it_and_not_a_child_as_much() {
    let mut case = case(&[40, 9]);
    let (grown, child) = (case.left[0], case.left[1]);
    make(&mut case.world, grown, Disposition::SelfEsteem, 0);
    make(&mut case.world, child, Disposition::SelfEsteem, 0);
    make(&mut case.world, grown, Disposition::Trust, 255);
    let text = seeks(&mut case, child);
    assert!(text.contains(" no alcanza para el pan"), "{text}");
    assert_eq!(feels(&case.world, grown, Feeling::Shame), 35);
    assert_eq!(feels(&case.world, child, Feeling::Shame), 15);
    assert_eq!(case.angry(child), 0);
}

#[test]
fn coming_through_alone_is_a_great_joy_and_choosing_it_a_hope() {
    let mut world = island(1_100);
    let people = neighbours(&world, 0, 2);
    let (grown, proud) = (people[0], people[1]);
    let through = tell(&mut world, EventKind::Survival, 0, &[grown]);
    campaign(&mut world).psyche_tone(through, 1);
    let chose = tell(&mut world, EventKind::Refuge, 0, &[proud]);
    campaign(&mut world).psyche_tone(chose, 3);
    day_ends(&mut world);
    assert_eq!(feels(&world, grown, Feeling::Joy), 120);
    assert_eq!(feels(&world, proud, Feeling::Hope), 50);
    assert_eq!(feels(&world, proud, Feeling::Loneliness), 0);
}

/// Feelings too small for the page of an ordinary temper, in people who feel everything threefold:
/// each reads the words of their own place in it.
#[test]
fn the_page_says_to_each_what_it_was_to_them() {
    let nervous = |mut case: Case| {
        for life in &mut campaign(&mut case.world).lives {
            life.traits[4] = 250;
        }
        case
    };
    let mut sent = nervous(case(&[8, 6]));
    sent.month();
    let home = sent.world.campaign().unwrap().lives[sent.left[0]].household;
    let hosts = sent.world.campaign().unwrap().homes[home].members.clone();
    assert!(hosts.contains(&sent.keeper));
    for host in hosts {
        let theirs = sent.left.contains(&host);
        if !theirs {
            // Of a strong feeling the page says why.
            feel(&mut sent.world, host, Feeling::Anger, 200);
        }
        let words = [
            "la gente que les mandaron a casa",
            "tener que vivir en casa ajena",
        ];
        let about = sent.about(host);
        assert!(about.contains(words[usize::from(theirs)]), "{about}");
    }
    let mut short = nervous(case(&[40, 9]));
    let (grown, child) = (short.left[0], short.left[1]);
    seeks(&mut short, child);
    for person in [grown, child] {
        let about = short.about(person);
        assert!(about.contains("por no tener para pan en casa"), "{about}");
    }
}

/// The brother who is not hers comes along: it is no parent of his who takes him in.
#[test]
fn only_her_own_go_to_their_mother_and_the_others_are_taken_in() {
    let mut case = case(&[8, 6]);
    let (own, other, keeper) = (case.left[0], case.left[1], case.keeper);
    case.world.people[own].parents = Some([keeper; 2]);
    let text = case.month();
    let of = |id: usize| name(&case.world, id);
    assert!(
        text.contains(&format!(" a casa de {}, ", of(keeper))),
        "{text}"
    );
    assert_eq!(feels(&case.world, own, Feeling::Hope), 50);
    assert_eq!(feels(&case.world, own, Feeling::Gratitude), 0);
    assert_eq!(feels(&case.world, other, Feeling::Hope), 0);
    assert_eq!(feels(&case.world, other, Feeling::Gratitude), 90);
    assert_eq!(
        mind(&case.world, other).memories[0].blame,
        Blame::Person(keeper)
    );
    let said = view(&case.world, other).feelings[0].about.clone();
    assert!(said.ends_with("por abrirle su casa"), "{said}");
    assert_eq!(
        case.about(own),
        "por irse a vivir con quien le quedaba de sus padres"
    );
}

/// The eldest wants nobody's house. Whoever is six is afraid: there is nobody big at home.
#[test]
fn the_little_ones_are_afraid_when_the_eldest_wants_no_shelter() {
    let mut case = case(&[14, 6]);
    let (eldest, little) = (case.left[0], case.left[1]);
    let life = &mut campaign(&mut case.world).lives[eldest];
    (life.values[4], life.genes, life.hunger) = (90, [230; 7], 0);
    life.condition = None;
    with(&mut case.world, |campaign, world| {
        campaign.survival_day(world)
    });
    campaign(&mut case.world).survival_teach(eldest, 900);
    let text = case.month();
    assert!(text.contains(" prefiere salir adelante"), "{text}");
    assert_eq!(feels(&case.world, eldest, Feeling::Hope), 50);
    assert_eq!(feels(&case.world, eldest, Feeling::Fear), 0);
    assert_eq!(feels(&case.world, little, Feeling::Hope), 0);
    assert_eq!(feels(&case.world, little, Feeling::Fear), 50);
    assert_eq!(case.angry(little), 0);
    assert_eq!(
        case.about(little),
        "por quedarse en casa sin personas mayores"
    );
}
