//! Stories of a whole town, and of its trade by sea.
use strata_sim::campaign::EventKind;
use strata_sim::demo_world::TOWN_NAMES;

use super::super::furniture::Thing;
use super::super::ground::Ground;
use super::super::life::props::{building, form, outdoors, thing};
use super::super::set::{toward, Blow, Gesture, Prop, Set, What};
use super::told::{eye, scene, under, wings, year, Told};
use crate::kit::figures::{Hold, Trade};
use crate::scenery::Home;

/// The landing with a ship of the era.
fn landing(told: &Told) -> Vec<Prop> {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Shore, true);
    props.push(thing(host, Thing::Tide, [0.0, 0.0, 0.07], 0.0));
    props.push(Prop::kit("prop_dock", [-0.16, 0.0, 0.13], 0.0));
    props.push(Prop::kit(
        form(host, "prop_fishing_boat"),
        [0.12, 0.0, 0.17],
        1.25,
    ));
    props
}

/// A merchant with more than they left with: the chest full and the cargo going ashore.
pub fn magnate(told: &Told) -> Set {
    let host = &told.host;
    let lead = told.story.cast[0];
    let mut props = landing(told);
    props.push(Prop::kit(
        building(host, "market"),
        [-0.24, 0.0, -0.3],
        0.35,
    ));
    props.push(thing(host, Thing::Chest(3), [0.075, 0.0, -0.03], -0.3).sized(1.5));
    for (id, x, z, yaw) in [
        ("prop_crate", 0.17, -0.09, 0.2),
        ("prop_crate", 0.225, -0.075, 0.6),
        ("prop_barrel", 0.2, -0.13, 0.0),
        ("prop_barrel", 0.135, -0.135, 0.4),
        ("prop_sacks", 0.265, -0.13, -0.3),
    ] {
        props.push(Prop::kit(form(host, id), [x, 0.0, z], yaw));
    }
    let at = [0.0, 0.0, 0.0];
    let mut boss = told.person(lead, Gesture::Cheer, at, 0.15);
    boss.who.trade = Trade::Commerce;
    let mut actors = vec![boss];
    for (n, &id) in told.folk(3, &[lead]).iter().enumerate() {
        let z = -0.055 - 0.025 * n as f32;
        let porter = told.person(id, Gesture::Carry, [0.11, 0.0, z], 0.0);
        actors.push(porter.walking([-0.2, 0.0, z], 7.0 + n as f32));
    }
    let names = vec![(under(at), trips(told, lead))];
    scene(
        props,
        actors,
        names,
        eye([0.02, 0.075, 0.0], 0.58, 0.32),
        false,
    )
}

fn trips(told: &Told, id: usize) -> String {
    let voyages = told
        .campaign
        .merchant_record(id)
        .map_or(0, |record| record.voyages);
    format!("{}\n{voyages} viajes", told.name(id))
}

/// A merchant who has lost by it: the ship tied up, the chest empty and nobody loading.
pub fn broke(told: &Told) -> Set {
    let host = &told.host;
    let lead = told.story.cast[0];
    let mut props = landing(told);
    props.push(thing(host, Thing::Chest(0), [0.085, 0.0, -0.01], -0.4).sized(1.5));
    props.push(Prop::kit(
        form(host, "prop_crate"),
        [-0.115, 0.0, -0.07],
        0.4,
    ));
    props.push(thing(host, Thing::Stool, [0.0, 0.0, -0.015], 0.0));
    let at = [0.0, 0.0, -0.015];
    let mut boss = told.person(lead, Gesture::SitHungry, at, 0.35);
    boss.who.trade = Trade::Commerce;
    let names = vec![([0.0, 0.0, 0.02], trips(told, lead))];
    scene(
        props,
        vec![boss],
        names,
        eye([0.0, 0.07, 0.0], 0.5, 0.3),
        false,
    )
}

/// A grave, and as many as came: whoever paid for it stands closest.
pub fn funeral(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Meadow, false);
    props.push(Prop::kit(building(host, "chapel"), [0.0, 0.0, -0.43], 0.0));
    let spot = [0.0, 0.0, -0.05];
    props.push(Prop::kit("prop_grave_cross", spot, 0.0));
    for (n, x) in [-0.055, -0.025, 0.028, 0.058].into_iter().enumerate() {
        props.push(Prop::kit("nature_flowers", [x, 0.0, -0.015], n as f32).sized(0.42));
    }
    for x in [-0.1, 0.1] {
        props.push(thing(host, Thing::Candle, [x, 0.0, -0.085], 0.0).sized(1.6));
    }
    let mut came = told.story.cast.clone();
    came.retain(|&id| told.age(id) >= 3 && told.lived(id));
    came.truncate(30);
    let gestures = [
        Gesture::Grieve,
        Gesture::Grieve,
        Gesture::Pray,
        Gesture::Listen,
    ];
    let actors = wings(told, &came, spot, 0.125, &gestures);
    let burial = told.first(EventKind::Funeral).and_then(|event| event.cause);
    let dead = burial.and_then(|id| told.campaign.event(id));
    let names = dead
        .and_then(|event| event.actors.first())
        .map(|&id| {
            let words = format!("{}\n{} años", told.name(id), told.age(id));
            ([0.0, 0.0, -0.005], words)
        })
        .into_iter()
        .collect();
    let rows = came.len().div_ceil(6) as f32;
    let wide = 0.5 + 0.055 * rows;
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.085, -0.03], wide, 0.34),
        false,
    )
}

/// The towns a text says won and lost a war.
fn sides(text: &str) -> Option<[usize; 2]> {
    let (winner, rest) = text.split_once(" vence a ")?;
    let (loser, _) = rest.split_once(" y cobra")?;
    let town = |name: &str| TOWN_NAMES.iter().position(|town| *town == name);
    Some([town(winner)?, town(loser)?])
}

/// The coins that the text of a peace says were paid: a town with nothing pays nothing.
fn tribute(text: &str) -> u64 {
    let after = text.split_once(" cobra ").map_or("", |(_, after)| after);
    let coins = after.split(' ').next().unwrap_or("");
    coins.replace('.', "").parse().unwrap_or(0)
}

/// The field after a war: who won it, who lost it and the coin between the two.
pub fn victory(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Meadow, false);
    props.push(Prop::kit("disaster_war_camp", [-0.27, 0.0, -0.27], 0.4));
    props.push(Prop::kit("disaster_barricade", [0.24, 0.0, -0.21], -0.4));
    props.push(Prop::kit("disaster_smoulder", [0.31, 0.0, -0.33], 0.0));
    let paid = told.events().map(|event| tribute(&event.text)).max();
    let chest = match paid.unwrap_or(0) {
        0 => 0,
        1..200 => 1,
        200..1_000 => 2,
        _ => 3,
    };
    props.push(thing(host, Thing::Chest(chest), [0.0, 0.0, -0.015], 0.0).sized(1.6));
    for (n, (x, z)) in [(0.09, -0.12), (0.15, 0.06), (0.05, -0.17)]
        .into_iter()
        .enumerate()
    {
        props.push(Prop::kit("tool_spear", [x, 0.0, z], n as f32));
    }
    let mut actors = Vec::new();
    let mut names = Vec::new();
    let ended = told.events().find_map(|event| sides(&event.text));
    if let Some([winner, loser]) = ended {
        for (town, side, words) in [
            (winner, -1.0_f32, "vence"),
            (
                loser,
                1.0,
                if chest > 0 {
                    "paga"
                } else {
                    "no tiene qué pagar"
                },
            ),
        ] {
            let won = side < 0.0;
            for (n, &id) in told.folk_of(town, 8, &[]).iter().enumerate() {
                let (row, place) = (n / 3, n % 3);
                let at = [
                    side * (0.1 + 0.055 * row as f32 + 0.012 * place as f32),
                    0.0,
                    0.055 - 0.06 * place as f32,
                ];
                let gesture = match (won, n % 3) {
                    (true, _) => Gesture::Cheer,
                    (false, 0) => Gesture::Grieve,
                    (false, _) => Gesture::Stand,
                };
                actors.push(told.person(id, gesture, at, -side * 1.1));
            }
            names.push((
                [side * 0.15, 0.0, 0.085],
                format!("{}\n{words}", TOWN_NAMES[town]),
            ));
        }
        props.push(Prop::kit("tool_banner", [-0.075, 0.0, -0.08], 0.5));
        props.push(Prop::kit("tool_banner", [-0.235, 0.0, 0.0], 0.8));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.075, -0.03], 0.58, 0.28),
        false,
    )
}

/// High water, and a wall of earth that keeps it from the houses.
pub fn dikes(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Shore, true);
    let house = Home::House.in_look(host.look).model();
    for (x, yaw) in [(-0.23, 0.25), (0.02, 0.05), (0.25, -0.2)] {
        props.push(Prop::kit(house, [x, 0.0, -0.25], yaw));
    }
    for n in 0..7 {
        let x = -0.36 + 0.12 * n as f32;
        props.push(Prop::kit("prop_levee", [x, 0.0, 0.1], 0.0).sized(0.66));
    }
    props.push(thing(host, Thing::Tide, [0.0, 0.0, 0.115], 0.0));
    for (id, x, z, yaw) in [
        ("prop_barrel", -0.17, 0.25, 0.5),
        ("prop_crate", 0.14, 0.22, 0.9),
    ] {
        // Adrift, half under.
        props.push(Prop::kit(form(host, id), [x, -0.018, z], yaw));
    }
    props.push(thing(host, Thing::Sacks(9), [-0.2, 0.0, -0.06], 0.2));
    let gestures = [
        Gesture::Cheer,
        Gesture::Talk,
        Gesture::Cheer,
        Gesture::Listen,
    ];
    let mut actors = Vec::new();
    for (n, &id) in told.folk(8, &[]).iter().enumerate() {
        let (row, place) = (n / 4, n % 4);
        let at = [
            -0.105 + 0.075 * place as f32 + 0.03 * row as f32,
            0.0,
            0.02 - 0.075 * row as f32,
        ];
        actors.push(told.person(id, gestures[n % 4], at, 0.5 - 0.35 * place as f32));
    }
    scene(
        props,
        actors,
        Vec::new(),
        eye([0.0, 0.065, 0.0], 0.62, 0.36),
        false,
    )
}

/// What the disaster left, the grain an ally sent and what came after: a town that rebuilt has
/// its first house going up, and one that did not has only what fell.
pub fn chain(told: &Told) -> Set {
    let host = &told.host;
    let relief = told.first(EventKind::Relief);
    let root = relief.and_then(|event| told.campaign.event(event.cause?));
    let kind = root.map(|event| event.kind);
    let house = Home::House.in_look(host.look).model();
    let ground = match kind {
        Some(EventKind::Flood) => Ground::Shore,
        Some(EventKind::Blight | EventKind::Weather | EventKind::Harvest) => Ground::Field,
        _ => Ground::Yard,
    };
    let mut props = outdoors(host, ground, false);
    let spots = [
        (-0.25, -0.17, 0.4),
        (-0.02, -0.27, 0.0),
        (0.25, -0.2, -0.35),
    ];
    let rebuilt = told.first(EventKind::Rebuild).is_some();
    // The last house is the one that goes up again.
    let hurt = &spots[..if rebuilt { 2 } else { 3 }];
    let stricken = match kind {
        Some(EventKind::Flood) => {
            props.push(Prop::kit(
                form(host, "prop_rowboat"),
                [0.27, 0.0, 0.1],
                -0.6,
            ));
            What::Kit(form(host, "disaster_flood_house"))
        }
        Some(EventKind::Fire) => {
            props.push(Prop::kit("disaster_smoulder", [-0.14, 0.0, -0.2], 0.0));
            What::Struck(house, Blow::Charred)
        }
        Some(EventKind::Volcano) => {
            let foot = [0.16, -0.03, -1.7];
            props.push(thing(host, Thing::Peak, foot, 0.2));
            let mouth = [foot[0], foot[1] + 0.43, foot[2]];
            props.push(Prop::kit("disaster_smoke", mouth, 0.0).sized(2.4));
            What::Struck(house, Blow::Ashen)
        }
        Some(EventKind::Epidemic | EventKind::Illness) => {
            props.push(Prop::kit("disaster_quarantine", [-0.13, 0.0, -0.09], 0.2));
            for (n, x) in [0.08, 0.14, 0.2].into_iter().enumerate() {
                props.push(Prop::kit(
                    "prop_grave_cross",
                    [x, 0.0, -0.13],
                    n as f32 * 0.1,
                ));
            }
            What::Kit(house)
        }
        _ => {
            props.push(Prop::kit("disaster_blight_field", [0.12, 0.0, -0.12], 0.1));
            What::Kit(house)
        }
    };
    for &(x, z, yaw) in hurt {
        props.push(Prop::new(stricken, [x, 0.0, z], yaw));
    }
    if rebuilt {
        let (x, z, yaw) = spots[2];
        props.push(Prop::new(What::Raised(house, 4), [x, 0.0, z], yaw));
        props.push(Prop::kit(
            form(host, "prop_logpile"),
            [0.14, 0.0, -0.1],
            0.3,
        ));
    }
    props.push(Prop::kit(form(host, "prop_cart"), [-0.15, 0.0, 0.0], 1.2));
    props.push(thing(host, Thing::Sacks(10), [0.0, 0.0, -0.075], 0.15));
    let folk = told.folk(7, &[]);
    let mut actors = Vec::new();
    for (n, &id) in folk.iter().enumerate() {
        actors.push(match n {
            0 | 1 => {
                let z = 0.045 + 0.028 * n as f32;
                let carry = told.person(id, Gesture::Carry, [-0.12, 0.0, z], 0.0);
                carry.walking([0.05, 0.0, z - 0.06], 6.0 + n as f32)
            }
            _ => {
                let x = 0.085 + 0.055 * (n - 2) as f32 * 0.8;
                let at = [x, 0.0, 0.03 - 0.05 * ((n - 2) % 2) as f32];
                let gesture = [Gesture::Grieve, Gesture::Buy, Gesture::Listen][n % 3];
                told.person(id, gesture, at, -1.2)
            }
        });
    }
    let mut names = Vec::new();
    if let Some((ally, _)) = relief.and_then(|event| event.text.split_once(" envía ")) {
        names.push((
            [-0.15, 0.0, 0.07],
            format!("Socorro de {ally}\n{}", year(told.day)),
        ));
    }
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.085, -0.07], 0.64, 0.32),
        false,
    )
}

/// The archive on fire, a chain of buckets, and in the heap as many books as ways of doing
/// things the town forgot.
pub fn books(told: &Told) -> Set {
    let host = &told.host;
    let mut props = outdoors(host, Ground::Plaza, true);
    props.push(Prop::kit(building(host, "civic"), [0.13, 0.0, -0.33], -0.2));
    for (x, z, size) in [(0.05, -0.23, 0.9), (0.2, -0.25, 1.1), (0.13, -0.24, 0.8)] {
        props.push(Prop::kit("disaster_flames", [x, 0.0, z], x * 9.0).sized(size));
    }
    props.push(Prop::kit("disaster_smoke", [0.13, 0.12, -0.36], 0.0).sized(1.2));
    // Only what comes after the fire is its work.
    let lost = told
        .events()
        .skip_while(|event| !event.text.starts_with("Arden los libros"))
        .skip(1)
        .filter(|event| event.kind == EventKind::Discovery && event.text.contains(" pierde "))
        .count();
    let heap = [0.055, 0.0, 0.0];
    let count = (4 + 3 * lost).min(24) as u8;
    props.push(thing(host, Thing::Books(count), heap, 0.3).sized(1.25));
    props.push(Prop::kit(form(host, "prop_well"), [-0.24, 0.0, -0.1], 0.2));
    let mut actors = Vec::new();
    for (n, &id) in told.folk(8, &[]).iter().enumerate() {
        let actor = match n {
            0..=3 => {
                let at = [-0.185 + 0.058 * n as f32, 0.0, -0.055 - 0.022 * n as f32];
                let mut actor = told.person(id, Gesture::Talk, at, 1.2);
                actor.who.holds = Hold::Bucket;
                actor
            }
            _ => {
                let (x, z) = [
                    (-0.045, 0.045),
                    (0.15, 0.03),
                    (0.215, -0.02),
                    (-0.11, 0.055),
                ][n - 4];
                let at = [x, 0.0, z];
                let gesture = if n % 2 == 0 {
                    Gesture::Grieve
                } else {
                    Gesture::Argue
                };
                told.person(id, gesture, at, toward(at, heap))
            }
        };
        actors.push(actor);
    }
    let words = match lost {
        1 => "1 saber olvidado".to_owned(),
        n => format!("{n} saberes olvidados"),
    };
    let names = vec![(
        [0.055, 0.0, 0.05],
        format!("{}\n{words}", TOWN_NAMES[told.town]),
    )];
    scene(
        props,
        actors,
        names,
        eye([0.0, 0.085, -0.07], 0.58, 0.3),
        false,
    )
}
