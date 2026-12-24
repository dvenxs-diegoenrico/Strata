//! People as small block figures (ART_BIBLE §06: silhouette first, compact bodies, a big readable
//! head, identity from hair or headwear, clothing and one defining tool). One `Look` describes a
//! person: skin, hair, clothes, headwear and what they carry; `figure` builds it. They are drawn
//! in figure units (16 units tall, see `tools::U`) so a figure matches `people::HEIGHT`.
use super::tools::{self, U};
use super::{Builder, Frame, Model};

#[derive(Clone, Copy, PartialEq)]
enum Hat {
    None,
    /// Wide straw hat of field and sea workers.
    Straw,
    /// Soft cap of town trades.
    Cap,
    /// Headscarf tied at the back.
    Scarf,
    /// Hood of the devout.
    Hood,
    /// Iron cap of the watch and the mines.
    Helmet,
    /// Circlet of whoever rules the town.
    Crown,
}

/// A tool as `tools` draws it: in a frame, which here is the figure's hand.
type Tool = fn(&mut Builder, &Frame);

#[derive(Clone, Copy)]
struct Look {
    skin: &'static str,
    hair: &'static str,
    /// Cloth family of the palette (`indigo`, `madder`, `ochre`...): the shirt or robe.
    cloth: &'static str,
    legs: &'static str,
    hat: Hat,
    /// Color of the hat, hood or scarf.
    hat_color: &'static str,
    long_hair: bool,
    beard: bool,
    /// An apron of this color over the front.
    apron: Option<&'static str>,
    /// A robe down to the feet instead of legs.
    robe: bool,
    /// Size against an adult (a child is 0.7).
    size: f32,
    /// The tool is carried, not worked with: a balance, a banner or a bucket is never swung.
    carries: bool,
    /// The tool in the right hand and where along its handle it is held (at most 5.9, or the
    /// tool's foot would sink into the ground).
    tool: Option<(Tool, f32)>,
}

const PLAIN: Look = Look {
    skin: "c",
    hair: "hair_brown",
    cloth: "undyed",
    legs: "cloth_charcoal",
    hat: Hat::None,
    hat_color: "thatch_mid",
    long_hair: false,
    beard: false,
    apron: None,
    robe: false,
    size: 1.0,
    carries: false,
    tool: None,
};

/// What a figure's arms do when they are not swinging with the walk or working a tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Arms {
    /// At the sides, swinging with the stride; the right one holds the tool.
    #[default]
    Swing,
    /// The right arm thrown up: making a point in an argument.
    RightUp,
    /// Both arms up: celebrating.
    BothUp,
    /// Both hands over the face: grieving.
    Face,
    /// The right hand at the mouth, with something to eat.
    Mouth,
}

/// How a figure holds itself at one drawing of its loop.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Stride, -1 to 1: the left leg forward and the right back, and the reverse.
    pub stride: f32,
    /// How far the body rides up on the passing leg, in figure units.
    pub bob: f32,
    /// The tool arm: 0 at rest, positive raised and drawn back, negative brought down forward.
    pub swing: f32,
    pub arms: Arms,
    /// Sitting on the ground, legs out in front: the sick on their doorstep.
    pub sit: bool,
    /// Lying on the back, head toward where the figure faces: asleep.
    pub lie: bool,
    /// A sack on the back: carrying the harvest home.
    pub load: bool,
}

impl Pose {
    pub const REST: Pose = Pose {
        stride: 0.0,
        bob: 0.0,
        swing: 0.0,
        arms: Arms::Swing,
        sit: false,
        lie: false,
        load: false,
    };

    /// The drawing at `step` of the twelve of a loop ("animación en dos": held drawings, strong
    /// pose changes). The first half walks; the second half works with the tool, if there is
    /// one, and otherwise keeps walking.
    pub fn at(step: u32, works: bool) -> Pose {
        let step = step % super::motion::STEPS;
        if works && step >= 6 {
            // Raise, hold, strike, hold, recover.
            let swing = [0.5, 1.0, 1.0, -1.0, -1.0, -0.3][(step - 6) as usize];
            return Pose {
                bob: if swing < 0.0 { -0.3 } else { 0.2 },
                swing,
                ..Pose::REST
            };
        }
        let stride = [0.0, 0.8, 1.0, 0.0, -0.8, -1.0][(step % 6) as usize];
        Pose {
            stride,
            bob: if stride == 0.0 { 0.35 } else { 0.0 },
            ..Pose::REST
        }
    }
}

fn figure(b: &mut Builder, look: &Look) {
    let pose = match b.step {
        Some(step) => Pose::at(step, look.tool.is_some() && !look.carries),
        None => Pose::REST,
    };
    posed(b, look, pose);
}

fn posed(b: &mut Builder, look: &Look, pose: Pose) {
    let k = U * look.size;
    // Seated, everything from the hips up comes down by the length of the legs.
    let bob = if pose.sit { -3.5 } else { pose.bob };
    let first = b.mesh.positions.len();
    let skin = b.color(&format!("skin_{}", look.skin));
    let skin_shade = b.color(&format!("skin_{}_shade", look.skin));
    let hair = b.color(look.hair);
    let cloth = b.color(&format!("cloth_{}", look.cloth));
    let cloth_dark = b.color(&format!("cloth_{}_dark", look.cloth));
    let cloth_light = b.color(&format!("cloth_{}_light", look.cloth));
    let legs = b.color(look.legs);
    let shoe = b.color("wood_dark");
    let ink = b.color("ink");
    // Everything from the hips up rides the bob of the walk.
    let solid = |b: &mut Builder, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: [f32; 4]| {
        let y = if y >= 3.4 { y + bob } else { y };
        b.block(
            [x * k, y * k, z * k],
            0.0,
            [w * k, h * k, d * k],
            c,
            Some(c),
        );
    };

    // Legs and shoes, or the skirt of a robe.
    // When the body rides up, the legs reach up with it, so no gap opens at the hips.
    let reach = bob.max(0.0);
    if pose.sit {
        // Legs out in front, flat on the ground.
        let cover = if look.robe { cloth_dark } else { legs };
        for side in [-1.0, 1.0] {
            solid(b, side * 1.3, 0.0, 2.6, 1.9, 1.3, 4.6, cover);
            solid(b, side * 1.3, 0.0, 5.2, 2.0, 1.7, 0.9, shoe);
        }
    } else if look.robe {
        // A robe hides the legs: the skirt swings a little from side to side with each step.
        let sway = pose.stride * 0.35;
        solid(b, sway, 0.0, 0.0, 5.4, 4.5 + reach, 3.4, cloth_dark);
        solid(b, sway, 0.0, 0.3, 4.0, 0.7, 3.6, shoe);
    } else {
        for side in [-1.0, 1.0] {
            // The left leg leads on a positive stride; the foot that travels is off the ground.
            let forward = -side * pose.stride;
            let lift = if forward > 0.0 && forward < 1.0 {
                0.6
            } else {
                0.0
            };
            solid(
                b,
                side * 1.3,
                0.9 + lift,
                forward * 1.4,
                1.9,
                3.6 - lift + reach,
                2.2,
                legs,
            );
            solid(
                b,
                side * 1.3,
                lift,
                0.3 + forward * 1.4,
                2.0,
                0.9,
                2.9,
                shoe,
            );
        }
    }
    // Torso, with a lighter collar line and an optional apron.
    solid(b, 0.0, 4.5, 0.0, 5.2, 5.0, 3.0, cloth);
    solid(b, 0.0, 9.0, 0.0, 3.4, 0.6, 2.6, cloth_light);
    if let Some(apron) = look.apron {
        let apron = b.color(apron);
        solid(b, 0.0, 3.4, 1.35, 3.6, 5.0, 0.5, apron);
    }
    // Arms. By default the left swings against the left leg and the right holds the tool and
    // works it; the other poses lift them.
    let shoulder = |side: f32| [side * 3.2 * k, (9.0 + bob) * k, 0.0];
    let reach_to = |b: &mut Builder, side: f32, elbow: [f32; 3], hand: [f32; 3]| {
        let at = |p: [f32; 3]| [p[0] * k, (p[1] + bob) * k, p[2] * k];
        b.beam(shoulder(side), at(elbow), 1.4 * k, cloth_dark);
        b.beam(at(elbow), at(hand), 1.2 * k, skin);
    };
    let left_up = matches!(pose.arms, Arms::BothUp);
    let right_up = matches!(pose.arms, Arms::BothUp | Arms::RightUp);
    match pose.arms {
        Arms::Face => {
            for side in [-1.0, 1.0] {
                reach_to(b, side, [side * 3.4, 7.4, 1.8], [side * 1.2, 11.2, 2.7]);
            }
        }
        _ if left_up => reach_to(b, -1.0, [-4.2, 12.2, 0.2], [-4.6, 16.2, 0.4]),
        _ => {
            let left = 0.3 - pose.stride * 1.6;
            reach_to(b, -1.0, [-3.5, 5.6, left], [-3.5, 4.6, left * 1.2 + 0.1]);
        }
    }
    // A seated or sleeping figure has put its tool down.
    let tool = look
        .tool
        .filter(|_| !pose.sit && !pose.lie && pose.arms != Arms::Face);
    match (pose.arms, tool) {
        (Arms::Face, _) => {}
        (Arms::Mouth, _) => {
            reach_to(b, 1.0, [3.4, 7.2, 1.6], [1.6, 10.4, 2.6]);
            let bread = b.color("pale_gold");
            solid(b, 1.6, 10.0, 3.1, 1.3, 1.0, 1.0, bread);
        }
        (_, None) if right_up => reach_to(b, 1.0, [4.2, 12.2, 0.2], [4.6, 16.2, 0.4]),
        (_, None) => {
            let right = 0.3 + pose.stride * 1.6;
            reach_to(b, 1.0, [3.5, 5.6, right], [3.5, 4.6, right * 1.2 + 0.1]);
        }
        (_, Some((tool, grip))) => {
            // An arm thrown up with a tool in it raises the tool, as in the working swing.
            let swing = if right_up { 1.0 } else { pose.swing };
            let (up, down) = (swing.max(0.0), (-swing).max(0.0));
            let hand = [
                3.5,
                6.0 + 3.2 * up - 0.8 * down,
                2.2 - 0.6 * up + 0.9 * down,
            ];
            reach_to(b, 1.0, [3.5, hand[1] + 0.6, hand[2] - 0.5], hand);
            // The frame's origin is placed so that the handle passes through the hand at
            // `grip`; raised, the tool tips back over the shoulder, and it comes down leaning
            // forward.
            let lean = 0.16 - 0.55 * swing;
            let origin = [
                hand[0] * k,
                (hand[1] + bob) * k - grip * k * lean.cos(),
                hand[2] * k - grip * k * lean.sin() + 0.5 * k,
            ];
            tool(b, &Frame::at(origin, k, lean, 0.0));
        }
    }
    if pose.load {
        // A sack of grain on the back, tied at the top.
        let (sack, knot) = (b.color("thatch_mid"), b.color("thatch_dark"));
        solid(b, 0.0, 5.2, -2.7, 4.4, 4.2, 2.4, sack);
        solid(b, 0.0, 9.4, -2.7, 2.0, 0.8, 1.6, knot);
    }

    // Head: big enough to read at a few pixels, with two eyes and a shaded jaw line.
    solid(b, 0.0, 9.6, 0.0, 4.4, 4.0, 4.2, skin);
    solid(b, 0.0, 9.6, 0.0, 3.6, 0.5, 4.3, skin_shade);
    for side in [-1.0, 1.0] {
        let x = side * 1.05;
        b.face(
            &[
                [(x - 0.4) * k, (11.3 + bob) * k, 2.13 * k],
                [(x + 0.4) * k, (11.3 + bob) * k, 2.13 * k],
                [(x + 0.4) * k, (12.2 + bob) * k, 2.13 * k],
                [(x - 0.4) * k, (12.2 + bob) * k, 2.13 * k],
            ],
            ink,
            [0.0, 11.0 * k, 0.0],
        );
    }
    if look.beard {
        solid(b, 0.0, 9.5, 1.7, 3.2, 1.5, 0.9, hair);
    }
    // Hair: a cap of hair, a fringe and the back; long hair falls to the shoulders.
    let hooded = matches!(look.hat, Hat::Hood | Hat::Scarf);
    if !hooded {
        solid(b, 0.0, 13.5, -0.1, 4.8, 1.0, 4.7, hair);
        solid(b, 0.0, 12.8, 1.9, 4.8, 0.8, 0.7, hair);
        let fall = if look.long_hair { 5.4 } else { 3.0 };
        solid(b, 0.0, 13.6 - fall, -2.0, 4.8, fall, 0.9, hair);
        if look.long_hair {
            for side in [-1.0, 1.0] {
                solid(b, side * 2.3, 9.4, -0.6, 0.7, 4.2, 2.6, hair);
            }
        }
    }
    let hat = b.color(look.hat_color);
    match look.hat {
        Hat::None => {}
        Hat::Straw => {
            let band = b.color("thatch_dark");
            b.prism(
                [0.0, (14.3 + bob) * k, 0.0],
                4.4 * k,
                0.4 * k,
                8,
                hat,
                hat,
                0.4,
            );
            b.prism(
                [0.0, (14.7 + bob) * k, 0.0],
                2.3 * k,
                0.5 * k,
                8,
                band,
                band,
                0.4,
            );
            b.cone([0.0, (15.2 + bob) * k, 0.0], 2.3 * k, 1.3 * k, 8, hat, 0.4);
        }
        Hat::Cap => {
            solid(b, 0.0, 14.4, -0.1, 5.0, 1.3, 4.9, hat);
            solid(b, 0.0, 14.4, 2.6, 3.6, 0.4, 1.4, hat);
        }
        Hat::Scarf => {
            solid(b, 0.0, 12.9, -0.1, 4.9, 1.7, 4.8, hat);
            solid(b, 0.0, 9.8, -2.0, 4.9, 3.6, 1.0, hat);
            solid(b, 0.0, 9.0, -2.4, 1.6, 1.6, 0.8, hat);
        }
        Hat::Hood => {
            solid(b, 0.0, 12.9, -0.2, 5.2, 1.9, 5.0, hat);
            solid(b, 0.0, 9.0, -2.1, 5.2, 4.2, 1.1, hat);
            for side in [-1.0, 1.0] {
                solid(b, side * 2.4, 9.4, 0.0, 0.6, 3.8, 4.6, hat);
            }
            b.cone(
                [0.0, (14.8 + bob) * k, -0.6 * k],
                2.0 * k,
                1.6 * k,
                4,
                hat,
                0.785,
            );
        }
        Hat::Helmet => {
            let trim = b.color("brass");
            solid(b, 0.0, 13.4, 0.0, 5.0, 1.5, 4.9, hat);
            solid(b, 0.0, 13.2, 0.0, 5.3, 0.5, 5.2, trim);
            b.cone(
                [0.0, (14.9 + bob) * k, 0.0],
                1.6 * k,
                1.2 * k,
                4,
                hat,
                0.785,
            );
        }
        Hat::Crown => {
            b.prism(
                [0.0, (14.5 + bob) * k, 0.0],
                2.3 * k,
                0.9 * k,
                6,
                hat,
                hair,
                0.0,
            );
            for n in 0..6 {
                let a = n as f32 * std::f32::consts::TAU / 6.0;
                let at = [2.0 * k * a.cos(), (15.4 + bob) * k, 2.0 * k * a.sin()];
                b.cone(at, 0.55 * k, 0.9 * k, 4, hat, a);
            }
        }
    }
    if pose.lie {
        // Asleep: the same figure laid on its back, head toward where it faced.
        // The back of the figure, whatever it wears, rests on the ground.
        let back = b.mesh.positions[first..]
            .iter()
            .map(|p| p[2])
            .fold(f32::MAX, f32::min);
        for p in &mut b.mesh.positions[first..] {
            *p = [p[0], p[2] - back, p[1]];
        }
        for n in &mut b.mesh.normals[first..] {
            *n = [n[0], n[2], n[1]];
        }
        // Swapping two axes mirrors the figure, which turns every triangle inside out.
        let from = b
            .mesh
            .indices
            .iter()
            .position(|&i| i as usize >= first)
            .unwrap_or(b.mesh.indices.len());
        for triangle in b.mesh.indices[from..].chunks_mut(3) {
            triangle.swap(1, 2);
        }
    }
}

/// The trade a villager follows, as the simulation's career ladders name them. It decides what
/// they wear on their head, over their clothes and in their hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Trade {
    #[default]
    None,
    Commerce,
    Craft,
    Faith,
    Medicine,
}

impl Trade {
    /// The trade of a career ladder, by the name the simulation gives it.
    pub fn of_track(name: &str) -> Trade {
        match name {
            "Comercio" => Trade::Commerce,
            "Artesanía" => Trade::Craft,
            "Fe" => Trade::Faith,
            "Medicina" => Trade::Medicine,
            _ => Trade::None,
        }
    }
}

/// A person of the island as the crowd draws them up close: their own skin, hair and dye, and
/// what their trade and their task put on them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Villager {
    /// `a` to `f`.
    pub skin: &'static str,
    /// A hair color of the palette (`hair_brown`).
    pub hair: &'static str,
    /// A cloth family of the palette (`indigo`).
    pub cloth: &'static str,
    pub female: bool,
    /// Size against an adult.
    pub size: f32,
    pub trade: Trade,
    /// Working a field right now: a straw hat and a hoe, whatever the trade.
    pub field: bool,
}

/// Draws a villager at the origin, facing +z, in `pose`.
pub(crate) fn villager(b: &mut Builder, who: &Villager, pose: Pose) {
    let mut look = Look {
        skin: who.skin,
        hair: who.hair,
        cloth: who.cloth,
        long_hair: who.female,
        size: who.size,
        ..PLAIN
    };
    if who.field {
        look.hat = Hat::Straw;
        look.tool = Some((tools::hoe, 5.9));
    } else {
        match who.trade {
            Trade::None => {}
            Trade::Commerce => {
                look.hat = Hat::Cap;
                look.hat_color = "cloth_berry_dark";
                look.carries = true;
                look.tool = Some((tools::scale, 5.9));
            }
            Trade::Craft => {
                look.apron = Some("wood_dark");
                look.tool = Some((tools::hammer, 3.0));
            }
            Trade::Faith => {
                look.hat = Hat::Hood;
                look.hat_color = "cloth_indigo_dark";
                look.robe = true;
                look.carries = true;
                look.tool = Some((tools::staff, 5.9));
            }
            Trade::Medicine => {
                look.hat = Hat::Scarf;
                look.hat_color = "bone";
                look.apron = Some("bone");
                look.carries = true;
                look.tool = Some((tools::mortar, 1.0));
            }
        }
    }
    posed(b, &look, pose);
}

pub const MODELS: &[Model] = &[
    Model {
        id: "figure_fisher",
        nombre: "Pescador",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "d",
                    hair: "hair_black",
                    cloth: "indigo",
                    hat: Hat::Straw,
                    tool: Some((tools::rod, 2.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_farmer",
        nombre: "Campesina",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "b",
                    hair: "hair_auburn",
                    cloth: "ochre",
                    legs: "cloth_moss_dark",
                    hat: Hat::Straw,
                    long_hair: true,
                    apron: Some("cloth_undyed"),
                    tool: Some((tools::hoe, 6.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_smith",
        nombre: "Herrero",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "e",
                    hair: "hair_black",
                    cloth: "charcoal",
                    legs: "cloth_slate_dark",
                    beard: true,
                    apron: Some("wood_dark"),
                    tool: Some((tools::hammer, 3.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_healer",
        nombre: "Curandera",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "a",
                    hair: "hair_blond",
                    cloth: "moss",
                    hat: Hat::Scarf,
                    hat_color: "bone",
                    apron: Some("bone"),
                    robe: true,
                    carries: true,
                    tool: Some((tools::mortar, 1.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_merchant",
        nombre: "Mercader",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "c",
                    hair: "hair_brown",
                    cloth: "berry",
                    legs: "cloth_slate",
                    hat: Hat::Cap,
                    hat_color: "cloth_berry_dark",
                    beard: true,
                    carries: true,
                    tool: Some((tools::scale, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_priest",
        nombre: "Sacerdotisa",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "f",
                    hair: "hair_black",
                    cloth: "indigo",
                    hat: Hat::Hood,
                    hat_color: "cloth_indigo_dark",
                    robe: true,
                    carries: true,
                    tool: Some((tools::staff, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_woodcutter",
        nombre: "Leñador",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "b",
                    hair: "hair_auburn",
                    cloth: "moss",
                    legs: "wood_mid",
                    beard: true,
                    tool: Some((tools::axe, 4.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_miner",
        nombre: "Minera",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "d",
                    hair: "hair_brown",
                    cloth: "slate",
                    hat: Hat::Helmet,
                    hat_color: "rock_mid",
                    long_hair: true,
                    tool: Some((tools::pick, 5.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_guard",
        nombre: "Guardia",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "c",
                    hair: "hair_black",
                    cloth: "madder",
                    legs: "cloth_charcoal_dark",
                    hat: Hat::Helmet,
                    hat_color: "rock_light",
                    apron: Some("rock_mid"),
                    tool: Some((tools::pitchfork, 6.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_ruler",
        nombre: "Gobernante",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "e",
                    hair: "hair_gray",
                    cloth: "berry",
                    hat: Hat::Crown,
                    hat_color: "pale_gold",
                    robe: true,
                    beard: true,
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_child",
        nombre: "Niña",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "f",
                    hair: "hair_black",
                    cloth: "madder",
                    legs: "cloth_ochre_dark",
                    long_hair: true,
                    size: 0.7,
                    carries: true,
                    tool: Some((tools::bucket, 5.4)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_elder",
        nombre: "Anciano",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "a",
                    hair: "hair_white",
                    cloth: "undyed",
                    legs: "cloth_slate_dark",
                    beard: true,
                    carries: true,
                    tool: Some((tools::staff, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
    // People as the crises of the island leave them: every one of these states exists in the
    // simulation (illness, funerals, war between towns, rebellion, fire, flight from a town).
    Model {
        id: "figure_sick",
        nombre: "Enferma",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "a",
                    hair: "hair_brown",
                    cloth: "undyed",
                    hat: Hat::Scarf,
                    hat_color: "cloth_undyed_light",
                    apron: Some("bone"),
                    robe: true,
                    size: 0.94,
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_mourner",
        nombre: "Doliente",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "c",
                    hair: "hair_black",
                    cloth: "charcoal",
                    hat: Hat::Hood,
                    hat_color: "cloth_charcoal_dark",
                    robe: true,
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_soldier",
        nombre: "Soldado",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "d",
                    hair: "hair_black",
                    cloth: "madder",
                    legs: "cloth_slate_dark",
                    hat: Hat::Helmet,
                    hat_color: "rock_light",
                    apron: Some("rock_light"),
                    tool: Some((tools::spear, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_rebel",
        nombre: "Rebelde",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "e",
                    hair: "hair_black",
                    cloth: "undyed",
                    legs: "cloth_moss_dark",
                    hat: Hat::Cap,
                    hat_color: "cloth_madder_dark",
                    carries: true,
                    tool: Some((tools::torch, 3.0)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_firefighter",
        nombre: "Bombera",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "b",
                    hair: "hair_auburn",
                    cloth: "slate",
                    hat: Hat::Helmet,
                    hat_color: "brass",
                    long_hair: true,
                    apron: Some("wood_dark"),
                    carries: true,
                    tool: Some((tools::bucket, 5.4)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_refugee",
        nombre: "Refugiado",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "f",
                    hair: "hair_gray",
                    cloth: "ochre",
                    legs: "cloth_undyed_dark",
                    beard: true,
                    carries: true,
                    tool: Some((tools::bundle, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
    Model {
        id: "figure_bearer",
        nombre: "Abanderada",
        build: |b| {
            figure(
                b,
                &Look {
                    skin: "c",
                    hair: "hair_blond",
                    cloth: "madder",
                    legs: "cloth_charcoal",
                    long_hair: true,
                    carries: true,
                    tool: Some((tools::banner, 5.9)),
                    ..PLAIN
                },
            )
        },
    },
];

/// The poses a life puts a person in, each on a villager of a different trade: what the crowd
/// draws when the simulation says someone sleeps, is sick, carries, eats, grieves, argues or
/// celebrates. They are held poses, so they stand still in the catalog.
pub const POSES: &[Model] = &[
    Model {
        id: "pose_asleep",
        nombre: "Dormida",
        build: |b| {
            pose_of(
                b,
                Trade::None,
                true,
                Pose {
                    lie: true,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_sick",
        nombre: "Enfermo, sentado",
        build: |b| {
            pose_of(
                b,
                Trade::Craft,
                false,
                Pose {
                    sit: true,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_carrying",
        nombre: "Cargando la cosecha",
        build: |b| {
            let walking = Pose {
                stride: 1.0,
                load: true,
                ..Pose::REST
            };
            pose_of(b, Trade::None, true, walking)
        },
    },
    Model {
        id: "pose_eating",
        nombre: "Comiendo",
        build: |b| {
            pose_of(
                b,
                Trade::Medicine,
                true,
                Pose {
                    arms: Arms::Mouth,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_grieving",
        nombre: "De duelo",
        build: |b| {
            pose_of(
                b,
                Trade::Faith,
                false,
                Pose {
                    arms: Arms::Face,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_arguing",
        nombre: "Discutiendo",
        build: |b| {
            pose_of(
                b,
                Trade::Craft,
                false,
                Pose {
                    arms: Arms::RightUp,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_celebrating",
        nombre: "Celebrando",
        build: |b| {
            pose_of(
                b,
                Trade::Commerce,
                true,
                Pose {
                    arms: Arms::BothUp,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "pose_hoeing",
        nombre: "Labrando",
        build: |b| {
            let who = Villager {
                field: true,
                ..SAMPLE
            };
            villager(
                b,
                &who,
                Pose {
                    swing: 1.0,
                    bob: 0.2,
                    ..Pose::REST
                },
            );
        },
    },
];

const SAMPLE: Villager = Villager {
    skin: "c",
    hair: "hair_brown",
    cloth: "ochre",
    female: false,
    size: 1.0,
    trade: Trade::None,
    field: false,
};

fn pose_of(b: &mut Builder, trade: Trade, female: bool, pose: Pose) {
    let who = Villager {
        trade,
        female,
        skin: if female { "e" } else { "b" },
        cloth: if female { "madder" } else { "moss" },
        ..SAMPLE
    };
    villager(b, &who, pose);
}
