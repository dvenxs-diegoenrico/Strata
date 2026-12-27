//! The hall of the town: the ruler on their chair before the three groups, and the rulers of the
//! other towns round a map of the island.
use strata_sim::demo_world::TOWN_NAMES;

use super::super::furniture::{Thing, DAIS, PILE};
use super::super::life::props::{thing, walls};
use super::super::room::Use;
use super::super::set::{round, toward, Actor, Eye, Gesture, Set};
use super::people::person;
use super::{weight, Reign};

/// Where the chair stands.
const CHAIR: [f32; 3] = [0.0, 0.0, -0.13];

/// How many stand for the three groups together.
const VOICES: usize = 13;

pub fn hall(reign: &Reign) -> Set {
    let host = &reign.host;
    let unrest = reign.campaign.unrest(reign.town);
    let mut props = walls(host, Use::Hall);
    let days = reign.grain_days().unwrap_or(60);
    let sacks = (days.div_ceil(12)).min(u64::from(PILE)) as u8;
    props.extend([
        thing(host, Thing::Throne(reign.firm()), CHAIR, 0.0),
        thing(
            host,
            Thing::Laws(reign.seat.laws),
            [0.0, -0.012, -0.196],
            0.0,
        )
        .sized(1.25),
        thing(
            host,
            Thing::Chest(reign.chest()),
            [0.142, 0.0, -0.135],
            -0.2,
        )
        .sized(1.5),
        thing(host, Thing::Sacks(sacks), [-0.142, 0.0, -0.13], 0.12).sized(0.9),
    ]);
    let mut actors: Vec<Actor> = Vec::new();
    if let Some(id) = reign.ruler {
        let at = [CHAIR[0], DAIS - 0.0005, CHAIR[2] + 0.004];
        let gesture = if reign.firm() == 0 {
            Gesture::SitHungry
        } else {
            Gesture::SitTalk
        };
        actors.push(person(reign, id, gesture, at, 0.0));
    }
    let clout = reign.campaign.clout(reign.town).clout;
    let mut names = Vec::new();
    for (group, x) in [-0.205_f32, 0.0, 0.205].into_iter().enumerate() {
        let ids = &reign.groups[group];
        if ids.is_empty() {
            continue;
        }
        let count = ((clout[group] as usize * VOICES + 500) / 1_000).max(1);
        let front = if group == 1 { 0.065 } else { -0.005 };
        let mut last = front;
        for (n, &id) in ids.iter().take(count).enumerate() {
            let (row, place) = (n / 3, n % 3);
            let dx = [0.0, -0.048, 0.048][place];
            let at = [
                x + dx,
                0.0,
                front + 0.05 * row as f32 + 0.012 * dx.abs() * 20.0,
            ];
            let gesture = match n {
                0 => Gesture::Talk,
                _ if group == 1 && unrest >= 300 => Gesture::Argue,
                _ => Gesture::Listen,
            };
            // They speak to the chair, but not with their backs quite turned.
            let yaw = toward(at, CHAIR) * if group == 1 { 0.72 } else { 0.8 };
            actors.push(person(reign, id, gesture, at, yaw));
            last = at[2];
        }
        // Under the last row, but never so near the eye that the words leave the picture: a
        // group that fills four rows put them in the bottom margin.
        names.push(([x, 0.0, (last + 0.03).min(0.2)], weight(reign, group)));
    }
    // The street comes to the door when it has had enough.
    let angry = if unrest >= 150 {
        (unrest / 60) as usize
    } else {
        0
    };
    let used: Vec<usize> = actors.iter().map(|actor| actor.id).collect();
    let rest = reign.grown.iter().copied().filter(|id| !used.contains(id));
    for (n, id) in rest.take(angry.min(14)).enumerate() {
        let (row, place) = (n / 7, n % 7);
        let x = (place as f32 - 3.0) * 0.062 + 0.02 * row as f32;
        let at = [x, -0.014, 0.245 + 0.05 * row as f32];
        let gesture = if n % 2 == 0 {
            Gesture::Argue
        } else {
            Gesture::Cheer
        };
        let turn = std::f32::consts::PI - 0.5 * x.signum();
        actors.push(person(reign, id, gesture, at, turn));
    }
    let eye = if angry > 0 {
        eye(0.05, 0.74, 0.42)
    } else {
        eye(0.0, 0.67, 0.38)
    };
    Set {
        props,
        actors,
        eye: Eye { pitch: 0.46, ..eye },
        indoors: true,
        names,
    }
}

fn eye(near: f32, wide: f32, tall: f32) -> Eye {
    Eye {
        at: [0.0, 0.082, near - 0.07],
        wide,
        tall,
        pitch: 0.4,
        yaw: 0.0,
    }
}

/// How two towns get on, in a word.
fn terms(reign: &Reign, other: usize, relation: i32) -> String {
    let word = if reign.campaign.at_war(reign.town, other) {
        "en guerra"
    } else if reign.campaign.has_pact(reign.town, other) {
        "pacto"
    } else {
        match relation {
            300.. => "amistad",
            -99..=299 => "trato",
            -499..=-100 => "recelo",
            _ => "rencor",
        }
    };
    format!("{}\n{word} {relation:+}", TOWN_NAMES[other])
}

/// Whoever rules each of the other towns, as near the table as they are good friends.
pub fn towns(reign: &Reign) -> Set {
    let host = &reign.host;
    let mut props = walls(host, Use::Hall);
    let table = [0.0, 0.0, 0.045];
    props.extend([
        thing(host, Thing::Rug, table, 0.0).sized(1.5),
        thing(host, Thing::Map, table, 0.0).sized(1.15),
        thing(host, Thing::Throne(reign.firm()), [0.0, 0.0, -0.15], 0.0),
        thing(
            host,
            Thing::Laws(reign.seat.laws),
            [0.0, -0.012, -0.196],
            0.0,
        )
        .sized(1.25),
    ]);
    let mut actors = Vec::new();
    if let Some(id) = reign.ruler {
        let at = [0.0, DAIS, -0.112];
        actors.push(person(reign, id, Gesture::Talk, at, 0.0));
    }
    let mut names = Vec::new();
    // At the sides first, where they are seen best.
    let places = [0.25, 0.75, 0.135, 0.865, 0.36, 0.64];
    for ((other, id, relation), turn) in reign.neighbours().into_iter().zip(places) {
        let far = 0.1 + 0.12 * (1_000 - relation.clamp(-1_000, 1_000)) as f32 / 2_000.0;
        let at = round(table, [far * 1.15, far * 0.62 + 0.03], turn);
        let gesture = if reign.campaign.at_war(reign.town, other) || relation < -500 {
            Gesture::Argue
        } else if relation >= 300 {
            Gesture::Talk
        } else {
            Gesture::Listen
        };
        let mut actor = person(reign, id, gesture, at, toward(at, table) * 0.85);
        actor.who.rules = true;
        actors.push(actor);
        names.push(([at[0], 0.0, at[2] + 0.018], terms(reign, other, relation)));
    }
    Set {
        props,
        actors,
        eye: Eye {
            at: [0.0, 0.078, -0.06],
            wide: 0.62,
            tall: 0.34,
            pitch: 0.48,
            yaw: 0.0,
        },
        indoors: true,
        names,
    }
}
