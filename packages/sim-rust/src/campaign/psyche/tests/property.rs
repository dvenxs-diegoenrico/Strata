//! What a home and a piece of land are to people: their own, lost, owed or left to them.
use super::*;

/// A house or a field of somebody's, and who owns it.
fn owned(world: &World, kind: HoldingKind) -> (usize, usize) {
    let mut all = world.campaign().unwrap().holdings().iter().enumerate();
    all.find_map(|(id, holding)| match holding.parts[0].owner {
        Owner::Person(owner) if holding.kind == kind => Some((id, owner)),
        _ => None,
    })
    .unwrap()
}

/// Somebody of another home of the same town.
fn another(world: &World, of: usize) -> usize {
    let lives = &world.campaign().unwrap().lives;
    let town = world.people[of].town;
    let theirs = |id: &usize| world.people[*id].town == town;
    let mut all = world.living.iter().copied().filter(theirs);
    all.find(|&id| {
        let home = lives[id].household;
        home != lives[of].household
            && world.campaign().unwrap().homes[home].members[0] == id
            && world.people[id].age(world.month) >= 18
    })
    .unwrap()
}

fn sells(world: &mut World, holding: usize, buyer: usize) -> usize {
    let home = campaign(world).lives[buyer].household;
    campaign(world).homes[home].coins += 1_000_000;
    let event = campaign(world).events.len();
    with(world, |campaign, world| {
        campaign.test_sale(world, holding, home);
    });
    event
}

/// What the newest memory of somebody is of.
fn last(world: &World, person: usize) -> Option<(Feeling, u8, String)> {
    let memory = mind(world, person).memories.last()?;
    let campaign = world.campaign().unwrap();
    let why = campaign.about(world, person, memory, true);
    Some((memory.feeling, memory.weight, why))
}

#[test]
fn a_first_home_or_field_is_an_achievement_and_a_tenth_is_trade() {
    for (kind, words) in [
        (HoldingKind::House, "por tener casa propia"),
        (HoldingKind::Field, "por tener tierra propia"),
    ] {
        let mut world = island(1_100);
        let (holding, seller) = owned(&world, kind);
        let buyer = another(&world, seller);
        let home = campaign(&mut world).lives[buyer].household;
        campaign(&mut world).test_owned_by_town(home);
        let event = sells(&mut world, holding, buyer);
        // The couple buys, and not the first who comes to the door.
        let buyer = world.campaign().unwrap().events[event].actors[1];
        day_ends(&mut world);
        let (feeling, weight, why) = last(&world, buyer).unwrap();
        assert_eq!((feeling, why.as_str()), (Feeling::Joy, words));
        assert!(weight >= 100, "{weight}");
        assert_eq!(mind(&world, buyer).memories[0].event, event);
        // The next one is business.
        let all = world.campaign().unwrap().holdings().iter().enumerate();
        let mut others = all.filter(|(id, other)| *id != holding && other.kind == kind);
        // What the first owner of it does not use.
        let more = others.find(|(_, other)| other.parts[0].owner != Owner::Person(seller));
        let more = more.unwrap().0;
        let before = mind(&world, buyer).memories.clone();
        campaign(&mut world).day += 1;
        sells(&mut world, more, buyer);
        day_ends(&mut world);
        assert_eq!(mind(&world, buyer).memories, before);
    }
}

/// Whoever sells what they live in or work loses it; whoever sells what they let does not.
#[test]
fn selling_ones_own_roof_hurts() {
    for lived in [true, false] {
        let mut world = island(1_100);
        let (house, seller) = owned(&world, HoldingKind::House);
        let home = campaign(&mut world).lives[seller].household;
        let roof = if lived { Roof::Own(house) } else { Roof::Rough };
        campaign(&mut world).test_roof(home, roof);
        let buyer = another(&world, seller);
        sells(&mut world, house, buyer);
        day_ends(&mut world);
        let felt = last(&world, seller).map(|(_, weight, why)| (weight >= 60, why));
        let expected = lived.then(|| (true, "por lo que tuvo que vender".to_owned()));
        assert_eq!(felt.is_some(), expected.is_some());
        if let Some((heavy, why)) = felt {
            assert!(
                heavy && why.ends_with("por lo que tuvo que vender"),
                "{why}"
            );
        }
    }
}

/// From the debt to the street: the proud hold the owner to it, and a child never forgets it.
#[test]
fn an_eviction_marks_a_home_and_a_pardon_is_thanked() {
    let mut world = island(1_100);
    let (house, owner) = owned(&world, HoldingKind::House);
    let tenant = another(&world, owner);
    let home = campaign(&mut world).lives[tenant].household;
    make(&mut world, tenant, Disposition::Pride, 255);
    let child = *campaign(&mut world).homes[home].members.last().unwrap();
    assert_ne!(child, tenant);
    aged(&mut world, child, 8);
    with(&mut world, |campaign, world| {
        campaign.test_rent(world, home, house, None)
    });
    day_ends(&mut world);
    let (feeling, _, why) = last(&world, tenant).unwrap();
    assert_eq!(
        (feeling, why.as_str()),
        (Feeling::Shame, "por no poder pagar el alquiler")
    );
    campaign(&mut world).day += 1;
    with(&mut world, |campaign, world| {
        campaign.test_rent(world, home, house, Some(Mercy::Forgive));
    });
    day_ends(&mut world);
    let (feeling, _, why) = last(&world, tenant).unwrap();
    let name = super::view::name(&world, owner);
    let line = format!("hacia {name}, por perdonarle el alquiler");
    assert_eq!((feeling, why), (Feeling::Gratitude, line));
    campaign(&mut world).day += 1;
    with(&mut world, |campaign, world| {
        campaign.test_rent(world, home, house, None)
    });
    with(&mut world, |campaign, world| {
        campaign.test_rent(world, home, house, Some(Mercy::PutOut));
    });
    day_ends(&mut world);
    let (feeling, weight, why) = last(&world, tenant).unwrap();
    let line = format!("contra {name}, por quedarse sin casa");
    assert_eq!((feeling, why), (Feeling::Anger, line));
    assert!(weight >= 100, "{weight}");
    let marked = mind(&world, child).memories.last().unwrap();
    assert!(marked.formative && marked.kind == EventKind::Holding);
}

/// An old debt that ends in part, and time given or refused: each is felt for what it is.
#[test]
fn a_debt_settled_in_part_and_time_to_pay_are_told_apart() {
    let mut lines = Vec::new();
    for asked in [None, Some(true), Some(false)] {
        let mut world = island(1_100);
        let (house, owner) = owned(&world, HoldingKind::House);
        let tenant = another(&world, owner);
        let home = campaign(&mut world).lives[tenant].household;
        with(&mut world, |campaign, world| match asked {
            None => campaign.test_settles(world, home, house),
            Some(gives) => campaign.test_asks_time(world, tenant, house, gives),
        });
        day_ends(&mut world);
        let (feeling, _, why) = last(&world, tenant).expect("felt");
        let name = super::view::name(&world, owner);
        lines.push((feeling, why.replace(&name, "{otro}")));
    }
    let expected = [
        (
            Feeling::Gratitude,
            "hacia {otro}, por perdonarle parte del alquiler",
        ),
        (
            Feeling::Gratitude,
            "hacia {otro}, por darle tiempo para pagar el alquiler",
        ),
        (
            Feeling::Anger,
            "contra {otro}, por no darle más tiempo para pagar el alquiler",
        ),
    ];
    assert_eq!(
        lines,
        expected.map(|(feeling, why)| (feeling, why.to_owned()))
    );
}

/// What the dead leave is theirs to be thanked for.
#[test]
fn an_inheritance_is_thanked_to_who_left_it() {
    let mut world = island(1_100);
    let (_, owner) = owned(&world, HoldingKind::House);
    let heir = another(&world, owner);
    let death = tell(&mut world, EventKind::Death, 0, &[owner]);
    with(&mut world, |campaign, world| {
        campaign.inherit_holdings(world, owner, None, &[heir], death);
    });
    day_ends(&mut world);
    let (feeling, _, why) = last(&world, heir).unwrap();
    let line = format!(
        "hacia {}, por lo que le dejó",
        super::view::name(&world, owner)
    );
    assert_eq!((feeling, why), (Feeling::Gratitude, line));
}

/// A family that raises its own house has nobody to buy it from, and it is told all the same; with
/// the layer off, nothing is.
#[test]
fn a_house_of_ones_own_is_told_when_it_is_begun() {
    for on in [true, false] {
        let mut world = island(1_100);
        let person = neighbours(&world, 0, 1)[0];
        let campaign_ = campaign(&mut world);
        campaign_.psyche.on = on;
        let home = campaign_.lives[person].household;
        campaign_.homes[home].coins += 1_000_000;
        campaign_.test_owned_by_town(home);
        let before = campaign_.events.len();
        with(&mut world, |campaign, world| {
            campaign.test_house(world, home)
        });
        let campaign_ = campaign(&mut world);
        let told = campaign_.events[before..].iter();
        let told: Vec<_> = told.filter(|e| e.text.contains("casa propia")).collect();
        assert_eq!(told.len(), usize::from(on));
        if on {
            let head = told[0].actors[0];
            day_ends(&mut world);
            assert_eq!(last(&world, head).unwrap().2, "por tener casa propia");
        }
    }
}
