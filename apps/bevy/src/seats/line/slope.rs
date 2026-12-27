//! The hill of a family: a step for each generation, the house of the first at the top, the
//! living standing on theirs, a stone for each who has died, and a path from each to their
//! children. The step under the last is empty: it is for whoever comes next.
use super::super::life::props::form;
use super::super::set::{Actor, Eye, Gesture, Prop, Set, What};
use super::super::terrace;
use super::Kin;
use crate::people::Kit;
use crate::scenery::{Home, Point};

/// From the front of a step to the back.
pub const DEEP: f32 = 0.27;
/// How far back on their step people stand: the path to their children has the rest.
pub const BACK: f32 = 0.065;
/// From one step to the next.
pub const RISE: f32 = 0.075;
/// How much over the people looked at the eye is, to have those they come from in sight.
pub const ABOVE: f32 = 0.17;
/// Steps over and under the one looked at on which people are seen.
const NEAR: usize = 3;
/// Steps under the last generation: the one of whoever comes next.
const BELOW: usize = 1;

/// Where a step is. The last generation is over the middle of the stage.
fn step(kin: &Kin, row: i32) -> Point {
    let last = kin.rows.len() as i32 - 1;
    // Over the first of the family the hill is level.
    let up = (last - row.max(-1) + BELOW as i32) as f32;
    [0.0, up * RISE, (row - last) as f32 * DEEP]
}

pub fn set(kin: &Kin, row: usize) -> Set {
    let last = kin.rows.len() - 1;
    let row = row.min(last);
    let mut props = Vec::new();
    for n in -4..=(last + BELOW) as i32 {
        let at = step(kin, n);
        props.push(Prop::new(What::Terrace, at, 0.0));
        if n >= -1 {
            props.push(Prop::new(What::Wall, at, 0.0));
        }
        green(&mut props, at, n);
    }
    top(kin, &mut props);
    let (mut actors, mut names) = (Vec::new(), Vec::new());
    for (n, spots) in kin.rows.iter().enumerate() {
        let [_, y, z] = step(kin, n as i32);
        for spot in spots {
            let at = [spot.x, y, z - BACK];
            if let Some(parent) = spot.parent {
                let from = kin.rows[n - 1][parent].x;
                let [_, up, back] = step(kin, n as i32 - 1);
                let dx = ((spot.x - from) * 1000.0).round() as i16;
                props.push(Prop::new(What::Path(dx), [from, up, back], 0.0));
            }
            let person = kin.world.person(spot.id);
            if n == row {
                let years = match person.died {
                    Some(_) if person.age(0) == 0 => "murió sin cumplir 1".to_owned(),
                    Some(_) => format!("vivió {} años", person.age(0)),
                    None if kin.age(spot.id) == 0 => "menos de 1 año".to_owned(),
                    None => format!("{} años", kin.age(spot.id)),
                };
                let high = [at[0], at[1] + 0.012, at[2] + 0.05];
                names.push((high, format!("{}\n{years}", person.name(spot.id))));
            }
            if person.died.is_some() {
                stone(kin, &mut props, spot.id, at);
            } else if n.abs_diff(row) <= NEAR {
                let gesture = if n == row {
                    Gesture::Idle
                } else {
                    Gesture::Stand
                };
                let who = Kit::of(kin.world, spot.id).villager(false);
                actors.push(Actor::new(spot.id, who, gesture, at, spot.x * -0.5));
            }
            if kin.own == Some(spot.id) {
                props.push(Prop::kit(
                    "tool_banner",
                    [at[0] + 0.036, y, at[2] - 0.02],
                    0.0,
                ));
            }
        }
    }
    let [_, y, z] = step(kin, row as i32);
    let lamp = form(&kin.host, "prop_lamp");
    let side = (kin.rows[row].len() as f32 / 2.0 + 0.3) * 0.125;
    props.push(Prop::kit(lamp, [-side.min(0.61), y, z - BACK - 0.02], 0.0));
    Set {
        props,
        actors,
        eye: Eye {
            at: [0.0, y + ABOVE, z - BACK],
            wide: 1.16,
            tall: 0.6,
            pitch: 0.5,
            yaw: 0.0,
        },
        indoors: false,
        names,
    }
}

/// Where someone lies: a smaller stone for a child, a cross and flowers while it is recent.
pub fn stone(kin: &Kin, props: &mut Vec<Prop>, id: usize, at: Point) {
    let size = if kin.world.person(id).age(0) < 12 {
        0.7
    } else {
        1.0
    };
    let turn = ((id * 37 % 21) as f32 - 10.0) * 0.012;
    if kin.lately(id) {
        props.push(Prop::kit("prop_grave_cross", at, turn).sized(size));
        let by = [at[0] + 0.03, at[1], at[2] + 0.02];
        props.push(Prop::kit("nature_flowers", by, turn * 9.0).sized(0.5));
    } else {
        props.push(Prop::kit("prop_grave", at, turn).sized(size));
    }
}

/// Trees, bushes and stones at both ends of a step, the same every time.
fn green(props: &mut Vec<Prop>, at: Point, row: i32) {
    for n in 0..8_usize {
        let luck = crate::relief::scatter(n * 71 + (row + 9) as usize * 193 + 3) as usize;
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let far = 0.72 + (n / 2) as f32 * 0.27 + (luck % 100) as f32 / 500.0;
        if far > terrace::HALF - 0.12 {
            continue;
        }
        let z = at[2] + (luck / 100 % 100) as f32 / 1000.0 - 0.05;
        let plant = match luck % 7 {
            0 => "nature_pine",
            1 | 2 => "nature_oak",
            3 | 4 => "nature_bush",
            5 => "nature_flowers",
            _ => "nature_boulders",
        };
        let tree = crate::scenery::is_tree(plant);
        // Low at the edge of the people, so nobody is behind a tree.
        let plant = if tree && n < 2 { "nature_bush" } else { plant };
        let yaw = (luck % 628) as f32 / 100.0;
        props.push(Prop::kit(plant, [side * far, at[1], z], yaw));
    }
}

/// The house the family began in, or what is left of it when nobody is, and the woods behind.
fn top(kin: &Kin, props: &mut Vec<Prop>) {
    let [_, y, z] = step(kin, -1);
    let home = if kin.living.is_empty() {
        Home::Ruin
    } else {
        Home::House.in_look(kin.host.look)
    };
    props.push(Prop::kit(home.model(), [0.0, y, z - 0.05], 0.0));
    if let Some([hx, hy, hz]) = home.hearth() {
        props.push(Prop::new(What::Smoke, [hx, y + hy, z - 0.05 + hz], 0.0));
    }
    for (id, x, size) in [
        ("nature_bush", -0.19, 1.0),
        ("nature_flowers", 0.17, 1.0),
        ("nature_oak", -0.36, 1.2),
        ("nature_oak", 0.4, 1.1),
    ] {
        props.push(Prop::kit(id, [x, y, z - 0.02], x * 9.0).sized(size));
    }
    for n in 0..22_usize {
        let luck = crate::relief::scatter(n * 59 + 77) as usize;
        let x = (n as f32 - 10.5) * 0.17 + (luck % 100) as f32 / 1200.0;
        let back = z - 0.34 - (luck / 100 % 100) as f32 / 330.0;
        let tree = if luck.is_multiple_of(3) {
            "nature_oak"
        } else {
            "nature_pine"
        };
        let size = 1.2 + (luck / 7 % 50) as f32 / 100.0;
        props.push(Prop::kit(tree, [x, y, back], n as f32).sized(size));
    }
}
