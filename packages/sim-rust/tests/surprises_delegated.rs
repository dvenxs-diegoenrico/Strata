//! What the followed life leaves to character (`World::delegate`): history goes on as if nobody
//! were followed, and what is taken back is asked again.
use strata_sim::campaign::{Campaign, CampaignOptions, Difficulty, MomentKind};
use strata_sim::demo_world::{Person, World};
use strata_sim::replay;

#[path = "common/every_kind.rs"]
#[allow(dead_code)]
mod every_kind;

const DAYS: u32 = 336;
const ON: CampaignOptions = CampaignOptions {
    choices: true,
    surprises: true,
    ..CampaignOptions::GAME
};

fn new_game(seed: u32, options: CampaignOptions) -> World {
    World::new_seeded_campaign(seed, 1_100, Difficulty::Gentle, options)
}

fn young(world: &World) -> impl Fn(&usize) -> bool + '_ {
    |&id| (18..25).contains(&world.person(id).age(0))
}

/// A young adult of the first town, followed from the first day.
fn follow_young(world: &mut World) -> usize {
    let id = world.residents(0).find(young(world)).unwrap();
    world.follow(id).unwrap();
    id
}

fn live(world: &mut World, days: u32) {
    for _ in 0..days {
        world.advance_day();
    }
}

/// A life with every kind left to character. Only one, for to follow the next is told as an event;
/// so is the side the followed life takes in a rising, but none of these three lives to see one,
/// nor comes to rule: whoever rules a town while followed names its posts themself (seed 6).
#[test]
fn with_every_kind_left_to_character_history_is_the_same_as_without_a_seat() {
    let lived = [4, 5, 8].map(|seed| {
        std::thread::spawn(move || {
            let (mut seat, mut none) = (new_game(seed, ON), new_game(seed, ON));
            let id = follow_young(&mut seat);
            for kind in seat.campaign().unwrap().moment_kinds() {
                seat.delegate(id, kind, true).unwrap();
            }
            for _ in 0..20 * DAYS {
                seat.advance_day();
                none.advance_day();
                assert!(seat.moment(id).is_none());
            }
            assert_eq!(replay::state_digest(&seat), replay::state_digest(&none));
            seat.campaign().unwrap().choice_totals().asked
        })
    });
    let came = lived.map(|island| island.join().unwrap().iter().sum::<u32>());
    assert!(came.iter().sum::<u32>() > 3, "{came:?}");
}

/// Island 3 is the first where a rising comes to this life. The side it takes is told, as nobody's is when no
/// one is followed; everything and everyone else ends the same.
#[test]
fn a_rising_left_to_character_adds_its_line_and_nothing_else() {
    let options = CampaignOptions {
        promotions: true,
        // Nor charters, minting and the laws of an era, in the game since 2026-12-30.
        charters: false,
        districts: false,
        mint: false,
        era_rules: false,
        // With credit, drive, goods, ties, remembrance or daily bread no rising comes to these lives.
        credit: false,
        temper: false,
        provision: false,
        drive: false,
        goods: false,
        hands: false,
        posts: false,
        ties: false,
        survival: false,
        refuge: false,
        era_steps: false,
        holdings: false,
        remembrance: false,
        daily_bread: false,
        customs: false,
        fame: false,
        ..ON
    };
    let (mut seat, mut none) = (new_game(3, options), new_game(3, options));
    let id = seat.residents(1).find(young(&seat)).unwrap();
    seat.follow(id).unwrap();
    for kind in seat.campaign().unwrap().moment_kinds() {
        seat.delegate(id, kind, true).unwrap();
    }
    live(&mut seat, 20 * DAYS);
    live(&mut none, 20 * DAYS);
    let [a, b] = [&seat, &none].map(|world| world.campaign().unwrap());
    let stance = |text: &str| {
        let sides = ["se une al", "se pone del lado", "se mantiene al margen"];
        sides.iter().any(|side| text.contains(side))
    };
    // Its place in the chronicle, and that of all it causes, moves with the line; a rumor also
    // names its theft by its place.
    let told = |campaign: &Campaign| {
        let events: Vec<_> = campaign.events().cloned().collect();
        let text = |at: usize| events[at].text.clone();
        let says = |line: &str| {
            let place = line
                .strip_suffix(").")
                .and_then(|line| line.rsplit_once('('));
            let theft = place.and_then(|(line, at)| Some((line, at.parse().ok()?)));
            theft.map_or_else(|| line.to_owned(), |(line, at)| line.to_owned() + &text(at))
        };
        let lines = events.iter().filter(|event| !stance(&event.text));
        lines
            .map(|e| {
                (
                    e.day,
                    e.kind,
                    e.town,
                    e.actors.clone(),
                    e.cause.map(text),
                    says(&e.text),
                )
            })
            .collect::<Vec<_>>()
    };
    let (told_a, told_b) = (told(a), told(b));
    for (one, other) in told_a.iter().zip(&told_b) {
        assert_eq!(one, other);
    }
    assert_eq!(told_a.len(), told_b.len());
    assert_eq!(seat.people().count(), none.people().count());
    for ((id, one), (_, other)) in seat.people().zip(none.people()) {
        let who = |p: &Person| (p.town, p.born, p.died, p.parents, p.partner, p.starved);
        assert_eq!(who(one), who(other), "{id}");
        let [one, other] = [a, b].map(|campaign| campaign.life(id).unwrap());
        assert_eq!(one.household, other.household, "{id}");
        assert_eq!(one.opinions, other.opinions, "{id}");
    }
    for home in 0.. {
        let homes = [a, b].map(|campaign| campaign.household(home));
        let [Some(one), Some(other)] = homes else {
            assert!(homes.iter().all(Option::is_none));
            break;
        };
        assert_eq!(
            (one.town, one.coins, &one.members),
            (other.town, other.coins, &other.members)
        );
    }
    assert_eq!(a.choice_totals().asked[MomentKind::Rising as usize], 1);
    assert_eq!(
        (seat.deaths(), seat.births()),
        (none.deaths(), none.births())
    );
}

/// The levy left to character for good, from its card or after an answer, and then taken back: the
/// next chance asks, also in the same game saved in between.
#[test]
fn a_levy_taken_back_is_asked_again_also_after_a_save() {
    let levy = |world: &World, id| world.moment_kind(id) == Some(MomentKind::Levy);
    let until_asked = |world: &mut World, id, days| {
        (0..days).any(|_| {
            world.advance_day();
            while !levy(world, id) && world.moment(id).is_some() {
                world.answer(id, None).unwrap();
            }
            levy(world, id)
        })
    };
    // These islands were chosen without the rest of the decisions, the land and office careers or remembrance: with them the
    // home of the first is not asked again within the year.
    let options = CampaignOptions {
        promotions: false,
        childhood: false,
        childhood_surprises: false,
        land: false,
        offices: false,
        lore: false,
        remembrance: false,
        customs: false,
        ..ON
    };
    // Only a levy worth a day's bread is asked about: whoever is richest once the island has
    // settled is asked again and again.
    let (first, id) = (34..=37)
        .find_map(|seed| {
            let mut world = new_game(seed, options);
            live(&mut world, 4 * DAYS);
            let id = every_kind::richest(&world)?;
            world.follow(id).unwrap();
            if !until_asked(&mut world, id, 20 * DAYS) {
                return None;
            }
            // A home the levy still reaches once this year's word is spent: some grow poor.
            let mut next = world.clone();
            next.answer(id, None).unwrap();
            until_asked(&mut next, id, DAYS + 2 * 28).then_some((world, id))
        })
        .expect("never asked");
    for answer in [None, Some(1)] {
        let mut world = first.clone();
        if answer.is_some() {
            world.answer(id, answer).unwrap();
        }
        world.delegate(id, MomentKind::Levy, true).unwrap();
        world.advance_day();
        let mut restored = replay::restore(&replay::encode(&world)).unwrap();
        for world in [&mut world, &mut restored] {
            world.delegate(id, MomentKind::Levy, false).unwrap();
            assert!(until_asked(world, id, DAYS - 2), "{answer:?}");
        }
        assert_eq!(world.tick(), restored.tick());
        let digests = [&world, &restored].map(replay::state_digest);
        assert_eq!(digests[0], digests[1]);
    }
}
