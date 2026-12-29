//! A town under an outbreak: its sick in the yard of the church, or inside it when it is cold,
//! each as the disease leaves them, with whoever heals and what the disease comes from.
use super::super::furniture::{Thing, BED};
use super::super::ground::Ground;
use super::super::life::props::{building, form, indoors_eye, outdoors, thing, walls};
use super::super::room::Use;
use super::super::set::{toward, Actor, Gesture, Prop, Set};
use super::people::{eye, outside, person, worker};
use super::Reign;
use crate::kit::ailments::Ailment;
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seasons::Season;

const HALF: f32 = std::f32::consts::FRAC_PI_2;

/// Who of the sick is shown: in a bed, or up and sitting where their face is seen.
fn patients(ill: &[usize], beds: &[Point], mats: &[(Point, f32)]) -> (Vec<usize>, Vec<usize>) {
    let (mut abed, mut up) = (Vec::new(), Vec::new());
    for (n, &id) in ill.iter().take(beds.len() + mats.len()).enumerate() {
        // Every other one, so that a few sick are already seen both ways.
        let sits = n % 2 == 1 && up.len() < mats.len();
        if sits || abed.len() == beds.len() {
            up.push(id);
        } else {
            abed.push(id);
        }
    }
    up.truncate(mats.len());
    (abed, up)
}

pub fn sickness(reign: &Reign) -> Set {
    let campaign = reign.campaign;
    let mut ill = campaign.epidemic_cases(reign.town);
    ill.retain(|&id| Some(id) != reign.ruler && reign.living.contains(&id));
    // Nobody leaves the sick out in the snow.
    if reign.host.season == Season::Winter {
        sheltered(reign, &ill)
    } else {
        in_the_yard(reign, &ill)
    }
}

/// The beds of the sick, taken or free, with the sick who are up beside them.
fn laid(
    reign: &Reign,
    ill: &[usize],
    beds: &[Point],
    mats: &[(Point, f32)],
    props: &mut Vec<Prop>,
) -> Vec<Actor> {
    let (abed, up) = patients(ill, beds, mats);
    let mut actors = Vec::new();
    for (n, &[x, y, z]) in beds.iter().enumerate().take(abed.len().max(2)) {
        props.push(thing(&reign.host, Thing::Bed, [x, y, z], HALF));
        if let Some(&id) = abed.get(n) {
            let at = [x, BED + 0.001, z];
            let head = HALF + std::f32::consts::PI;
            actors.push(person(reign, id, Gesture::Sleep, at, head));
        }
    }
    for (&id, &(at, yaw)) in up.iter().zip(mats) {
        actors.push(person(reign, id, Gesture::Ail, at, yaw));
    }
    actors
}

fn healers(reign: &Reign, ill: &[usize], places: [(Point, Gesture); 3]) -> Vec<Actor> {
    reign
        .best_at(Trade::Medicine)
        .filter(|id| !ill.contains(id))
        .zip(places)
        .map(|(id, (at, gesture))| worker(reign, id, gesture, at, -at[0] * 3.0))
        .collect()
}

/// The ruler, looking at it from one side.
fn ruler(reign: &Reign, at: Point, to: Point) -> Option<Actor> {
    let id = reign.ruler?;
    Some(person(reign, id, Gesture::Listen, at, toward(at, to)))
}

fn in_the_yard(reign: &Reign, ill: &[usize]) -> Set {
    let host = &reign.host;
    let disease = Ailment::of_town(reign.campaign, reign.town);
    let mut props = outdoors(host, Ground::Yard, true);
    props.push(Prop::kit(
        building(host, "chapel"),
        [-0.2, 0.0, -0.42],
        0.25,
    ));
    let beds = [
        [-0.14, 0.0, 0.0],
        [0.02, 0.0, 0.0],
        [-0.1, 0.0, -0.085],
        [0.06, 0.0, -0.085],
    ];
    let mats = [
        ([-0.1, 0.0, 0.072], 0.2),
        ([-0.02, 0.0, 0.085], -0.05),
        ([0.06, 0.0, 0.07], -0.25),
    ];
    let mut actors = laid(reign, ill, &beds, &mats, &mut props);
    props.push(thing(host, Thing::Shelf(true), [0.165, 0.0, -0.13], -0.3));
    props.push(Prop::kit(form(host, "prop_lamp"), [-0.24, 0.0, -0.08], 0.0));
    actors.extend(healers(
        reign,
        ill,
        [
            ([-0.045, 0.0, -0.04], Gesture::Talk),
            ([0.13, 0.0, -0.045], Gesture::Read),
            ([-0.2, 0.0, 0.035], Gesture::Listen),
        ],
    ));
    // Where the disease comes from, or what is done against it.
    let (cause, at) = match disease {
        Ailment::Fever => (Thing::Basin, [0.125, 0.0, 0.065]),
        Ailment::Flux => (Thing::Foul, [0.145, 0.0, 0.06]),
        Ailment::Lung => (Thing::Brazier, [0.125, 0.0, 0.05]),
        Ailment::Pox => (Thing::Salves, [0.125, 0.0, 0.06]),
        Ailment::Marsh => (Thing::Pool, [0.155, 0.0, 0.055]),
        Ailment::Plague => (Thing::Rats, [0.145, 0.0, 0.05]),
    };
    props.push(thing(host, cause, at, 0.0));
    if disease == Ailment::Marsh {
        props.push(thing(host, Thing::Gnats, [-0.05, 0.06, 0.02], 0.0));
    }
    let closed = reign
        .campaign
        .epidemic_watch(reign.town)
        .is_some_and(|watch| watch.quarantine);
    if closed {
        // The tent and its rope, on the way into the town.
        let tent = Prop::kit(disease.quarantine(), [0.02, 0.0, -0.24], -0.1);
        props.push(tent);
    }
    actors.extend(ruler(reign, [0.215, 0.0, -0.03], [0.0, 0.0, 0.03]));
    outside(props, actors, eye([-0.012, 0.05, 0.01], 0.5, 0.33))
}

fn sheltered(reign: &Reign, ill: &[usize]) -> Set {
    let host = &reign.host;
    let disease = Ailment::of_town(reign.campaign, reign.town);
    let mut props = walls(host, Use::Chapel);
    let altar = [0.0, 0.0, -0.195];
    props.push(thing(host, Thing::Altar, altar, 0.0));
    for x in [-0.042, 0.042] {
        props.push(thing(host, Thing::Candle, [x, 0.045, altar[2]], 0.0));
    }
    let beds = [
        [-0.13, 0.0, 0.0],
        [0.13, 0.0, 0.0],
        [-0.13, 0.0, -0.1],
        [0.13, 0.0, -0.1],
    ];
    let mats = [
        ([-0.105, 0.0, 0.09], 0.25),
        ([-0.01, 0.0, 0.1], 0.0),
        ([0.095, 0.0, 0.09], -0.25),
    ];
    let mut actors = laid(reign, ill, &beds, &mats, &mut props);
    let care = match disease {
        Ailment::Fever | Ailment::Marsh => Thing::Basin,
        Ailment::Flux => Thing::Pail,
        Ailment::Lung => Thing::Brazier,
        Ailment::Pox => Thing::Salves,
        Ailment::Plague => Thing::Rats,
    };
    props.push(thing(host, care, [0.045, 0.0, 0.052], 0.1));
    if disease != Ailment::Lung {
        // It is cold in a church in winter.
        props.push(thing(host, Thing::Brazier, [0.0, 0.0, -0.115], 0.0));
    }
    actors.extend(healers(
        reign,
        ill,
        [
            ([-0.035, 0.0, 0.0], Gesture::Talk),
            ([0.045, 0.0, -0.065], Gesture::Read),
            ([-0.05, 0.0, -0.13], Gesture::Pray),
        ],
    ));
    actors.extend(ruler(reign, [0.18, 0.0, 0.07], [0.0, 0.0, 0.0]));
    Set {
        props,
        actors,
        eye: indoors_eye(Use::Chapel),
        indoors: true,
        names: Vec::new(),
    }
}
