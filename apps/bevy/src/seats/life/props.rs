//! What several scenes share: the room of a home, and the land and the neighbours' houses that
//! are seen behind whatever happens outdoors.
use super::Seen;
use crate::kit::forms::FORMS;
use crate::scenery::{Home, Point};
use crate::seats::furniture::Thing;
use crate::seats::ground::Ground;
use crate::seats::room::{Room, Use};
use crate::seats::set::{Eye, Prop, What};

/// Something of a room, as the era makes it.
pub fn thing(seen: &Seen, thing: Thing, at: Point, yaw: f32) -> Prop {
    Prop::new(What::Thing(thing, seen.look), at, yaw)
}

fn room(seen: &Seen, usage: Use) -> Prop {
    let look = seen.look;
    Prop::new(What::Room(Room { look, usage }), [0.0; 3], 0.0)
}

/// An object of the towns in the form this era gives it.
pub fn form(seen: &Seen, name: &'static str) -> &'static str {
    FORMS
        .iter()
        .find(|(thing, _)| *thing == name)
        .map_or(name, |(_, forms)| forms[usize::from(seen.look)])
}

/// A building of the towns (`civic`, `market`…) in the form this era gives it.
pub fn building(seen: &Seen, name: &str) -> &'static str {
    let id = if seen.look == crate::kit::forms::AGRARIAN {
        format!("building_{name}")
    } else {
        format!("era{}_{name}", seen.look)
    };
    crate::kit::find(&id)
        .or_else(|| crate::kit::find(&format!("building_{name}")))
        .map_or("building_house", |model| model.id)
}

/// The land out of doors: the ground, woods on the hills and a few houses of the town behind.
pub fn outdoors(seen: &Seen, ground: Ground, houses: bool) -> Vec<Prop> {
    let mut out = vec![Prop::new(What::Ground(ground), [0.0; 3], 0.0)];
    let on = |x: f32, z: f32| [x, ground.height(x, z) - 0.004, z];
    let town = seen.town();
    if houses {
        let [low, tall] = [Home::House, Home::Townhouse].map(|home| home.in_look(seen.look));
        for (n, (x, z, yaw)) in [
            (-0.62, -0.72, 0.5),
            (-0.18, -0.95, 0.12),
            (0.3, -0.86, -0.2),
            (0.72, -0.62, -0.7),
        ]
        .into_iter()
        .enumerate()
        {
            let home = if (n + town).is_multiple_of(3) {
                tall
            } else {
                low
            };
            out.push(Prop::kit(home.model(), on(x, z), yaw));
            if let Some([hx, hy, hz]) = home.hearth().filter(|_| (n + town).is_multiple_of(2)) {
                let (s, c) = f32::sin_cos(yaw);
                let [bx, by, bz] = on(x, z);
                let top = [bx + hx * c + hz * s, by + hy, bz + hz * c - hx * s];
                out.push(Prop::new(What::Smoke, top, n as f32));
            }
        }
    }
    // The woods: the same few trees in every scene of a town, so it is known by them.
    for n in 0..34_usize {
        let luck = crate::relief::scatter(n * 37 + town * 101 + 5) as usize;
        let turn = -0.25 + 1.5 * (n as f32 + 0.5) / 34.0;
        let far = 1.05 + (luck % 100) as f32 / 100.0 * 0.95;
        // Behind and at the sides, never between the eye and the scene.
        let a = std::f32::consts::PI * (0.5 + turn);
        let (x, z) = (far * a.sin() * 1.05, far * a.cos() - 0.15);
        let tree = if luck.is_multiple_of(3) {
            "nature_pine"
        } else {
            "nature_oak"
        };
        let size = 1.1 + (luck / 100 % 60) as f32 / 100.0;
        if z < 0.12 {
            out.push(Prop::kit(tree, on(x, z), (luck % 628) as f32 / 100.0).sized(size));
        }
    }
    for n in 0..9_usize {
        let luck = crate::relief::scatter(n * 53 + town * 17 + 2) as usize;
        let side = if n % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * (0.42 + (luck % 100) as f32 / 260.0);
        let z = -0.45 + (luck / 100 % 100) as f32 / 160.0;
        let plant = ["nature_flowers", "nature_bush", "nature_boulders"][luck % 3];
        out.push(Prop::kit(plant, on(x, z), (luck % 628) as f32 / 100.0));
    }
    out
}

/// Four walls on a piece of the town's land, a little over the grass.
pub fn walls(seen: &Seen, usage: Use) -> Vec<Prop> {
    let mut out = outdoors(seen, Ground::Meadow, false);
    for prop in &mut out {
        prop.at[1] -= 0.014;
    }
    // Before the door: stones to step on, a bed of greens and somebody pecking about.
    let near = 0.2;
    for (n, (x, z)) in [(-0.02, 0.03), (0.012, 0.075), (-0.012, 0.125), (0.02, 0.18)]
        .into_iter()
        .enumerate()
    {
        let at = [x, -0.014, near + z];
        out.push(Prop::new(What::Step, at, n as f32));
    }
    for (id, x, z, size) in [
        ("nature_vegetables", 0.17, 0.085, 0.36),
        ("nature_flowers", -0.17, 0.045, 0.9),
        ("nature_bush", -0.26, 0.09, 1.0),
        ("animal_hen", 0.075, 0.09, 1.0),
        ("animal_hen", -0.09, 0.1, 1.0),
    ] {
        out.push(Prop::kit(id, [x, -0.014, near + z], x * 7.0).sized(size));
    }
    out.push(room(seen, usage));
    out
}

/// The eye of a room.
pub fn indoors_eye(usage: Use) -> Eye {
    match usage {
        Use::Home => Eye {
            at: [0.0, 0.066, -0.01],
            wide: 0.54,
            tall: 0.27,
            pitch: 0.36,
            yaw: 0.0,
        },
        Use::Shop => Eye {
            at: [0.0, 0.07, -0.01],
            wide: 0.58,
            tall: 0.29,
            pitch: 0.36,
            yaw: 0.0,
        },
        Use::Hall => Eye {
            at: [0.0, 0.064, -0.01],
            wide: 0.62,
            tall: 0.34,
            pitch: 0.42,
            yaw: 0.0,
        },
        Use::Chapel => Eye {
            at: [0.0, 0.09, -0.04],
            wide: 0.55,
            tall: 0.36,
            pitch: 0.36,
            yaw: 0.0,
        },
    }
}

/// The eye out of doors: low, so the land and the sky are seen behind the people.
pub fn outdoors_eye(wide: f32) -> Eye {
    Eye {
        at: [0.0, 0.066, 0.0],
        wide,
        tall: wide * 0.55,
        pitch: 0.21,
        yaw: 0.0,
    }
}
