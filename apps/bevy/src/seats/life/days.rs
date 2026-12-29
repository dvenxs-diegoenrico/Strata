//! What a day is spent on: work in each trade, the market, the chapel, school, play and the
//! neighbours. Whoever is with them is of their town, of the right age and trade.
use super::home::in_bed;
use super::props::{form, indoors_eye, outdoors, outdoors_eye, thing, walls};
use super::Seen;
use crate::kit::figures::{Hold, Trade};
use crate::seasons::Season;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::room::Use;
use crate::seats::set::{round, toward, Actor, Gesture, Prop, Set};

pub(super) fn outside(props: Vec<Prop>, actors: Vec<Actor>, wide: f32) -> Set {
    Set {
        props,
        actors,
        eye: outdoors_eye(wide),
        indoors: false,
        names: Vec::new(),
    }
}

pub(super) fn inside(usage: Use, props: Vec<Prop>, actors: Vec<Actor>) -> Set {
    Set {
        props,
        actors,
        eye: indoors_eye(usage),
        indoors: true,
        names: Vec::new(),
    }
}

pub fn field(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Field, true);
    props.push(Prop::kit(
        form(seen, "prop_scarecrow"),
        [-0.2, 0.0, -0.16],
        0.3,
    ));
    props.push(Prop::kit(
        form(seen, "prop_plough"),
        [0.2, 0.0, -0.13],
        -0.5,
    ));
    if seen.season == Season::Harvest {
        props.push(Prop::kit(
            form(seen, "prop_haystack"),
            [0.27, 0.0, -0.02],
            0.0,
        ));
        props.push(Prop::kit("prop_sacks", [-0.17, 0.0, 0.06], 0.6));
    }
    let farmer = |id: usize, gesture, at, yaw| {
        let mut actor = seen.actor(id, gesture, at, yaw);
        actor.who.field = seen.age(id) >= 13;
        actor
    };
    let mut actors = vec![farmer(seen.id, Gesture::Work, [-0.015, 0.0, 0.025], 0.5)];
    let mates = seen.workmates(3);
    let spots = [
        ([0.085, 0.0, -0.035], Gesture::Work, -0.4),
        ([-0.105, 0.0, -0.045], Gesture::Work, 0.9),
        // Not further out: at 0.2 the third hand stood under the panel on a wide window.
        ([0.18, 0.0, 0.035], Gesture::Carry, 0.0),
    ];
    for (id, (at, gesture, yaw)) in mates.into_iter().zip(spots) {
        let mut actor = farmer(id, gesture, at, yaw);
        if gesture == Gesture::Carry {
            actor = actor.bare().walking([0.1, 0.0, 0.115], 6.0);
        }
        actors.push(actor);
    }
    outside(props, actors, 0.4)
}

/// The square on market day. `sells`: they are behind the stall and not in front of it.
pub fn market(seen: &Seen, sells: bool) -> Set {
    let mut props = outdoors(seen, Ground::Plaza, true);
    let stall = form(seen, "prop_stall");
    props.push(Prop::kit(stall, [0.0, 0.0, -0.045], 0.0));
    props.push(Prop::kit(stall, [-0.21, 0.0, -0.1], 0.45));
    props.push(Prop::kit(
        form(seen, "prop_public_scale"),
        [0.15, 0.0, -0.05],
        -0.3,
    ));
    props.push(Prop::kit("prop_crate", [0.09, 0.0, -0.075], 0.4));
    props.push(Prop::kit("prop_sacks", [-0.095, 0.0, -0.055], 0.2));
    props.push(Prop::kit(form(seen, "prop_lamp"), [0.24, 0.0, -0.13], 0.0));
    let others = seen.others(5, |age| age >= 14);
    let mut actors = Vec::new();
    let front = [0.012, 0.0, 0.045];
    // Stalls are open; the kiosks that came after them are not, and whoever sells comes out.
    let behind = if seen.look < 2 {
        [0.0, 0.0, -0.085]
    } else {
        [0.07, 0.0, 0.03]
    };
    let merchant = seen.professional(Trade::Commerce);
    if sells {
        actors.push(seen.actor(seen.id, Gesture::Talk, behind, 0.0));
    } else {
        actors.push(seen.plain(seen.id, Gesture::Buy, front, 2.6));
        if let Some(id) = merchant {
            actors.push(seen.actor(id, Gesture::Talk, behind, 0.0));
        }
    }
    let mut rest = others.into_iter().filter(|&id| Some(id) != merchant);
    if sells {
        if let Some(id) = rest.next() {
            actors.push(seen.plain(id, Gesture::Buy, front, 2.6));
        }
    }
    if let Some(id) = rest.next() {
        actors.push(seen.plain(id, Gesture::Listen, [-0.052, 0.0, 0.058], 2.3));
    }
    if let Some(id) = rest.next() {
        actors.push(
            seen.plain(id, Gesture::Walk, [-0.2, 0.0, 0.09], 0.0)
                .walking([0.22, 0.0, 0.06], 8.0),
        );
    }
    if let Some(id) = rest.next() {
        actors.push(
            seen.plain(id, Gesture::Carry, [0.2, 0.0, -0.18], 0.0)
                .walking([-0.1, 0.0, -0.19], 7.0),
        );
    }
    outside(props, actors, 0.4)
}

pub fn workshop(seen: &Seen) -> Set {
    let bench = [-0.01, 0.0, 0.03];
    let mut props = walls(seen, Use::Shop);
    props.extend([
        thing(seen, Thing::Workbench, bench, 0.0),
        thing(seen, Thing::Hearth, [0.17, 0.0, -0.125], 0.0),
        thing(seen, Thing::Shelf(false), [-0.02, 0.0, -0.148], 0.0),
        Prop::kit("prop_crate", [-0.2, 0.0, -0.11], 0.2),
        Prop::kit(form(seen, "prop_barrel"), [-0.2, 0.0, -0.03], 0.0),
    ]);
    if seen.look < 3 {
        props.push(Prop::kit(form(seen, "prop_logpile"), [0.2, 0.0, 0.05], -1.3).sized(0.8));
    }
    let mut actors = vec![seen.actor(seen.id, Gesture::Work, [-0.04, 0.0, -0.022], 0.15)];
    let spots = [
        ([0.105, 0.0, -0.03], Gesture::Work, -0.6),
        ([-0.13, 0.0, 0.02], Gesture::Listen, 1.1),
    ];
    for (id, (at, gesture, yaw)) in seen.workmates(2).into_iter().zip(spots) {
        actors.push(seen.actor(id, gesture, at, yaw));
    }
    inside(Use::Shop, props, actors)
}

/// The chapel. `serves`: they are at the altar, speaking to the rest.
pub fn chapel(seen: &Seen, serves: bool) -> Set {
    let altar = [0.0, 0.0, -0.185];
    let mut props = walls(seen, Use::Chapel);
    props.extend([thing(seen, Thing::Altar, altar, 0.0)]);
    for x in [-0.042, 0.042] {
        props.push(thing(seen, Thing::Candle, [x, 0.045, -0.185], 0.0));
    }
    let mut seats = Vec::new();
    for row in 0..3 {
        let z = -0.075 + 0.075 * row as f32;
        for x in [-0.115, 0.115] {
            props.push(thing(seen, Thing::Form, [x, 0.0, z], 0.0));
            seats.extend([-0.03, 0.03].map(|dx| [x + dx, 0.0, z]));
        }
    }
    let mut actors = Vec::new();
    let priest = seen.professional(Trade::Faith);
    let before = [0.0, 0.0, -0.13];
    if serves {
        actors.push(seen.actor(seen.id, Gesture::Preach, before, 0.0));
    } else {
        // On their knees in the aisle, seen from the side.
        actors.push(seen.plain(seen.id, Gesture::Pray, [0.0, 0.0, -0.045], 2.5));
        if let Some(id) = priest {
            actors.push(seen.actor(id, Gesture::Preach, before, 0.0));
        }
    }
    let faithful = seen
        .others(9, |age| age >= 6)
        .into_iter()
        .filter(|&id| Some(id) != priest);
    // One place in three is empty.
    let places = seats.into_iter().enumerate().filter(|(n, _)| n % 3 != 2);
    for (id, (n, at)) in faithful.zip(places) {
        let gesture = if n % 2 == 0 {
            Gesture::SitHungry
        } else {
            Gesture::Sit
        };
        actors.push(seen.plain(id, gesture, at, std::f32::consts::PI));
    }
    inside(Use::Chapel, props, actors)
}

pub fn ward(seen: &Seen) -> Set {
    let half = std::f32::consts::FRAC_PI_2;
    let (near, far) = ([-0.1, 0.0, 0.035], [0.11, 0.0, -0.05]);
    let mut props = walls(seen, Use::Shop);
    props.extend([
        thing(seen, Thing::Bed, near, half),
        thing(seen, Thing::Bed, far, -half),
        thing(seen, Thing::Shelf(true), [-0.06, 0.0, -0.148], 0.0),
        thing(seen, Thing::Shelf(true), [0.02, 0.0, -0.148], 0.0),
        thing(seen, Thing::Desk, [0.135, 0.0, 0.075], -0.5),
        thing(seen, Thing::Candle, [0.12, TABLE, 0.07], 0.0),
    ]);
    let mut actors = vec![seen.actor(seen.id, Gesture::Talk, [-0.075, 0.0, -0.022], 0.0)];
    let patient = seen.patient();
    if let Some(patient) = patient {
        actors.push(in_bed(seen, patient, near, half));
    }
    // Those who heal fall ill too: whoever is in the bed is not also beside it.
    let mut mates = seen.workmates(2).into_iter();
    if let Some(mate) = mates.find(|&mate| Some(mate) != patient) {
        actors.push(seen.actor(mate, Gesture::Idle, [0.05, 0.0, 0.05], 0.5));
    }
    inside(Use::Shop, props, actors)
}

pub fn school(seen: &Seen) -> Set {
    let mut props = walls(seen, Use::Shop);
    props.extend([
        thing(seen, Thing::Board, [0.02, 0.0, -0.135], 0.0),
        thing(seen, Thing::Shelf(false), [0.17, 0.0, -0.148], 0.0),
        thing(seen, Thing::Rug, [0.0, 0.0, 0.03], 0.0),
    ]);
    let teacher_at = [-0.06, 0.0, -0.095];
    let mut actors = Vec::new();
    // Whoever is oldest in a trade of letters teaches: the town's faith or medicine.
    let teacher = seen
        .professional(Trade::Faith)
        .or_else(|| seen.professional(Trade::Medicine));
    if let Some(id) = teacher {
        actors.push(seen.plain(id, Gesture::Talk, teacher_at, 0.35));
    }
    let spots = [
        [-0.04, 0.0, 0.035],
        [0.045, 0.0, 0.03],
        [-0.12, 0.0, 0.01],
        [0.125, 0.0, 0.015],
        [0.0, 0.0, 0.085],
    ];
    let pupils = std::iter::once(seen.id).chain(seen.others(4, |age| (5..=12).contains(&age)));
    for (n, (id, at)) in pupils.zip(spots).enumerate() {
        let gesture = if n % 2 == 0 {
            Gesture::Read
        } else {
            Gesture::Listen
        };
        // Turned a little to the eye, so their faces show.
        let yaw = [0.9, -0.9, 1.4, -1.4, 2.8][n];
        actors.push(seen.plain(id, gesture, at, yaw));
    }
    props.push(Prop::kit("animal_cat", [0.19, 0.0, 0.07], -0.9).sized(0.8));
    inside(Use::Shop, props, actors)
}

pub fn stroll(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Shore, false);
    let boat = form(seen, "prop_rowboat");
    props.push(Prop::kit(boat, [-0.2, 0.0, 0.02], 0.7));
    props.push(Prop::kit("nature_boulders", [0.23, 0.0, -0.02], 0.4));
    props.push(Prop::kit("nature_reeds", [0.3, 0.0, 0.05], 0.0));
    for (n, (x, z)) in [(0.1, 0.12), (-0.07, 0.14), (0.17, 0.09)]
        .into_iter()
        .enumerate()
    {
        props.push(Prop::kit("nature_gull", [x, 0.0, z], n as f32 * 2.0).sized(0.55));
    }
    props.push(Prop::kit("animal_dog", [0.055, 0.0, 0.06], 1.2));
    let mut actors = vec![seen
        .plain(seen.id, Gesture::Walk, [-0.11, 0.0, 0.035], 0.0)
        .walking([0.12, 0.0, 0.03], 9.0)];
    if let Some(friend) = seen.neighbours(true, 1).first() {
        actors.push(seen.plain(*friend, Gesture::Rest, [-0.09, 0.0, -0.03], 0.3));
    }
    outside(props, actors, 0.42)
}

/// By the well: a good talk or a bad one.
pub fn neighbours(seen: &Seen, quarrel: bool) -> Set {
    let mut props = outdoors(seen, Ground::Plaza, true);
    props.push(Prop::kit(form(seen, "prop_well"), [-0.17, 0.0, -0.08], 0.2));
    props.push(Prop::kit(form(seen, "prop_lamp"), [0.2, 0.0, -0.1], 0.0));
    props.push(Prop::kit(
        form(seen, "prop_bench"),
        [0.09, 0.0, -0.085],
        -0.1,
    ));
    let mut actors = Vec::new();
    let facing = [[-0.036, 0.0, 0.02], [0.036, 0.0, 0.02]];
    let company = seen.neighbours(!quarrel, 1);
    let own = if quarrel {
        Gesture::Argue
    } else {
        Gesture::Talk
    };
    let back = if quarrel {
        Gesture::Argue
    } else {
        Gesture::Listen
    };
    actors.push(seen.plain(seen.id, own, facing[0], 1.1));
    if let Some(&other) = company.first() {
        actors.push(seen.plain(other, back, facing[1], -1.1));
    }
    let mut rest = seen
        .others(6, |age| age >= 10)
        .into_iter()
        .filter(|id| !company.contains(id));
    if let Some(id) = rest.next() {
        actors.push(seen.plain(id, Gesture::Sit, [0.075, 0.0, -0.085], -0.4));
    }
    if let Some(id) = rest.next() {
        // To the well and back.
        let mut who = seen
            .plain(id, Gesture::Walk, [-0.14, 0.0, -0.02], 0.0)
            .walking([0.15, 0.0, 0.015], 9.0);
        who.who.holds = Hold::Bucket;
        actors.push(who);
    }
    outside(props, actors, 0.36)
}

/// A sack of grain to a neighbour's door.
pub fn help(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Yard, true);
    let home = crate::scenery::Home::House.in_look(seen.look).model();
    props.push(Prop::kit(home, [0.1, 0.0, -0.17], -0.25));
    props.push(Prop::kit("prop_sacks", [0.02, 0.0, 0.0], 0.3));
    props.push(Prop::kit(
        form(seen, "prop_logpile"),
        [0.27, 0.0, -0.08],
        -0.4,
    ));
    let mut actors = vec![seen
        .plain(seen.id, Gesture::Carry, [-0.18, 0.0, 0.05], 0.0)
        .walking([-0.03, 0.0, 0.025], 5.0)];
    let near = seen.neighbours(true, 2);
    let spots = [
        ([0.075, 0.0, 0.0], Gesture::Talk),
        ([0.12, 0.0, 0.03], Gesture::Listen),
    ];
    for (id, (at, gesture)) in near.into_iter().zip(spots) {
        actors.push(seen.plain(id, gesture, at, toward(at, [-0.08, 0.0, 0.04])));
    }
    outside(props, actors, 0.42)
}

pub fn play(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Yard, true);
    props.push(thing(seen, Thing::Toys, [0.0, 0.0, 0.055], 0.3).sized(1.3));
    props.push(Prop::kit(
        form(seen, "prop_laundry"),
        [0.17, 0.0, -0.11],
        -0.3,
    ));
    props.push(Prop::kit("animal_dog", [0.085, 0.0, 0.04], -1.0));
    props.push(Prop::kit("animal_hen", [-0.17, 0.0, 0.05], 0.8));
    let mut actors = vec![seen.plain(seen.id, Gesture::Cheer, [-0.02, 0.0, 0.0], 0.2)];
    let mates = seen.others(3, |age| (2..=12).contains(&age));
    for (n, id) in mates.into_iter().enumerate() {
        actors.push(if n == 0 {
            // One runs round and round.
            seen.plain(id, Gesture::Walk, [-0.15, 0.0, -0.05], 0.0)
                .walking([0.13, 0.0, -0.03], 2.6)
        } else {
            let at = round([0.0, 0.0, 0.03], [0.085, 0.075], [0.0, 0.8, 0.22][n]);
            seen.plain(id, Gesture::Rest, at, toward(at, [0.0, 0.0, 0.05]))
        });
    }
    outside(props, actors, 0.36)
}

/// Hens to feed, washing to hang and wood to bring in.
pub fn chores(seen: &Seen) -> Set {
    let mut props = outdoors(seen, Ground::Yard, true);
    let home = crate::scenery::Home::House.in_look(seen.look).model();
    props.push(Prop::kit(home, [-0.16, 0.0, -0.2], 0.3));
    props.push(Prop::kit(
        form(seen, "prop_laundry"),
        [0.13, 0.0, -0.09],
        -0.15,
    ));
    props.push(Prop::kit(
        form(seen, "prop_logpile"),
        [-0.02, 0.0, -0.1],
        0.1,
    ));
    props.push(Prop::kit("prop_fence", [0.27, 0.0, -0.05], -0.5));
    for (n, (x, z)) in [(0.045, 0.055), (0.085, 0.02), (0.01, 0.085), (0.1, 0.075)]
        .into_iter()
        .enumerate()
    {
        props.push(Prop::kit("animal_hen", [x, 0.0, z], n as f32 * 1.7 + 0.4));
    }
    let mut own = seen.plain(seen.id, Gesture::Talk, [-0.03, 0.0, 0.035], 0.9);
    own.who.holds = Hold::Bucket;
    let mut actors = vec![own];
    if let Some(id) = seen.household().into_iter().find(|&id| seen.age(id) >= 14) {
        actors.push(
            seen.plain(id, Gesture::Carry, [-0.1, 0.0, -0.05], 0.0)
                .walking([0.05, 0.0, -0.045], 5.0),
        );
    }
    outside(props, actors, 0.38)
}
