//! People as small block figures (ART_BIBLE §06: silhouette first, compact bodies, a big readable
//! head, identity from hair or headwear, clothing and one defining tool). One `Look` describes a
//! person: skin, hair, clothes, headwear and what they carry; `figure` builds it. They are drawn
//! in figure units (16 units tall, see `tools::U`) so a figure matches `people::HEIGHT`.
use super::ailments::{self, Ailment};
use super::callings::{self, Extra};
use super::carry::{self, Good};
use super::labors::{self, Wield};
use super::tools::{self, U};
use super::{Builder, Frame, Model, Point};
use crate::relief::ReliefMesh;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Hat {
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
    // Of the callings (`callings::on_top`).
    /// A felt hat with a broad brim.
    Brim,
    /// A flat cap with a hard peak and a badge.
    Peaked,
    Beret,
    Top,
    Wig,
}

/// A tool as `tools` draws it: in a frame, which here is the figure's hand.
pub(super) type Tool = fn(&mut Builder, &Frame);

#[derive(Clone, Copy)]
struct Look {
    skin: &'static str,
    hair: &'static str,
    /// Cloth family of the palette (`indigo`, `madder`, `ochre`...): the shirt or robe.
    cloth: &'static str,
    /// The dye the household wears: the cord of the first era keeps it over undyed wool.
    dye: &'static str,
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
    /// Years lived: the body changes with them (see `posed`).
    age: u32,
    /// One piece of working cloth from neck to ankle, with nothing of the era's over it.
    overall: bool,
    /// How the era dresses (`scenery::look_of`): 0 undyed wool and pelts, 1 tunics, 2 waistcoats
    /// and long dresses, 3 jackets and collars, 4 hooded tops and jeans, 5 white tabards, 6 the
    /// one-piece suits of the last era.
    era: u8,
    /// Hurt in an accident: a bandage round the head and an arm in a sling.
    wounded: bool,
    /// Ill, and of what.
    ill: Option<Ailment>,
    /// Whoever rules the town: the first eras put a circlet and a robe on them, the later ones
    /// a sash and a chain of office over what everyone wears.
    rules: bool,
    /// The tool is carried, not worked with: a balance, a banner or a bucket is never swung.
    carries: bool,
    /// The tool in the right hand and where along its handle it is held (at most 5.9, or the
    /// tool's foot would sink into the ground).
    tool: Option<(Tool, f32)>,
    /// What is carried in the right hand instead.
    goods: Option<Good>,
    /// What a calling wears over its clothes.
    extras: &'static [Extra],
}

const PLAIN: Look = Look {
    skin: "c",
    hair: "hair_brown",
    cloth: "undyed",
    dye: "undyed",
    legs: "cloth_charcoal",
    hat: Hat::None,
    hat_color: "thatch_mid",
    long_hair: false,
    beard: false,
    apron: None,
    robe: false,
    size: 1.0,
    age: 30,
    overall: false,
    era: 1,
    wounded: false,
    ill: None,
    rules: false,
    carries: false,
    tool: None,
    goods: None,
    extras: &[],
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
    /// The right hand out in front, palm up: making conversation.
    Gesture,
    /// The right hand held out with a coin in it: buying, or offering.
    Offer,
    /// The right hand out at the height of a shoulder: on somebody's.
    Reach,
    /// The right hand by the mouth, so that only one hears.
    Cup,
    /// A few flowers held out.
    Posy,
    /// Both hands in front holding an open book: reading.
    Read,
    /// Hands together at the breast: praying.
    Pray,
    /// Both arms over the belly.
    Belly,
    /// Arms round oneself, against the cold.
    Hug,
    /// A cloth to the mouth and a hand on the chest: coughing.
    Cough,
    /// The back of a hand on the brow.
    Brow,
    /// One hand scratching the other arm.
    Scratch,
}

/// What a villager has in their hands, when it is not the tool of their trade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    /// The tool of their trade or task, if they have one.
    #[default]
    Own,
    /// A bucket, on the way to or from the well.
    Bucket,
    /// Empty hands.
    Nothing,
    /// Something carried: fish, bread, books... as their era carries it.
    Good(Good),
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
    /// On both knees, sitting back on the heels: at prayer.
    pub kneel: bool,
    /// Sitting on a bench: the hips at seat height, the legs hanging in front.
    pub perch: bool,
    /// How far the back bends forward at the hips, in radians; negative leans back.
    pub bow: f32,
    /// How far the head bends down at the neck, in radians; negative looks up.
    pub nod: f32,
    /// The head turned to one side, in radians.
    pub look: f32,
    /// The shoulders turned against the hips, in radians; the head keeps looking ahead.
    pub turn: f32,
    /// How far the feet are off the ground, in figure units.
    pub hop: f32,
    /// The eyes shut: asleep, at prayer, in tears, or only a blink.
    pub shut: bool,
    /// The tool held at work (`labors`), instead of the plain swing.
    pub wield: Option<Wield>,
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
        kneel: false,
        perch: false,
        bow: 0.0,
        nod: 0.0,
        look: 0.0,
        turn: 0.0,
        hop: 0.0,
        shut: false,
        wield: None,
    };

    /// A step of a walk, `turn` of the way round its cycle (0 to 1, and round again): the left
    /// leg reaches forward at a quarter, the right at three quarters.
    pub fn walking(turn: f32) -> Pose {
        let stride = (turn * std::f32::consts::TAU).sin();
        // Passing is passing exactly: the legs are level, not a hair apart.
        let stride = if stride.abs() < 1e-5 { 0.0 } else { stride };
        Pose {
            stride,
            bob: 0.4 * (1.0 - stride.abs()),
            // The shoulders swing against the legs, and the body leans into the way it goes.
            turn: 0.13 * stride,
            bow: 0.05,
            ..Pose::REST
        }
    }

    /// The drawing at `step` of the twelve of a loop ("animación en dos": held drawings, strong
    /// pose changes). The first half walks; the second half works with the tool, if there is
    /// one, and otherwise keeps walking.
    pub fn at(step: u32, works: bool) -> Pose {
        let step = step % super::motion::STEPS;
        if works && step >= 6 {
            // Raise, hold, strike, hold, recover.
            let swing = [0.5, 1.0, 1.0, -1.0, -1.0, -0.3][(step - 6) as usize];
            return super::gestures::work(swing);
        }
        // A walk is a swing, not a switch: the legs pass through every place between the two
        // reaches, and the body rides highest as one leg passes the other. Someone who also
        // works takes their steps in the first half of the loop, twice as quick.
        let turn = if works {
            step as f32 / 6.0
        } else {
            step as f32 / super::motion::STEPS as f32
        };
        Pose::walking(turn)
    }
}

fn figure(b: &mut Builder, look: &Look) {
    let pose = match b.step {
        Some(step) => Pose::at(step, look.tool.is_some() && !look.carries),
        None => Pose::REST,
    };
    posed(b, look, pose);
}

/// A figure that goes about bowed, by illness or by grief: `bow` at the hips, `nod` of the head.
fn bowed(b: &mut Builder, look: &Look, bow: f32, nod: f32) {
    let pose = b.step.map_or(Pose::REST, |step| Pose::at(step, false));
    let pose = Pose {
        bow: pose.bow + bow,
        nod: pose.nod + nod,
        ..pose
    };
    posed(b, look, pose);
}

/// Bends part of a figure about the side-to-side axis through `at`: positive takes what is above
/// it forward (toward +z).
fn bent(mesh: &mut ReliefMesh, part: std::ops::Range<usize>, at: Point, angle: f32) {
    if angle == 0.0 {
        return;
    }
    let (sin, cos) = angle.sin_cos();
    for n in part {
        let p = mesh.positions[n];
        let (dy, dz) = (p[1] - at[1], p[2] - at[2]);
        mesh.positions[n] = [
            p[0],
            at[1] + dy * cos - dz * sin,
            at[2] + dz * cos + dy * sin,
        ];
        let v = mesh.normals[n];
        mesh.normals[n] = [v[0], v[1] * cos - v[2] * sin, v[2] * cos + v[1] * sin];
    }
}

/// Turns part of a figure about the vertical through `at`.
fn turned(mesh: &mut ReliefMesh, part: std::ops::Range<usize>, at: Point, angle: f32) {
    if angle == 0.0 {
        return;
    }
    let (sin, cos) = angle.sin_cos();
    let spin = |x: f32, z: f32| (x * cos + z * sin, z * cos - x * sin);
    for n in part {
        let p = mesh.positions[n];
        let (x, z) = spin(p[0] - at[0], p[2] - at[2]);
        mesh.positions[n] = [at[0] + x, p[1], at[2] + z];
        let v = mesh.normals[n];
        let (x, z) = spin(v[0], v[2]);
        mesh.normals[n] = [x, v[1], z];
    }
}

fn posed(b: &mut Builder, look: &Look, pose: Pose) {
    let k = U * look.size;
    // Seated, everything from the hips up comes down by the length of the legs.
    let bob = if pose.sit {
        -3.5
    } else if pose.kneel {
        -2.3
    } else if pose.perch {
        // A bench's seat is a little higher than a hip.
        1.0
    } else {
        pose.bob
    };
    let first = b.mesh.positions.len();
    // What the years do to a body. A child's head is big for its body; a youth is lanky; the
    // middle years broaden the trunk and bring a belly; the old thin again, stoop, and old men
    // lose the hair on top.
    let age = look.age;
    let head_grow = 1.0 + 0.3 * 13_u32.saturating_sub(age) as f32 / 13.0;
    let girth = match age {
        0..=12 => 0.92,
        13..=17 => 0.88,
        18..=39 => 1.0,
        40..=64 => 1.0 + 0.12 * ((age - 40) as f32 / 20.0).min(1.0),
        _ => 0.95,
    };
    let stoop = if age >= 65 {
        0.1 + 0.012 * (age - 65).min(15) as f32
    } else {
        0.0
    };
    let bald = age >= 60 && !look.long_hair;
    // The blood leaves the face of some of the sick.
    let pale = look.ill.is_some_and(Ailment::pale);
    let [skin, skin_shade] = if pale { ["_light", ""] } else { ["", "_shade"] }
        .map(|tone| b.color(&format!("skin_{}{tone}", look.skin)));
    let hair = b.color(look.hair);
    let cloth = b.color(&format!("cloth_{}", look.cloth));
    let cloth_dark = b.color(&format!("cloth_{}_dark", look.cloth));
    let cloth_light = b.color(&format!("cloth_{}_light", look.cloth));
    // In the last eras people wear one piece, of one color from neck to ankle.
    let legs = if (look.era >= 6 || look.overall) && !look.robe {
        b.color(&format!("cloth_{}", look.cloth))
    } else {
        b.color(look.legs)
    };
    let shoe = b.color("wood_dark");
    let ink = b.color("ink");
    let skin_light = b.color(&format!("skin_{}_light", look.skin));
    let (sole, toe, leather, buckle) = (
        b.color("soft_black"),
        b.color("wood_mid"),
        b.color("wood_dark"),
        b.color("brass"),
    );
    // Everything from the hips up rides the bob of the walk.
    let lifted = |y: f32| if y >= 3.4 { y + bob } else { y };
    let solid = |b: &mut Builder, x: f32, y: f32, z: f32, w: f32, h: f32, d: f32, c: [f32; 4]| {
        let at = [x * k, lifted(y) * k, z * k];
        b.block(at, 0.0, [w * k, h * k, d * k], c, Some(c));
    };
    // The same with its edges cut, so heads and bodies are not cubes: `top` is the color of
    // the faces that look up, which catch the light.
    let round =
        |b: &mut Builder, at: [f32; 3], size: [f32; 3], cut: f32, c: [f32; 4], top: [f32; 4]| {
            let at = [at[0] * k, lifted(at[1]) * k, at[2] * k];
            b.soft(at, 0.0, size.map(|v| v * k), cut * k, c, top);
        };
    // A shoe: a dark sole, the upper and a lighter toe cap.
    let shoe_at = |b: &mut Builder, x: f32, y: f32, z: f32| {
        solid(b, x, y, z, 2.1, 0.3, 3.0, sole);
        solid(b, x, y + 0.3, z, 2.0, 0.7, 2.9, shoe);
        solid(b, x, y + 0.3, z + 1.1, 1.9, 0.55, 0.8, toe);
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
            solid(b, side * 1.3, 0.0, 5.7, 2.1, 1.7, 0.25, sole);
        }
    } else if pose.perch {
        // Thighs along the seat, shins hanging from the knee, feet off the ground.
        let cover = if look.robe { cloth_dark } else { legs };
        for side in [-1.0, 1.0] {
            solid(b, side * 1.3, 4.3, 1.5, 1.9, 1.3, 3.2, cover);
            solid(b, side * 1.3, 1.4, 2.9, 1.8, 3.9, 1.6, cover);
            shoe_at(b, side * 1.3, 0.5, 3.2);
        }
    } else if pose.kneel {
        // On the knees, sitting back on the heels: thighs forward, shins and feet behind.
        let cover = if look.robe { cloth_dark } else { legs };
        for side in [-1.0, 1.0] {
            solid(b, side * 1.3, 0.0, 0.5, 1.9, 2.3, 2.4, cover);
            solid(b, side * 1.3, 0.0, -1.7, 1.9, 1.1, 3.2, cover);
            solid(b, side * 1.3, 0.0, -3.5, 2.0, 1.5, 0.9, shoe);
        }
    } else if look.robe {
        // A robe hides the legs: the skirt swings a little from side to side with each step,
        // flares toward the hem and has a lighter band along it.
        let sway = pose.stride * 0.35;
        round(
            b,
            [sway, 0.6, 0.0],
            [5.6, 3.9 + reach, 3.6],
            0.5,
            cloth_dark,
            cloth_dark,
        );
        solid(b, sway, 0.3, 0.0, 5.9, 0.6, 3.9, cloth);
        solid(b, sway, 0.0, 0.4, 4.0, 0.3, 3.6, sole);
    } else {
        for side in [-1.0, 1.0] {
            // The left leg leads on a positive stride; the foot that travels is off the ground.
            let forward = -side * pose.stride;
            // It comes highest half way through its swing and is set down at the reach.
            let lift = if forward > 0.0 {
                1.1 * forward * (1.0 - forward) * 4.0 * 0.5
            } else {
                0.0
            };
            let z = forward * 2.0;
            solid(
                b,
                side * 1.3,
                0.9 + lift,
                z,
                1.9,
                3.6 - lift + reach,
                2.2,
                legs,
            );
            // The hem of the trouser leg, turned up over the shoe.
            let hem = b.shade(legs);
            solid(b, side * 1.3, 0.9 + lift, z, 2.1, 0.5, 2.4, hem);
            shoe_at(b, side * 1.3, lift, 0.3 + z);
        }
    }
    // Torso: shoulders that catch the light, a belt with its buckle, a line of buttons, the
    // collar, and an optional apron with its strings.
    let torso_from = b.mesh.positions.len();
    round(b, [0.0, 4.5, 0.0], [5.2, 4.7, 3.0], 0.6, cloth, cloth_light);
    if (45..70).contains(&age) && look.apron.is_none() {
        // The belly of the comfortable years, over the belt.
        round(
            b,
            [0.0, 5.1, 0.75],
            [4.3, 2.5, 2.5],
            0.7,
            cloth,
            cloth_light,
        );
    }
    solid(b, 0.0, 4.5, 0.0, 5.4, 0.7, 3.2, leather);
    solid(b, 0.0, 4.6, 1.5, 0.9, 0.5, 0.3, buckle);
    solid(b, 0.0, 5.3, 1.45, 0.5, 3.4, 0.2, cloth_light);
    solid(b, 0.0, 9.0, 0.0, 3.4, 0.5, 2.6, cloth_light);
    solid(b, 0.0, 9.3, 0.0, 1.9, 0.5, 1.9, skin_shade);
    // Shoulders round off the top of each sleeve, so an arm grows out of the body and is not
    // a stick pinned to it; a pocket is sewn on one side of the shirt.
    for side in [-1.0, 1.0] {
        round(
            b,
            [side * 3.05, 7.7, 0.0],
            [1.9, 1.6, 2.7],
            0.45,
            cloth_dark,
            cloth,
        );
    }
    if look.apron.is_none() && !look.robe && look.era == 1 {
        solid(b, -1.45, 5.7, 1.45, 1.2, 1.0, 0.2, cloth_dark);
        solid(b, -1.45, 6.55, 1.47, 1.3, 0.2, 0.2, cloth_light);
    }
    // What the era wears over the shirt.
    if look.apron.is_none() && !look.overall {
        match look.era {
            0 => {
                // A pelt over one shoulder, and a cord in the household's dye: the wool itself
                // is as it came off the sheep.
                let (pelt, fur) = (b.color("wood_mid"), b.color("wood_light"));
                solid(b, -1.3, 6.6, 0.0, 3.0, 2.5, 3.4, pelt);
                solid(b, 0.3, 7.7, 0.0, 5.2, 1.3, 3.3, pelt);
                solid(b, -1.5, 6.1, 1.55, 2.2, 0.6, 0.35, fur);
                let cord = b.color(&format!("cloth_{}", look.dye));
                solid(b, 0.0, 4.4, 0.0, 4.9, 0.7, 3.2, cord);
                solid(b, 1.0, 3.2, 1.55, 0.5, 1.4, 0.3, cord);
            }
            2 if !look.robe => {
                // A dark waistcoat, open over the shirt, and a neckerchief.
                let (vest, knot) = (b.color("warm_charcoal"), b.color("cloth_madder"));
                for side in [-1.0, 1.0] {
                    solid(b, side * 1.35, 5.2, 1.46, 1.6, 3.5, 0.25, vest);
                }
                solid(b, 0.0, 8.5, 1.5, 1.5, 0.55, 0.3, knot);
            }
            2 => {
                // A shawl over the shoulders of the long dress.
                let shawl = b.color("cloth_undyed");
                solid(b, 0.0, 7.6, 0.0, 5.6, 1.5, 3.3, shawl);
            }
            3 => {
                // A jacket with lapels over a white collar; men wear a tie.
                let (collar, tie) = (b.color("bone"), b.color("cloth_madder"));
                for side in [-1.0, 1.0] {
                    solid(b, side * 0.95, 7.0, 1.47, 0.55, 2.0, 0.22, cloth_light);
                }
                solid(b, 0.0, 8.8, 1.2, 2.7, 0.45, 0.8, collar);
                if !look.long_hair {
                    solid(b, 0.0, 6.2, 1.5, 0.5, 2.6, 0.25, tie);
                }
            }
            4 => {
                // The hood of the top lies on the back, its cords hang in front, and a bag
                // strap crosses the chest.
                let (cord, strap) = (b.color("bone"), b.color("warm_charcoal"));
                solid(b, 0.0, 8.0, -1.5, 3.6, 1.5, 1.5, cloth_dark);
                solid(b, 0.0, 8.6, 1.25, 2.6, 0.6, 0.7, cloth_light);
                for side in [-1.0, 1.0] {
                    solid(b, side * 0.6, 6.9, 1.5, 0.25, 1.7, 0.25, cord);
                }
                solid(b, 0.0, 4.6, 1.45, 2.6, 1.3, 0.25, cloth_dark);
                b.beam(
                    [2.0 * k, (4.8 + bob) * k, 1.7 * k],
                    [-2.0 * k, (9.0 + bob) * k, 1.5 * k],
                    0.5 * k,
                    strap,
                );
            }
            5 => {
                // A white tabard over the dyed sleeves, with a line of light down its middle
                // and round the collar.
                let (white, light) = (b.color("bone"), b.color("water_shallow"));
                solid(b, 0.0, 4.2, 0.0, 4.2, 4.6, 3.35, white);
                solid(b, 0.0, 4.4, 1.7, 0.35, 4.2, 0.2, light);
                solid(b, 0.0, 8.8, 0.0, 3.1, 0.6, 2.9, light);
            }
            6.. => {
                // A seam of light down each side and a mark on the breast.
                let (seam, mark) = (b.color("water_foam"), b.color("pale_gold"));
                for side in [-1.0, 1.0] {
                    solid(b, side * 2.35, 4.7, 1.47, 0.3, 4.3, 0.22, seam);
                }
                solid(b, -1.2, 7.3, 1.5, 1.0, 1.0, 0.22, mark);
            }
            _ => {}
        }
    }
    if let Some(apron) = look.apron {
        let apron = b.color(apron);
        let strings = b.shade(apron);
        solid(b, 0.0, 3.4, 1.35, 3.6, 5.0, 0.5, apron);
        solid(b, 0.0, 8.2, 1.4, 1.4, 0.9, 0.45, strings);
        solid(b, 0.0, 6.6, 0.0, 5.5, 0.4, 3.3, strings);
    }
    if look.rules && look.era >= 2 {
        // A sash from the shoulder to the hip, and the chain with its medal.
        let (sash, gold, bright) = (
            b.color("cloth_madder"),
            b.color("brass"),
            b.color("pale_gold"),
        );
        for (z, turn) in [(1.78, 1.0), (-1.78, -1.0)] {
            b.beam(
                [2.35 * k, (8.9 + bob) * k, z * k],
                [-2.35 * k, (4.9 + bob) * k, (z + 0.02 * turn) * k],
                0.95 * k,
                sash,
            );
        }
        for side in [-1.0, 1.0] {
            solid(b, side * 1.75, 8.55, 1.5, 0.8, 0.5, 0.75, gold);
            solid(b, side * 1.3, 7.8, 1.85, 0.7, 0.6, 0.35, gold);
            solid(b, side * 0.7, 7.1, 1.95, 0.7, 0.6, 0.35, gold);
        }
        solid(b, 0.0, 5.9, 2.0, 1.3, 1.3, 0.35, gold);
        solid(b, 0.0, 6.2, 2.15, 0.7, 0.7, 0.3, bright);
    }
    let pen = ailments::pen(look.size, bob);
    if let Some(ill) = look.ill {
        ailments::on_body(b, &pen, ill, look.dye, pose.lie);
    }
    callings::on_body(b, &pen, look.extras);
    let torso_to = b.mesh.positions.len();
    let mut held = 0..0;
    // Arms. By default the left swings against the left leg and the right holds the tool and
    // works it; the other poses lift them.
    let shoulder = |side: f32| [side * 3.2 * k, (9.0 + bob) * k, 0.0];
    let reach_to = |b: &mut Builder, side: f32, elbow: [f32; 3], hand: [f32; 3]| {
        let at = |p: [f32; 3]| [p[0] * k, (p[1] + bob) * k, p[2] * k];
        b.beam(shoulder(side), at(elbow), 1.4 * k, cloth_dark);
        // A cuff where the sleeve ends, the forearm, and a hand a little wider than the wrist.
        let along = crate::scenery::normalize(crate::scenery::sub(hand, elbow));
        let step = |p: [f32; 3], far: f32| {
            [
                p[0] + along[0] * far,
                p[1] + along[1] * far,
                p[2] + along[2] * far,
            ]
        };
        b.beam(
            at(step(elbow, -0.3)),
            at(step(elbow, 0.35)),
            1.65 * k,
            cloth,
        );
        b.beam(at(elbow), at(hand), 1.15 * k, skin);
        b.beam(at(hand), at(step(hand, 0.95)), 1.5 * k, skin_light);
        if let Some(ill) = look.ill {
            ailments::on_arm(b, k, ill, at(elbow), at(hand));
        }
    };
    let left_up = matches!(pose.arms, Arms::BothUp);
    let right_up = matches!(pose.arms, Arms::BothUp | Arms::RightUp);
    match pose.arms {
        Arms::Face => {
            for side in [-1.0, 1.0] {
                reach_to(b, side, [side * 3.4, 7.4, 1.8], [side * 1.2, 11.2, 2.7]);
            }
        }
        Arms::Read => {
            // Both hands hold the book open in front of the breast.
            for side in [-1.0, 1.0] {
                reach_to(b, side, [side * 3.4, 6.6, 1.4], [side * 1.5, 7.4, 3.0]);
            }
            let (cover, page) = (b.color("cloth_madder_dark"), b.color("bone"));
            solid(b, 0.0, 7.5, 3.5, 3.4, 0.3, 2.2, cover);
            solid(b, 0.0, 7.8, 3.5, 3.0, 0.2, 1.9, page);
            solid(b, 0.0, 7.8, 3.5, 0.2, 0.25, 1.9, cover);
        }
        Arms::Pray => {
            // The hands meet at the breast.
            for side in [-1.0, 1.0] {
                reach_to(b, side, [side * 3.3, 6.8, 1.5], [side * 0.45, 8.3, 2.5]);
            }
        }
        Arms::Belly => {
            for side in [-1.0, 1.0] {
                reach_to(b, side, [side * 3.9, 6.4, 1.2], [side * 1.1, 5.7, 2.5]);
            }
        }
        Arms::Hug => {
            // Each hand on the other arm.
            for side in [-1.0, 1.0] {
                let over = 0.5 * side;
                reach_to(
                    b,
                    side,
                    [side * 3.4, 6.5 + over, 2.3],
                    [-side * 1.7, 7.4 + over, 2.9 + 0.5 * over],
                );
            }
        }
        Arms::Cough => {
            reach_to(b, -1.0, [-3.5, 6.5, 1.5], [-0.9, 7.4, 2.5]);
            reach_to(b, 1.0, [3.6, 7.7, 2.0], [0.9, 9.9, 3.1]);
            let cloth = b.color("bone");
            solid(b, 0.35, 9.7, 3.0, 1.9, 1.3, 0.8, cloth);
            solid(b, 0.75, 8.8, 3.2, 1.0, 1.1, 0.5, cloth);
        }
        Arms::Brow => {
            reach_to(b, -1.0, [-3.6, 6.0, 1.0], [-2.0, 5.0, 2.7]);
            reach_to(b, 1.0, [3.7, 9.4, 2.2], [1.7, 12.6, 3.1]);
        }
        Arms::Scratch => {
            let rub = 0.8 * pose.swing;
            reach_to(b, -1.0, [-3.5, 6.3, 1.4], [-1.6, 6.5, 3.6]);
            reach_to(b, 1.0, [3.3, 6.9, 1.9], [-0.7 - rub, 7.6, 3.5 + 0.2 * rub]);
        }
        // The other hand of whoever works: on the handle too, or free to write and to speak.
        _ if pose.wield.is_some() && !look.wounded => {
            let wield = pose.wield.expect("just seen");
            let hand = match (wield.other, pose.arms) {
                (Some(along), _) => [
                    wield.hand[0] - 0.9,
                    wield.hand[1] + along * wield.lean.cos(),
                    wield.hand[2] + along * wield.lean.sin(),
                ],
                (None, Arms::Gesture) => [-3.2 - 0.6 * pose.swing, 7.4 + 2.6 * pose.swing, 3.0],
                (None, _) if pose.swing > 0.0 => [-1.0 + 1.9 * pose.swing, 7.7, 3.5],
                _ => [-3.4, 4.7, 0.7],
            };
            let elbow = [-3.6, 6.9_f32.min(0.5 * (hand[1] + 7.6)), 0.35 * hand[2]];
            reach_to(b, -1.0, elbow, hand);
        }
        _ if left_up => {
            let low = 1.6 * pose.swing;
            reach_to(
                b,
                -1.0,
                [-4.2 - 0.3 * low, 12.2 - low, 0.2],
                [-4.6 - 0.6 * low, 16.2 - 1.6 * low, 0.4],
            );
        }
        _ => {
            let left = 0.3 - pose.stride * 1.6;
            reach_to(b, -1.0, [-3.5, 5.6, left], [-3.5, 4.6, left * 1.2 + 0.1]);
        }
    }
    // A seated or sleeping figure has put its tool down.
    let tool = look.tool.filter(|_| {
        !pose.sit
            && !pose.lie
            && !pose.kneel
            && !pose.perch
            && !matches!(
                pose.arms,
                Arms::Face
                    | Arms::Read
                    | Arms::Pray
                    | Arms::Offer
                    | Arms::Reach
                    | Arms::Cup
                    | Arms::Posy
                    | Arms::Belly
                    | Arms::Hug
                    | Arms::Cough
                    | Arms::Brow
                    | Arms::Scratch
            )
    });
    // What is carried goes down with the tool when they sit, and needs both hands free.
    let goods = look.goods.filter(|_| {
        !pose.sit
            && !pose.lie
            && !pose.kneel
            && !pose.perch
            && matches!(pose.arms, Arms::Swing | Arms::Gesture)
    });
    match (pose.arms, tool) {
        _ if goods.is_some() => {
            let good = goods.expect("just seen");
            let hand = [4.3, 6.2, 1.1];
            reach_to(b, 1.0, [3.9, 7.2, 0.4], hand);
            let origin = [hand[0] * k, (hand[1] + bob - carry::GRIP) * k, hand[2] * k];
            let before = b.mesh.positions.len();
            carry::draw(b, &Frame::at(origin, k, 0.0, 0.0), good, look.era);
            held = before..b.mesh.positions.len();
        }
        (_, tool) if pose.wield.is_some() => {
            let wield = pose.wield.expect("just seen");
            let hand = wield.hand;
            let elbow = [3.7, (0.5 * (hand[1] + 7.2)).max(5.4), 0.4 * hand[2]];
            reach_to(b, 1.0, elbow, hand);
            if let Some((tool, grip)) = tool {
                let (sin, cos) = wield.lean.sin_cos();
                let origin = [
                    hand[0] * k,
                    (hand[1] + bob) * k - grip * k * cos,
                    (hand[2] + 0.5) * k - grip * k * sin,
                ];
                let before = b.mesh.positions.len();
                tool(b, &Frame::at(origin, k, wield.lean, 0.0));
                held = before..b.mesh.positions.len();
            }
        }
        (
            Arms::Face
            | Arms::Read
            | Arms::Pray
            | Arms::Belly
            | Arms::Hug
            | Arms::Cough
            | Arms::Brow
            | Arms::Scratch,
            _,
        ) => {}
        (Arms::Offer, _) => {
            reach_to(b, 1.0, [3.4, 6.8, 1.5], [2.8, 7.6, 3.5]);
            let coin = b.color("pale_gold");
            solid(b, 2.8, 7.9, 4.1, 0.7, 0.25, 0.7, coin);
        }
        (Arms::Reach, _) => {
            let pat = 0.8 * pose.swing;
            reach_to(b, 1.0, [3.2, 7.9, 2.4], [2.2, 8.9 + pat, 5.4]);
        }
        (Arms::Cup, _) => reach_to(b, 1.0, [3.9, 8.0, 1.6], [2.5, 10.5, 3.2]),
        (Arms::Posy, _) => {
            let hand = [2.4, 7.8, 3.7];
            reach_to(b, 1.0, [3.4, 6.9, 1.6], hand);
            let stalk = b.color("grass_dark");
            solid(
                b,
                hand[0],
                hand[1] - 0.6,
                hand[2] + 0.5,
                0.45,
                2.2,
                0.45,
                stalk,
            );
            let heads = ["cloth_madder_light", "pale_gold", "bone"].map(|name| b.color(name));
            for ((dx, dy, dz), head) in [(-0.8, 1.5, 0.3), (0.0, 2.1, 0.6), (0.8, 1.5, 0.4)]
                .into_iter()
                .zip(heads)
            {
                let at = [hand[0] + dx, hand[1] + dy, hand[2] + dz];
                solid(b, at[0], at[1], at[2], 1.0, 0.9, 1.0, head);
            }
        }
        (Arms::Mouth, _) => {
            let hand = [
                1.6 + 0.7 * pose.swing,
                10.4 - 2.9 * pose.swing,
                2.6 + 0.6 * pose.swing,
            ];
            reach_to(b, 1.0, [3.4, 7.2 - 0.6 * pose.swing, 1.6], hand);
            // `swing` lowers it to the breast between bites.
            let bread = b.color("pale_gold");
            solid(
                b,
                hand[0],
                hand[1] - 0.4,
                hand[2] + 0.5,
                1.3,
                1.0,
                1.0,
                bread,
            );
        }
        (Arms::Gesture, None) => reach_to(
            b,
            1.0,
            [3.5, 6.6, 1.2],
            [2.9 + 0.8 * pose.swing, 8.2 - 0.9 * pose.swing, 3.3],
        ),
        (_, None) if right_up => {
            // Up high; `swing` brings the fist down in front.
            let low = pose.swing;
            reach_to(
                b,
                1.0,
                [4.2, 12.2 - 2.4 * low, 0.2 + 1.8 * low],
                [4.6 - 0.8 * low, 16.2 - 4.2 * low, 0.4 + 3.0 * low],
            );
        }
        (_, None) => {
            let right = 0.3 + pose.stride * 1.6;
            reach_to(b, 1.0, [3.5, 5.6, right], [3.5, 4.6, right * 1.2 + 0.1]);
        }
        (_, Some((tool, grip))) => {
            // An arm thrown up with a tool in it raises the tool, as in the working swing.
            let swing = if right_up {
                1.0 - pose.swing
            } else {
                pose.swing
            };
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
            // Where it is held says how it works: a cane by its end is cast forward, a short handle
            // comes down on the work in front of the belt, a long one until its head is in the
            // ground, and what is held past the middle, a spear, is thrust out level.
            let fall = match grip {
                ..2.5 => 0.4,
                ..4.5 => 1.0,
                ..7.0 => 1.62,
                _ => 0.95,
            };
            let lean = 0.16 - 0.55 * up + fall * down;
            let origin = [
                hand[0] * k,
                (hand[1] + bob) * k - grip * k * lean.cos(),
                hand[2] * k - grip * k * lean.sin() + 0.5 * k,
            ];
            let before = b.mesh.positions.len();
            tool(b, &Frame::at(origin, k, lean, 0.0));
            held = before..b.mesh.positions.len();
        }
    }
    if pose.load {
        // A sack of grain on the back, tied at the top.
        let (sack, knot) = (b.color("thatch_mid"), b.color("thatch_dark"));
        solid(b, 0.0, 5.2, -2.7, 4.4, 4.2, 2.4, sack);
        solid(b, 0.0, 9.4, -2.7, 2.0, 0.8, 1.6, knot);
    }

    // Head: big enough to read at a few pixels and rounded at its edges, with ears, a shaded jaw,
    // and a face: brows, eyes with a pupil in a white, a nose that stands out and a mouth.
    let head_from = b.mesh.positions.len();
    round(b, [0.0, 9.6, 0.0], [4.4, 4.0, 4.2], 0.6, skin, skin_light);
    solid(b, 0.0, 9.6, 0.0, 3.4, 0.5, 4.3, skin_shade);
    for side in [-1.0, 1.0] {
        solid(b, side * 2.2, 10.8, -0.2, 0.5, 1.1, 1.0, skin_shade);
    }
    let brow = b.shade(hair);
    let (white, lip) = (b.color("bone"), b.shade(skin_shade));
    let face = |b: &mut Builder, x: [f32; 2], y: [f32; 2], out: f32, color: [f32; 4]| {
        let z = (2.11 + out) * k;
        b.face(
            &[
                [x[0] * k, (y[0] + bob) * k, z],
                [x[1] * k, (y[0] + bob) * k, z],
                [x[1] * k, (y[1] + bob) * k, z],
                [x[0] * k, (y[1] + bob) * k, z],
            ],
            color,
            [0.0, (11.0 + bob) * k, 0.0],
        );
    };
    for side in [-1.0_f32, 1.0] {
        let x = side * 1.05;
        if pose.shut {
            // The lid is down, with the lashes along its edge.
            face(b, [x - 0.5, x + 0.5], [11.25, 12.2], 0.02, skin_shade);
            face(b, [x - 0.5, x + 0.5], [11.25, 11.45], 0.04, ink);
        } else {
            face(b, [x - 0.5, x + 0.5], [11.25, 12.2], 0.02, white);
            // The pupil sits toward the nose, so the eyes look ahead and not apart.
            let pupil = x - side * 0.12;
            face(b, [pupil - 0.28, pupil + 0.28], [11.25, 12.05], 0.04, ink);
        }
        face(b, [x - 0.6, x + 0.6], [12.35, 12.62], 0.03, brow);
    }
    solid(b, 0.0, 10.75, 2.1, 0.55, 0.75, 0.45, skin_light);
    face(b, [-0.65, 0.65], [10.25, 10.48], 0.03, lip);
    if age >= 58 {
        // The lines of a long life: under the eyes and from the nose to the mouth.
        for side in [-1.0_f32, 1.0] {
            let x = side * 1.05;
            face(b, [x - 0.5, x + 0.5], [10.98, 11.12], 0.03, skin_shade);
            face(
                b,
                [side * 0.95 - 0.09, side * 0.95 + 0.09],
                [10.3, 10.85],
                0.03,
                skin_shade,
            );
        }
    }
    if (look.long_hair || look.size < 0.9) && !pale {
        // A little color in the cheeks of women and children.
        let blush = b.color("cloth_madder_light");
        for side in [-1.0, 1.0] {
            face(
                b,
                [side * 1.55 - 0.3, side * 1.55 + 0.3],
                [10.6, 11.05],
                0.02,
                blush,
            );
        }
    }
    if look.beard {
        solid(b, 0.0, 9.5, 1.7, 3.2, 1.5, 0.9, hair);
        solid(b, 0.0, 10.6, 2.0, 1.9, 0.35, 0.4, hair);
    }
    // Hair: a rounded cap that is lighter on top, a fringe, the back and a lock before each ear;
    // long hair falls to the shoulders.
    let hooded = matches!(look.hat, Hat::Hood | Hat::Scarf | Hat::Wig);
    if !hooded {
        let shine = b.tint(hair);
        if !bald {
            round(b, [0.0, 13.3, -0.1], [4.8, 1.05, 4.7], 0.5, hair, shine);
            solid(b, 0.0, 12.75, 1.9, 4.8, 0.85, 0.7, hair);
            solid(b, -1.3, 12.45, 2.0, 1.5, 0.4, 0.55, hair);
        }
        let fall = if look.long_hair { 5.4 } else { 3.0 };
        solid(b, 0.0, 13.6 - fall, -2.0, 4.8, fall, 0.9, hair);
        for side in [-1.0, 1.0] {
            solid(b, side * 2.25, 11.9, 0.6, 0.55, 1.5, 1.2, hair);
        }
        if look.long_hair {
            for side in [-1.0, 1.0] {
                solid(b, side * 2.3, 9.4, -0.6, 0.7, 4.2, 2.6, hair);
            }
        }
        if matches!(look.hat, Hat::None) && !bald {
            // A bare head is not a box: the hair lifts where it is parted, and a tuft stands
            // up at the crown.
            round(b, [-0.9, 14.3, 0.3], [2.6, 0.3, 2.8], 0.2, hair, shine);
            round(b, [1.3, 14.3, -1.0], [1.5, 0.3, 1.6], 0.15, hair, shine);
            solid(b, 0.55, 14.32, 0.9, 0.25, 0.1, 2.2, brow);
        }
    }
    if look.wounded {
        // Hurt: a bandage round the head with blood showing through it, and the left arm
        // strapped across the chest in a sling tied over the right shoulder.
        let (linen, blood) = (b.color("bone"), b.color("cloth_madder"));
        solid(b, 0.0, 12.7, 0.05, 4.95, 0.85, 4.85, linen);
        solid(b, 1.3, 12.85, 2.4, 0.9, 0.55, 0.15, blood);
        solid(b, -0.7, 5.5, 1.6, 3.6, 2.1, 0.4, linen);
        b.beam(
            [2.4 * k, (9.3 + bob) * k, 0.9 * k],
            [-2.2 * k, (7.4 + bob) * k, 1.8 * k],
            0.5 * k,
            linen,
        );
    }
    if let Some(ill) = look.ill {
        ailments::on_head(b, &pen, ill, skin_shade);
    }
    let hat = b.color(look.hat_color);
    match look.hat {
        Hat::None => {}
        Hat::Brim | Hat::Peaked | Hat::Beret | Hat::Top | Hat::Wig => {
            callings::on_top(b, &pen, look.hat, look.hat_color);
        }
        Hat::Straw => {
            let band = b.color("thatch_dark");
            b.prism(
                [0.0, (14.3 + bob) * k, 0.0],
                4.4 * k,
                0.4 * k,
                16,
                hat,
                hat,
                0.4,
            );
            b.prism(
                [0.0, (14.7 + bob) * k, 0.0],
                2.3 * k,
                0.5 * k,
                16,
                band,
                band,
                0.4,
            );
            b.cone([0.0, (15.2 + bob) * k, 0.0], 2.3 * k, 1.3 * k, 8, hat, 0.4);
        }
        Hat::Cap => {
            // A soft cap: a band round the head, a full crown that slumps to one side, a
            // button on top and a peak.
            let (band, light) = (b.shade(hat), b.tint(hat));
            solid(b, 0.0, 14.3, -0.1, 5.0, 0.55, 4.9, band);
            round(b, [0.25, 14.8, -0.2], [5.3, 0.85, 5.1], 0.6, hat, light);
            solid(b, 0.25, 15.6, -0.2, 0.8, 0.1, 0.8, band);
            solid(b, 0.0, 14.3, 2.7, 3.8, 0.35, 1.5, band);
        }
        Hat::Scarf => {
            let light = b.tint(hat);
            round(b, [0.0, 12.9, -0.1], [4.9, 1.8, 4.8], 0.6, hat, light);
            solid(b, 0.0, 9.8, -2.0, 4.9, 3.6, 1.0, hat);
            solid(b, 0.0, 9.0, -2.4, 1.6, 1.6, 0.8, hat);
        }
        Hat::Hood => {
            let light = b.tint(hat);
            round(b, [0.0, 12.9, -0.2], [5.2, 2.0, 5.0], 0.7, hat, light);
            solid(b, 0.0, 9.0, -2.1, 5.2, 4.2, 1.1, hat);
            for side in [-1.0, 1.0] {
                solid(b, side * 2.4, 9.4, 0.0, 0.6, 3.8, 4.6, hat);
            }
            // The cloth rises to a soft crown and its point falls behind.
            round(b, [0.0, 14.7, -0.6], [3.4, 0.7, 3.4], 0.4, hat, light);
            solid(b, 0.0, 13.7, -2.9, 1.8, 1.5, 0.9, hat);
        }
        Hat::Helmet => {
            let trim = b.color("brass");
            // A rounded skull that shines on top, a brass brim, a nose guard and rivets.
            let shine = b.tint(hat);
            round(b, [0.0, 13.4, 0.0], [5.0, 1.6, 4.9], 0.7, hat, shine);
            solid(b, 0.0, 13.2, 0.0, 5.3, 0.5, 5.2, trim);
            solid(b, 0.0, 11.9, 2.35, 0.5, 1.4, 0.3, hat);
            for side in [-1.0, 1.0] {
                solid(b, side * 1.7, 13.9, 2.4, 0.4, 0.4, 0.2, trim);
            }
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
    callings::on_head(b, &pen, look.extras);
    // The years, applied to what was drawn: the head grows about the neck, the trunk broadens
    // or thins about its axis, and the old lean forward from the hips (the tool they hold
    // stays upright).
    let head_to = b.mesh.positions.len();
    let neck = [0.0, (9.6 + bob) * k, 0.0];
    for p in &mut b.mesh.positions[head_from..head_to] {
        for axis in 0..3 {
            p[axis] = neck[axis] + (p[axis] - neck[axis]) * head_grow;
        }
    }
    for p in &mut b.mesh.positions[torso_from..torso_to] {
        p[0] *= girth;
        p[2] *= girth;
    }
    // The arms hang from wider or narrower shoulders.
    for n in torso_to..head_from {
        if !held.contains(&n) {
            b.mesh.positions[n][0] *= girth;
        }
    }
    // The spine: the head turns and nods on the neck, the shoulders turn on the hips and the
    // whole back bends, with what the hands hold. The stoop of the old comes on top, and leaves
    // the staff they lean on upright.
    let (hip, neck) = ((4.5 + bob) * k, [0.0, (9.6 + bob) * k, 0.0]);
    let hips = [0.0, hip, 0.0];
    turned(&mut b.mesh, head_from..head_to, neck, pose.look - pose.turn);
    bent(&mut b.mesh, head_from..head_to, neck, pose.nod);
    turned(&mut b.mesh, torso_from..head_to, hips, pose.turn);
    if stoop > 0.0 && !held.is_empty() && pose.bow == 0.0 {
        bent(&mut b.mesh, torso_from..held.start, hips, stoop);
        bent(&mut b.mesh, held.end..head_to, hips, stoop);
    } else {
        bent(&mut b.mesh, torso_from..head_to, hips, pose.bow + stoop);
    }
    if pose.wield.is_some() {
        // The head of a tool meets the ground and goes no deeper: the hands slide on the handle.
        let tool = &mut b.mesh.positions[held];
        let low = tool.iter().fold(0.0_f32, |low, p| low.min(p[1]));
        if low < -0.006 {
            tool.iter_mut().for_each(|p| p[1] -= low + 0.006);
        }
    }
    if pose.hop != 0.0 {
        for p in &mut b.mesh.positions[first..] {
            p[1] += pose.hop * k;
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Trade {
    #[default]
    None,
    Commerce,
    Craft,
    Faith,
    Medicine,
    // Those who live off the land.
    Farm,
    Herd,
    Fish,
    Forest,
    Mine,
    // Those who hold a post, and those who bear arms.
    Clerk,
    Tax,
    Envoy,
    Politics,
    Judge,
    Soldier,
    Sailor,
    Guard,
    Mercenary,
    Spy,
}

impl Trade {
    pub const ALL: [Trade; 20] = [
        Trade::None,
        Trade::Commerce,
        Trade::Craft,
        Trade::Faith,
        Trade::Medicine,
        Trade::Farm,
        Trade::Herd,
        Trade::Fish,
        Trade::Forest,
        Trade::Mine,
        Trade::Clerk,
        Trade::Tax,
        Trade::Envoy,
        Trade::Politics,
        Trade::Judge,
        Trade::Soldier,
        Trade::Sailor,
        Trade::Guard,
        Trade::Mercenary,
        Trade::Spy,
    ];

    /// Whether `callings` dresses it: the ladders of the land and of the posts.
    pub fn is_calling(self) -> bool {
        self as usize >= Trade::Farm as usize
    }

    /// The trade of a career ladder, by the name the simulation gives it.
    pub fn of_track(name: &str) -> Trade {
        match name {
            "Comercio" => Trade::Commerce,
            "Artesanía" => Trade::Craft,
            "Fe" => Trade::Faith,
            "Medicina" => Trade::Medicine,
            "Labranza" => Trade::Farm,
            "Pastoreo" => Trade::Herd,
            "Pesca" => Trade::Fish,
            "Bosque" => Trade::Forest,
            "Minería" => Trade::Mine,
            "Administración" => Trade::Clerk,
            "Recaudación" => Trade::Tax,
            "Diplomacia" => Trade::Envoy,
            "Política" => Trade::Politics,
            "Judicatura" => Trade::Judge,
            "Milicia" => Trade::Soldier,
            "Marinería" => Trade::Sailor,
            "Guardia" => Trade::Guard,
            "Mercenarios" => Trade::Mercenary,
            "Espionaje" => Trade::Spy,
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
    /// What is in their hands.
    pub holds: Hold,
    /// How the era dresses them (`scenery::look_of`).
    pub era: u8,
    /// Years lived.
    pub age: u32,
    /// Carrying a wound: bandaged.
    pub wounded: bool,
    /// Ill, and of what.
    pub ill: Option<Ailment>,
    /// Whether they rule a town: it shows whatever their trade.
    pub rules: bool,
}

/// How somebody of their age and health walks: a child skips, the old take short steps bent
/// forward, and whoever is hurt drags a leg. Any other pose stays as it is.
pub fn gait(who: &Villager, pose: Pose) -> Pose {
    let walks = pose.stride != 0.0 || pose.bow == Pose::walking(0.0).bow;
    if !walks || pose.arms != Arms::Swing || pose.sit || pose.kneel || pose.perch || pose.lie {
        return pose;
    }
    // How near the legs are to passing each other.
    let passing = 1.0 - pose.stride.abs();
    if who.wounded {
        return Pose {
            // One leg goes ahead; the other only comes up to it.
            stride: if pose.stride < 0.0 {
                0.35 * pose.stride
            } else {
                pose.stride
            },
            bob: pose.bob - 0.35 * pose.stride.max(0.0),
            bow: pose.bow + 0.12,
            turn: 0.1,
            ..pose
        };
    }
    if who.age >= 66 {
        return Pose {
            stride: 0.55 * pose.stride,
            bob: 0.4 * pose.bob,
            bow: pose.bow + 0.17,
            nod: pose.nod - 0.12,
            turn: 0.5 * pose.turn,
            ..pose
        };
    }
    if who.age < 11 && !pose.load {
        return Pose {
            hop: 0.9 * passing,
            bow: pose.bow + 0.03,
            turn: 1.6 * pose.turn,
            look: pose.look + 0.12 * pose.stride,
            ..pose
        };
    }
    pose
}

/// Draws a villager at the origin, facing +z, in `pose`.
pub(crate) fn villager(b: &mut Builder, who: &Villager, pose: Pose) {
    let pose = gait(who, pose);
    let mut look = Look {
        skin: who.skin,
        hair: who.hair,
        cloth: who.cloth,
        dye: who.cloth,
        long_hair: who.female,
        size: who.size,
        age: who.age,
        era: who.era,
        wounded: who.wounded,
        ill: who.ill,
        rules: who.rules,
        // Old men let their beards grow.
        beard: !who.female && who.age >= 66,
        ..PLAIN
    };
    // Whoever rules has laid down the tools of their trade.
    let trade = if who.rules { Trade::None } else { who.trade };
    if who.field {
        look.hat = Hat::Straw;
        look.tool = Some((tools::hoe, 5.9));
    } else {
        match trade {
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
            // Dressed below, by the row of their calling and era.
            _ => {}
        }
    }
    // A trade keeps its place and changes its dress with the era: the merchant's cap and
    // balance become a bowler and a ledger, then a case, then a slate of glass; the smith's
    // apron becomes overalls and a spanner under a hard hat; the healer's scarf and mortar
    // become a nurse's cap and a doctor's bag, then a white coat; the priest lays down the
    // hood and the staff for a cassock, a black hat and a book, then goes
    // bareheaded, and at last wears undyed cloth. Before all that, everyone wears undyed wool.
    match who.era {
        0 => (look.cloth, look.legs) = ("undyed", "wood_mid"),
        4 => look.legs = "cloth_indigo_dark",
        5 => look.legs = "plaster_shadow",
        _ => {}
    }
    if who.rules && who.era < 2 {
        look.hat = Hat::Crown;
        look.hat_color = "pale_gold";
        look.robe = true;
        look.cloth = "berry";
    }
    if !who.field {
        match (trade, who.era) {
            // The first trades: what is worn is hide and fur, and little else tells them apart.
            (Trade::Commerce, 0) => {
                look.hat = Hat::Scarf;
                look.hat_color = "wood_light";
                // What there is to swap goes in a bundle: nobody casts brass yet.
                look.tool = Some((tools::bundle, 5.9));
            }
            (Trade::Craft, 0) => look.apron = Some("wood_mid"),
            (Trade::Medicine, 0) => {
                look.hat_color = "cloth_moss";
                look.apron = Some("cloth_undyed_light");
            }
            (Trade::Faith, 0) => look.hat_color = "wood_dark",
            (Trade::Commerce, 2) => {
                look.hat = Hat::Cap;
                look.hat_color = "soft_black";
                look.tool = Some((tools::ledger, 3.0));
            }
            (Trade::Commerce, 3) => {
                look.hat = Hat::None;
                look.tool = Some((tools::briefcase, 3.1));
            }
            (Trade::Commerce, 4 | 5) => {
                look.hat = Hat::None;
                look.tool = Some((tools::tablet, 2.6));
                if who.era == 4 {
                    look.legs = "cloth_charcoal";
                }
            }
            (Trade::Commerce, 6..) => {
                look.hat = Hat::None;
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Craft, 2) => {
                look.hat = Hat::Cap;
                look.hat_color = "warm_charcoal";
                look.apron = Some("cloth_charcoal");
                look.tool = Some((tools::wrench, 3.0));
            }
            (Trade::Craft, 3) => {
                look.hat = Hat::Helmet;
                look.hat_color = "pale_gold";
                look.apron = None;
                look.overall = true;
                look.tool = Some((tools::wrench, 3.0));
            }
            (Trade::Craft, 4) => {
                // A bright vest over the hooded top, and the helmet still.
                look.hat = Hat::Helmet;
                look.hat_color = "bone";
                look.apron = Some("pale_gold");
                look.tool = Some((tools::wrench, 3.0));
            }
            (Trade::Craft, 5) => {
                look.hat = Hat::Helmet;
                look.hat_color = "bone";
                look.apron = None;
                look.carries = true;
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Craft, 6..) => {
                look.hat = Hat::None;
                look.apron = None;
                look.carries = true;
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Medicine, 2) => {
                look.tool = Some((tools::bag, 3.2));
            }
            (Trade::Medicine, 3) => {
                look.hat = Hat::None;
                look.tool = Some((tools::bag, 3.2));
            }
            (Trade::Medicine, 4) => {
                // One piece of green cloth, as in a ward.
                look.hat = Hat::None;
                look.apron = None;
                look.overall = true;
                look.cloth = "moss";
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Medicine, 5) => {
                look.hat = Hat::Scarf;
                look.hat_color = "bone";
                look.apron = Some("bone");
                look.legs = "bone";
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Medicine, 6..) => {
                look.hat = Hat::None;
                look.apron = None;
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Faith, 2) => {
                // A black cassock and hat, and the book already in place of the staff.
                look.hat = Hat::Cap;
                look.hat_color = "soft_black";
                look.cloth = "charcoal";
                look.tool = Some((tools::ledger, 3.0));
            }
            (Trade::Faith, 3) => {
                look.hat = Hat::None;
                look.tool = Some((tools::ledger, 3.0));
            }
            (Trade::Faith, 4) => {
                // The robe over whatever they came in, and the book again.
                look.hat = Hat::None;
                look.cloth = "charcoal";
                look.tool = Some((tools::ledger, 3.0));
            }
            (Trade::Faith, 5) => {
                look.hat = Hat::None;
                look.tool = Some((tools::tablet, 2.6));
            }
            (Trade::Faith, 6..) => {
                // A robe of undyed cloth, and the scriptures on a tablet.
                look.hat = Hat::None;
                look.cloth = "undyed";
                look.tool = Some((tools::tablet, 2.6));
            }
            _ => {}
        }
    }
    if let Some(dress) =
        callings::dress(trade, who.era).filter(|_| !who.field || trade == Trade::Farm)
    {
        look.hat = dress.hat;
        look.hat_color = dress.hat_color;
        look.cloth = dress.cloth.unwrap_or(look.cloth);
        look.legs = dress.legs.unwrap_or(look.legs);
        look.apron = dress.apron;
        look.robe = dress.robe;
        look.overall = dress.overall;
        look.tool = Some(dress.tool);
        look.carries = dress.carries;
        // The sick have taken off what they work in.
        if who.ill.is_none() {
            look.extras = dress.extras;
        }
    }
    // The era dresses whoever their trade does not: in the industrial one men wear a flat cap
    // and women a long dress and a headscarf; later, heads go bare.
    if who.era == 2 && who.trade == Trade::None && !who.field && who.size > 0.9 {
        if who.female {
            look.robe = true;
            look.hat = Hat::Scarf;
            look.hat_color = "bone";
        } else {
            look.hat = Hat::Cap;
            look.hat_color = "warm_charcoal";
        }
    }
    if who.ill.is_some() && !matches!(look.hat, Hat::Hood | Hat::Scarf) {
        // Nobody keeps a hat on over a fever.
        look.hat = Hat::None;
    }
    match who.holds {
        Hold::Own => {}
        Hold::Bucket => {
            look.carries = true;
            look.tool = Some((tools::bucket, 5.8));
        }
        Hold::Nothing => look.tool = None,
        Hold::Good(good) => {
            look.carries = true;
            look.goods = Some(good);
            look.tool = None;
        }
    }
    if who.age >= 72 && look.tool.is_none() && who.holds == Hold::Own {
        // The very old lean on a stick.
        look.carries = true;
        look.tool = Some((tools::cane, 5.9));
    }
    posed(b, &look, pose);
}

/// Who bears arms: the levy of the town that began a war, that of the town it goes against (and
/// of any town against those who rise), and those who rise, in what they work in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Marching,
    Defending,
    Risen,
}

/// One of a levy, in the arms and the clothes of an era. It walks when asked for its walk;
/// otherwise its loop is a fight, and the first drawing of it is standing ready. `other` is the
/// second figure of the pair a rank is made of, so it is not one person many times.
pub(super) fn levy(b: &mut Builder, era: u8, side: Side, other: bool) {
    // Twice round in a loop: draw back, strike, hold, recover.
    const BLOWS: [f32; 6] = [0.0, 0.45, 0.9, -1.0, -1.0, 0.45];
    let step = b.step.map(|step| step & !super::motion::WALKING);
    let (walks, beat) = (b.walks(), step.unwrap_or(0) as usize % BLOWS.len());
    let guns = side != Side::Risen && (2..5).contains(&era);
    let swing = match (walks, guns) {
        (true, _) => 0.0,
        // A line of guns levels them, fires and loads again.
        (false, true) => [0.0, -0.8, -1.0, -1.0, -0.8, -0.7][beat],
        (false, false) => BLOWS[beat],
    };
    let shot = guns && !walks && beat == 3;
    let tool: Tool = match (side, era) {
        (Side::Risen, 0..=2) if !other => tools::pitchfork,
        (Side::Risen, 0..=3) if other => tools::torch,
        (Side::Risen, _) if other => tools::banner,
        (Side::Risen, _) => tools::wrench,
        (_, 0 | 1) => tools::spear,
        (_, 2) if shot => tools::musket_fired,
        (_, 2) => tools::musket,
        (_, 3 | 4) if shot => tools::rifle_fired,
        (_, 3 | 4) => tools::rifle,
        _ => tools::prod,
    };
    // Held by its foot to walk, past its middle to thrust or to aim.
    let grip = match (side, swing != 0.0) {
        (Side::Risen, _) => 3.0,
        (_, true) => 7.4,
        (_, false) => 4.4,
    };
    let cloth = match side {
        Side::Marching => "madder",
        Side::Defending => "indigo",
        Side::Risen if other => "ochre",
        Side::Risen => "moss",
    };
    let armed = side != Side::Risen;
    let look = Look {
        skin: if other { "e" } else { "b" },
        hair: if other { "hair_black" } else { "hair_auburn" },
        cloth,
        dye: cloth,
        legs: match era {
            0 => "wood_mid",
            4 => "cloth_indigo_dark",
            5 => "plaster_shadow",
            _ => "cloth_charcoal",
        },
        hat: match (armed, era) {
            (true, 0) => Hat::Hood,
            (true, 2) => Hat::Cap,
            (true, _) => Hat::Helmet,
            (false, 0 | 1) if !other => Hat::Straw,
            (false, 2) => Hat::Cap,
            _ => Hat::None,
        },
        hat_color: match (armed, era) {
            (true, 0) if side == Side::Marching => "cloth_madder",
            (true, 0) => "cloth_indigo",
            (true, 1) => "rock_mid",
            (true, 2) => "soft_black",
            (true, 3 | 4) => "cloth_moss_dark",
            (true, _) => "bone",
            (false, 2) => "warm_charcoal",
            _ => "thatch_mid",
        },
        beard: !other && era < 3,
        long_hair: other,
        apron: (armed && era == 4).then_some("cloth_moss_dark"),
        era,
        carries: walks,
        tool: Some((tool, grip)),
        ..PLAIN
    };
    let pose = if walks {
        Pose::walking(step.unwrap_or(0) as f32 / super::motion::STEPS as f32)
    } else if swing == 0.0 {
        Pose::REST
    } else if guns {
        // Whoever aims stands firm: only the arm comes up.
        Pose {
            swing,
            bow: 0.08,
            turn: -0.12,
            ..Pose::REST
        }
    } else {
        super::gestures::work(swing)
    };
    posed(b, &look, pose);
    if !armed || guns {
        return;
    }
    // A shield on the other arm, pushed forward as the blow goes home.
    let k = U * look.size;
    let out = 1.9 + 3.2 * pose.bow.max(0.0) + 0.5 * (-swing).max(0.0);
    let at = |x: f32, y: f32, z: f32| [x * k, (y + pose.bob) * k, (out + z) * k];
    let device = b.color(&format!("cloth_{cloth}"));
    match era {
        0 => {
            // Hide stretched on a frame of withies.
            let (hide, frame) = (b.color("thatch_mid"), b.color("wood_dark"));
            b.block(
                at(-3.3, 4.0, 0.0),
                0.12,
                [3.4 * k, 5.2 * k, 0.5 * k],
                hide,
                Some(frame),
            );
            b.block(
                at(-3.3, 6.0, 0.3),
                0.12,
                [3.5 * k, 0.8 * k, 0.3 * k],
                device,
                None,
            );
        }
        1 => {
            // Boards painted in the town's color, with a rim and an iron boss.
            let (rim, iron) = (b.color("wood_dark"), b.color("rock_light"));
            let ring = |r: f32| {
                (0..10)
                    .map(|n| {
                        let a = n as f32 * std::f32::consts::TAU / 10.0;
                        (r * a.cos(), r * a.sin())
                    })
                    .collect::<Vec<_>>()
            };
            let face = Frame::at(at(-3.3, 6.6, 0.0), k, 0.0, 0.12);
            super::extrude(b, &face, &ring(2.8), 0.0, 0.45, rim);
            super::extrude(b, &face, &ring(2.35), 0.4, 0.6, device);
            super::extrude(b, &face, &ring(0.8), 0.55, 1.0, iron);
        }
        _ => {
            // A clear shield with a band of the town's color, as whoever keeps order carries.
            let (glass, edge) = (b.color("water_foam"), b.color("bone"));
            b.block(
                at(-3.0, 3.2, 0.2),
                0.1,
                [3.9 * k, 7.0 * k, 0.35 * k],
                glass,
                Some(edge),
            );
            b.block(
                at(-3.0, 7.4, 0.45),
                0.1,
                [3.9 * k, 1.1 * k, 0.25 * k],
                device,
                None,
            );
        }
    }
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
            bowed(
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
                0.2,
                0.16,
            )
        },
    },
    Model {
        id: "figure_mourner",
        nombre: "Doliente",
        build: |b| {
            bowed(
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
                0.08,
                0.34,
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
                    tool: Some((tools::spear, 7.2)),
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
/// celebrates. Their gestures are those of `gestures.rs`.
pub const POSES: &[Model] = &[
    Model {
        id: "pose_asleep",
        nombre: "Dormida",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::None, true, super::gestures::asleep(step))
        },
    },
    Model {
        id: "pose_sick",
        nombre: "Enfermo, sentado",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::Craft, false, super::gestures::ailing(step))
        },
    },
    Model {
        id: "pose_carrying",
        nombre: "Cargando la cosecha",
        build: |b| {
            let turn = b.step.map_or(0.25, |_| b.phase());
            let walking = super::gestures::laden(Pose::walking(turn));
            pose_of(b, Trade::None, true, walking)
        },
    },
    Model {
        id: "pose_eating",
        nombre: "Comiendo",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::Medicine, true, super::gestures::eating(step))
        },
    },
    Model {
        id: "pose_grieving",
        nombre: "De duelo",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::Faith, false, super::gestures::grieving(step))
        },
    },
    Model {
        id: "pose_arguing",
        nombre: "Discutiendo",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::Craft, false, super::gestures::arguing(step))
        },
    },
    Model {
        id: "pose_celebrating",
        nombre: "Celebrando",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::Commerce, true, super::gestures::celebrating(step))
        },
    },
    Model {
        id: "pose_hoeing",
        nombre: "Labrando",
        build: |b| {
            let step = b.step.unwrap_or(0);
            let who = Villager {
                field: true,
                ..SAMPLE
            };
            villager(b, &who, Pose::at(6 + (step / 2 + 1) % 6, true));
        },
    },
    Model {
        id: "pose_praying",
        nombre: "Rezando",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::None, true, super::gestures::praying(step))
        },
    },
    Model {
        id: "pose_reading",
        nombre: "Leyendo",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::None, false, super::gestures::reading(step))
        },
    },
    Model {
        id: "pose_buying",
        nombre: "Comprando",
        build: |b| {
            let step = b.step.unwrap_or(0);
            pose_of(b, Trade::None, true, super::gestures::buying(step))
        },
    },
    Model {
        id: "pose_fetching",
        nombre: "Con el cubo",
        build: |b| {
            let who = Villager {
                holds: Hold::Bucket,
                female: true,
                cloth: "indigo",
                ..SAMPLE
            };
            let stride = if b.step.is_some() { b.wave(0.0) } else { 0.6 };
            villager(
                b,
                &who,
                Pose {
                    stride,
                    ..Pose::REST
                },
            );
        },
    },
    Model {
        id: "pose_perched",
        nombre: "En el banco",
        build: |b| {
            super::set(b, "prop_bench", [0.0; 3], 0.0, 1.0);
            pose_of(
                b,
                Trade::None,
                false,
                Pose {
                    perch: true,
                    ..Pose::REST
                },
            )
        },
    },
    Model {
        id: "dress_industrial_man",
        nombre: "Era industrial: él",
        build: |b| dressed(b, 1, false),
    },
    Model {
        id: "dress_industrial_woman",
        nombre: "Era industrial: ella",
        build: |b| dressed(b, 1, true),
    },
    Model {
        id: "dress_network_man",
        nombre: "Era de la red: él",
        build: |b| dressed(b, 2, false),
    },
    Model {
        id: "dress_network_woman",
        nombre: "Era de la red: ella",
        build: |b| dressed(b, 2, true),
    },
    Model {
        id: "dress_horizon_man",
        nombre: "Horizonte: él",
        build: |b| dressed(b, 3, false),
    },
    Model {
        id: "dress_horizon_woman",
        nombre: "Horizonte: ella",
        build: |b| dressed(b, 3, true),
    },
];

pub(super) const SAMPLE: Villager = Villager {
    skin: "c",
    hair: "hair_brown",
    cloth: "ochre",
    female: false,
    size: 1.0,
    trade: Trade::None,
    field: false,
    holds: Hold::Own,
    era: 1,
    age: 30,
    wounded: false,
    ill: None,
    rules: false,
};

/// Someone with an illness, for the catalog.
pub(super) fn sick(b: &mut Builder, ill: Ailment, pose: Pose) {
    let female = matches!(ill, Ailment::Flux | Ailment::Pox | Ailment::Plague);
    let who = Villager {
        ill: Some(ill),
        female,
        skin: if female { "b" } else { "c" },
        cloth: ["moss", "indigo", "madder"][ill as usize % 3],
        ..SAMPLE
    };
    villager(b, &who, pose);
}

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

/// One life at six ages, to see what the years do: a toddler, a child, a youth, a grown
/// person, the middle years and old age. They alternate a man and a woman.
pub const AGES: &[Model] = &[
    Model {
        id: "age_toddler",
        nombre: "2 años",
        build: |b| aged(b, 2, true),
    },
    Model {
        id: "age_child",
        nombre: "7 años",
        build: |b| aged(b, 7, false),
    },
    Model {
        id: "age_youth",
        nombre: "14 años",
        build: |b| aged(b, 14, true),
    },
    Model {
        id: "age_grown",
        nombre: "25 años",
        build: |b| aged(b, 25, false),
    },
    Model {
        id: "age_middle",
        nombre: "50 años",
        build: |b| aged(b, 50, true),
    },
    Model {
        id: "age_middle_man",
        nombre: "55 años",
        build: |b| aged(b, 55, false),
    },
    Model {
        id: "age_old",
        nombre: "68 años",
        build: |b| aged(b, 68, true),
    },
    Model {
        id: "age_very_old",
        nombre: "80 años",
        build: |b| aged(b, 80, false),
    },
    Model {
        id: "age_wounded",
        nombre: "Herido",
        build: |b| {
            let who = Villager {
                wounded: true,
                ill: None,
                ..SAMPLE
            };
            villager(b, &who, Pose::REST);
        },
    },
];

fn aged(b: &mut Builder, age: u32, female: bool) {
    let who = Villager {
        age,
        female,
        size: f32::from(crate::people::stature(age)) / 100.0,
        hair: match age {
            72.. => "hair_white",
            58.. => "hair_gray",
            _ => "hair_brown",
        },
        cloth: if female { "madder" } else { "indigo" },
        ..SAMPLE
    };
    let walk = Pose {
        stride: if b.step.is_some() { b.wave(0.0) } else { 0.0 },
        ..Pose::REST
    };
    villager(b, &who, walk);
}

/// A villager with no trade, dressed as an era dresses.
fn dressed(b: &mut Builder, era: u8, female: bool) {
    let who = Villager {
        era,
        female,
        skin: if female { "d" } else { "c" },
        cloth: ["ochre", "madder", "indigo", "undyed"][usize::from(era) % 4],
        ..SAMPLE
    };
    let stride = if b.step.is_some() { b.wave(0.0) } else { 0.0 };
    villager(
        b,
        &who,
        Pose {
            stride,
            ..Pose::REST
        },
    );
}

/// The four trades as each later era dresses them.
pub const OUTFITS: &[Model] = &[
    Model {
        id: "outfit_merchant_0",
        nombre: "Mercader · orígenes",
        build: |b| outfit(b, Trade::Commerce, 0),
    },
    Model {
        id: "outfit_merchant_2",
        nombre: "Mercader · industrial",
        build: |b| outfit(b, Trade::Commerce, 2),
    },
    Model {
        id: "outfit_merchant_3",
        nombre: "Mercader · electricidad",
        build: |b| outfit(b, Trade::Commerce, 3),
    },
    Model {
        id: "outfit_merchant_4",
        nombre: "Mercader · internet",
        build: |b| outfit(b, Trade::Commerce, 4),
    },
    Model {
        id: "outfit_merchant_5",
        nombre: "Mercader · automatización",
        build: |b| outfit(b, Trade::Commerce, 5),
    },
    Model {
        id: "outfit_merchant_6",
        nombre: "Mercader · horizonte",
        build: |b| outfit(b, Trade::Commerce, 6),
    },
    Model {
        id: "outfit_smith_0",
        nombre: "Artesano · orígenes",
        build: |b| outfit(b, Trade::Craft, 0),
    },
    Model {
        id: "outfit_smith_2",
        nombre: "Artesano · industrial",
        build: |b| outfit(b, Trade::Craft, 2),
    },
    Model {
        id: "outfit_smith_3",
        nombre: "Artesano · electricidad",
        build: |b| outfit(b, Trade::Craft, 3),
    },
    Model {
        id: "outfit_smith_4",
        nombre: "Artesano · internet",
        build: |b| outfit(b, Trade::Craft, 4),
    },
    Model {
        id: "outfit_smith_5",
        nombre: "Artesano · automatización",
        build: |b| outfit(b, Trade::Craft, 5),
    },
    Model {
        id: "outfit_smith_6",
        nombre: "Artesano · horizonte",
        build: |b| outfit(b, Trade::Craft, 6),
    },
    Model {
        id: "outfit_healer_0",
        nombre: "Sanadora · orígenes",
        build: |b| outfit(b, Trade::Medicine, 0),
    },
    Model {
        id: "outfit_healer_2",
        nombre: "Sanadora · industrial",
        build: |b| outfit(b, Trade::Medicine, 2),
    },
    Model {
        id: "outfit_healer_3",
        nombre: "Sanadora · electricidad",
        build: |b| outfit(b, Trade::Medicine, 3),
    },
    Model {
        id: "outfit_healer_4",
        nombre: "Sanadora · internet",
        build: |b| outfit(b, Trade::Medicine, 4),
    },
    Model {
        id: "outfit_healer_5",
        nombre: "Sanadora · automatización",
        build: |b| outfit(b, Trade::Medicine, 5),
    },
    Model {
        id: "outfit_healer_6",
        nombre: "Sanadora · horizonte",
        build: |b| outfit(b, Trade::Medicine, 6),
    },
    Model {
        id: "outfit_priest_0",
        nombre: "Sacerdote · orígenes",
        build: |b| outfit(b, Trade::Faith, 0),
    },
    Model {
        id: "outfit_priest_2",
        nombre: "Sacerdote · industrial",
        build: |b| outfit(b, Trade::Faith, 2),
    },
    Model {
        id: "outfit_priest_3",
        nombre: "Sacerdote · electricidad",
        build: |b| outfit(b, Trade::Faith, 3),
    },
    Model {
        id: "outfit_priest_4",
        nombre: "Sacerdote · internet",
        build: |b| outfit(b, Trade::Faith, 4),
    },
    Model {
        id: "outfit_priest_5",
        nombre: "Sacerdote · automatización",
        build: |b| outfit(b, Trade::Faith, 5),
    },
    Model {
        id: "outfit_priest_6",
        nombre: "Sacerdote · horizonte",
        build: |b| outfit(b, Trade::Faith, 6),
    },
    Model {
        id: "outfit_neighbour_0",
        nombre: "Vecino · orígenes",
        build: |b| outfit(b, Trade::None, 0),
    },
    Model {
        id: "outfit_neighbour_4",
        nombre: "Vecino · internet",
        build: |b| outfit(b, Trade::None, 4),
    },
    Model {
        id: "outfit_neighbour_5",
        nombre: "Vecino · automatización",
        build: |b| outfit(b, Trade::None, 5),
    },
];

pub(super) fn outfit(b: &mut Builder, trade: Trade, era: u8) {
    let female = matches!(
        trade,
        Trade::Medicine
            | Trade::Herd
            | Trade::Forest
            | Trade::Clerk
            | Trade::Envoy
            | Trade::Judge
            | Trade::Guard
            | Trade::Spy
    );
    let who = Villager {
        trade,
        era,
        female,
        skin: if female { "e" } else { "b" },
        cloth: match trade {
            Trade::Commerce => "berry",
            Trade::Craft => "indigo",
            Trade::Medicine => "moss",
            Trade::Farm | Trade::Politics | Trade::Fish => "ochre",
            Trade::Herd | Trade::Envoy => "berry",
            Trade::Forest | Trade::Sailor => "madder",
            Trade::Mine | Trade::Tax => "moss",
            _ => "indigo",
        },
        ..SAMPLE
    };
    // The people of a calling are shown at their work; the others walk, and then work.
    let pose = match b.step {
        Some(step) if trade.is_calling() => labors::labor(trade, era).pose(step),
        Some(step) => Pose::at(step, !matches!(trade, Trade::Commerce | Trade::Faith)),
        None => Pose::REST,
    };
    villager(b, &who, pose);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn children_the_old_and_the_wounded_walk_in_their_own_way() {
        let grown = Villager { age: 30, ..SAMPLE };
        let others = [
            Villager {
                age: 7,
                size: 0.6,
                ..SAMPLE
            },
            Villager { age: 75, ..SAMPLE },
            Villager {
                wounded: true,
                age: 30,
                ..SAMPLE
            },
        ];
        let walk = |who: &Villager| -> Vec<Pose> {
            (0..12)
                .map(|k| gait(who, Pose::walking(k as f32 / 12.0)))
                .collect()
        };
        let plain: Vec<Pose> = (0..12).map(|k| Pose::walking(k as f32 / 12.0)).collect();
        assert_eq!(walk(&grown), plain);
        let walks: Vec<_> = others.iter().map(walk).collect();
        for (n, one) in walks.iter().enumerate() {
            assert_ne!(*one, plain);
            assert!(walks[..n].iter().all(|other| other != one));
        }
        // Whoever stands still stands as anybody does.
        for who in &others {
            assert_eq!(gait(who, Pose::REST), Pose::REST);
        }
    }
}
