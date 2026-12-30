//! What people carry in their hands: fish on a cord or in a basket, bread, a sack, flour, a jug,
//! firewood, books, tools and a covered dish. Each has three ways of being carried as the eras go:
//! by cord, wicker and cloth; in paper and card; and in the closed boxes of the last two. Each is
//! drawn hanging under `GRIP`, so a hand can take it (`figures::Hold::Good`), in figure units as
//! the tools are (`tools::U`).
use super::shapes::{ball, tube};
use super::tools::U;
use super::{Builder, Frame, Model};

/// How high above the foot of a thing the hand takes it, in figure units.
pub(crate) const GRIP: f32 = 5.6;

type Color = [f32; 4];

/// What is in somebody's hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Good {
    FishString,
    FishBasket,
    Bread,
    Sack,
    Flour,
    Jug,
    Firewood,
    Books,
    Tools,
    Dish,
}

/// How an era wraps what is carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wrap {
    Hand,
    Paper,
    Box,
}

pub(crate) fn wrap(look: u8) -> Wrap {
    match look {
        0..=2 => Wrap::Hand,
        3 | 4 => Wrap::Paper,
        _ => Wrap::Box,
    }
}

impl Good {
    pub const ALL: [Good; 10] = [
        Good::FishString,
        Good::FishBasket,
        Good::Bread,
        Good::Sack,
        Good::Flour,
        Good::Jug,
        Good::Firewood,
        Good::Books,
        Good::Tools,
        Good::Dish,
    ];

    /// The model of the agrarian era, the base of its row in `forms::FORMS`.
    pub fn model(self) -> &'static str {
        match self {
            Good::FishString => "carry_fish_string",
            Good::FishBasket => "carry_fish_basket",
            Good::Bread => "carry_bread",
            Good::Sack => "carry_sack",
            Good::Flour => "carry_flour",
            Good::Jug => "carry_jug",
            Good::Firewood => "carry_firewood",
            Good::Books => "carry_books",
            Good::Tools => "carry_tools",
            Good::Dish => "carry_dish",
        }
    }
}

/// Draws a good as the era of `look` carries it, hanging under the grip.
pub(crate) fn draw(b: &mut Builder, f: &Frame, good: Good, look: u8) {
    let how = wrap(look);
    match (good, how) {
        (Good::FishString, Wrap::Hand) => string_of_fish(b, f),
        (Good::FishString, Wrap::Paper) => parcel(b, f, "bone", "cloth_slate", 2.0),
        (Good::FishString, Wrap::Box) => cooler(b, f, "water_shallow"),
        (Good::FishBasket, Wrap::Hand) => {
            basket(b, f, "thatch_mid");
            for (x, z, turn) in [(-0.7, 0.3, 1.0), (0.6, -0.2, -1.0), (0.0, 0.8, 1.0)] {
                fish(b, f, [x, 2.5, z], 2.6 * turn);
            }
        }
        (Good::FishBasket, Wrap::Paper) => bag(b, f, "cloth_slate_light", Some("fish")),
        (Good::FishBasket, Wrap::Box) => crate_box(b, f, "water_shallow", "fish"),
        (Good::Bread, Wrap::Hand) => {
            basket(b, f, "thatch_mid");
            loaves(b, f);
        }
        (Good::Bread, Wrap::Paper) => bag(b, f, "sand_light", Some("bread")),
        (Good::Bread, Wrap::Box) => crate_box(b, f, "pale_gold", "bread"),
        (Good::Sack, Wrap::Hand) => sack(b, f, "thatch_mid", "thatch_dark"),
        (Good::Sack, Wrap::Paper) => sack(b, f, "sand_mid", "cloth_indigo"),
        (Good::Sack, Wrap::Box) => crate_box(b, f, "cloth_ochre", "grain"),
        (Good::Flour, Wrap::Hand) => sack(b, f, "cloth_undyed_light", "cloth_undyed_dark"),
        (Good::Flour, Wrap::Paper) => parcel(b, f, "bone", "cloth_madder", 3.0),
        (Good::Flour, Wrap::Box) => crate_box(b, f, "bone", "flour"),
        (Good::Jug, Wrap::Hand) => jug(b, f, "terracotta"),
        (Good::Jug, Wrap::Paper) => bottle(b, f, "cloth_moss"),
        (Good::Jug, Wrap::Box) => bottle(b, f, "water_shallow"),
        (Good::Firewood, Wrap::Hand) => faggot(b, f),
        (Good::Firewood, Wrap::Paper) => parcel(b, f, "warm_charcoal", "cloth_ochre", 3.2),
        (Good::Firewood, Wrap::Box) => cell(b, f),
        (Good::Books, Wrap::Hand) => books(b, f, "thatch_dark"),
        (Good::Books, Wrap::Paper) => books(b, f, "cloth_indigo"),
        (Good::Books, Wrap::Box) => slate(b, f),
        (Good::Tools, Wrap::Hand) => tool_roll(b, f, "cloth_undyed"),
        (Good::Tools, Wrap::Paper) => toolbox(b, f, "cloth_madder"),
        (Good::Tools, Wrap::Box) => toolbox(b, f, "bone"),
        (Good::Dish, Wrap::Hand) => dish(b, f, "terracotta", "cloth_undyed_light"),
        (Good::Dish, Wrap::Paper) => dish(b, f, "rock_light", "cloth_madder_light"),
        (Good::Dish, Wrap::Box) => crate_box(b, f, "bone", "dish"),
    }
}

fn block(b: &mut Builder, f: &Frame, at: [f32; 3], size: [f32; 3], color: Color) {
    let k = f.scale;
    let mid = f.p(at[0], at[1], at[2]);
    b.block(
        mid,
        -f.yaw,
        [size[0] * k, size[1] * k, size[2] * k],
        color,
        Some(color),
    );
}

fn bead(b: &mut Builder, f: &Frame, at: [f32; 3], radii: [f32; 3], color: Color) {
    let k = f.scale;
    let dark = b.shade(color);
    ball(
        b,
        f.p(at[0], at[1], at[2]),
        [radii[0] * k, radii[1] * k, radii[2] * k],
        0.0,
        [dark, color, color],
    );
}

fn line(b: &mut Builder, f: &Frame, from: [f32; 3], to: [f32; 3], thick: f32, color: Color) {
    let a = f.p(from[0], from[1], from[2]);
    let z = f.p(to[0], to[1], to[2]);
    b.beam(a, z, thick * f.scale, color);
}

/// The handle the hand closes on, and two cords down to `y` at `x` either side.
fn strap(b: &mut Builder, f: &Frame, x: f32, y: f32, color: &str) {
    let color = b.color(color);
    line(b, f, [-0.7, GRIP, 0.0], [0.7, GRIP, 0.0], 0.45, color);
    for side in [-1.0, 1.0] {
        line(
            b,
            f,
            [side * 0.5, GRIP, 0.0],
            [side * x, y, 0.0],
            0.3,
            color,
        );
    }
}

/// A fish that hangs or lies, `long` from tail to nose (negative turns it round).
fn fish(b: &mut Builder, f: &Frame, at: [f32; 3], long: f32) {
    let (back, fin) = (b.color("cloth_slate_light"), b.color("cloth_slate"));
    let size = long.abs();
    bead(b, f, at, [size * 0.42, size * 0.18, size * 0.2], back);
    bead(
        b,
        f,
        [at[0] - long * 0.45, at[1], at[2]],
        [size * 0.1, size * 0.2, size * 0.07],
        fin,
    );
}

fn string_of_fish(b: &mut Builder, f: &Frame) {
    let (cord, back, belly) = (
        b.color("thatch_dark"),
        b.color("cloth_slate_light"),
        b.color("bone"),
    );
    line(b, f, [-0.7, GRIP, 0.0], [0.7, GRIP, 0.0], 0.45, cord);
    line(b, f, [0.0, GRIP, 0.0], [0.0, 3.6, 0.0], 0.25, cord);
    // Three fish hung by the gills, heads up, each turned a little.
    for (x, low) in [(-1.0, 1.5), (0.0, 0.0), (1.0, 1.2)] {
        line(b, f, [0.0, 3.8, 0.0], [x, low + 2.9, 0.0], 0.2, cord);
        bead(b, f, [x, low + 1.7, 0.0], [0.55, 1.3, 0.45], back);
        bead(b, f, [x, low + 1.7, 0.2], [0.38, 1.0, 0.35], belly);
        for side in [-1.0, 1.0] {
            line(
                b,
                f,
                [x, low + 0.55, 0.0],
                [x + side * 0.5, low, 0.0],
                0.3,
                back,
            );
        }
    }
}

fn basket(b: &mut Builder, f: &Frame, wicker: &str) {
    let color = b.color(wicker);
    let rim = b.shade(color);
    let k = f.scale;
    let low = f.p(0.0, 0.0, 0.0);
    b.prism(low, 1.7 * k, 2.2 * k, 9, color, rim, 0.0);
    b.prism(f.p(0.0, 1.9, 0.0), 1.95 * k, 0.4 * k, 9, rim, rim, 0.0);
    // The bow of the handle, over to the hand.
    let way = [
        [-1.8, 2.2, 0.0],
        [-1.4, 4.4, 0.0],
        [0.0, GRIP, 0.0],
        [1.4, 4.4, 0.0],
        [1.8, 2.2, 0.0],
    ];
    for pair in way.windows(2) {
        line(b, f, pair[0], pair[1], 0.35, rim);
    }
}

fn loaves(b: &mut Builder, f: &Frame) {
    let (crust, crumb) = (b.color("cloth_ochre"), b.color("pale_gold"));
    for (x, z) in [(-0.8, 0.2), (0.7, -0.3), (0.0, 0.7)] {
        bead(b, f, [x, 2.6, z], [1.0, 0.65, 0.8], crust);
        line(b, f, [x - 0.4, 3.2, z], [x + 0.4, 3.25, z], 0.2, crumb);
    }
}

/// A sack held by its tied neck.
fn sack(b: &mut Builder, f: &Frame, cloth: &str, tie: &str) {
    let (cloth, tie) = (b.color(cloth), b.color(tie));
    bead(b, f, [0.0, 1.9, 0.0], [2.0, 2.0, 1.6], cloth);
    let k = f.scale;
    tube(
        b,
        &[
            (f.p(0.0, 3.4, 0.0), 1.1 * k),
            (f.p(0.0, 4.5, 0.0), 0.45 * k),
            (f.p(0.0, GRIP + 0.3, 0.0), 0.75 * k),
        ],
        6,
        cloth,
    );
    block(b, f, [0.0, 4.3, 0.0], [1.1, 0.4, 1.1], tie);
}

/// A tied parcel, `wide` from side to side.
fn parcel(b: &mut Builder, f: &Frame, paper: &str, tie: &str, wide: f32) {
    let (paper, band) = (b.color(paper), b.color(tie));
    block(b, f, [0.0, 0.3, 0.0], [wide, 2.2, 1.7], paper);
    block(b, f, [0.0, 1.2, 0.0], [wide + 0.1, 0.35, 1.8], band);
    strap(b, f, wide * 0.3, 2.5, tie);
}

/// A shopping bag with what is in it looking out.
fn bag(b: &mut Builder, f: &Frame, paper: &str, peek: Option<&str>) {
    let color = b.color(paper);
    block(b, f, [0.0, 0.0, 0.0], [3.0, 3.4, 1.8], color);
    let fold = b.shade(color);
    block(b, f, [0.0, 3.0, 0.0], [3.1, 0.4, 1.9], fold);
    strap(b, f, 0.8, 3.4, "warm_charcoal");
    match peek {
        Some("fish") => {
            let tail = b.color("cloth_slate");
            for (x, lean) in [(-0.7, -0.4), (0.6, 0.5)] {
                line(b, f, [x, 3.2, 0.3], [x + lean, 4.3, 0.3], 0.5, tail);
                bead(b, f, [x + lean * 1.3, 4.6, 0.3], [0.6, 0.35, 0.2], tail);
            }
        }
        Some("bread") => {
            let crust = b.color("cloth_ochre");
            for (x, lean) in [(-0.6, -0.5), (0.7, 0.4)] {
                line(b, f, [x, 2.8, -0.2], [x + lean, 5.0, -0.2], 0.85, crust);
            }
        }
        _ => {}
    }
}

/// A box that keeps things cold, hung by its handle.
fn cooler(b: &mut Builder, f: &Frame, body: &str) {
    let (body, lid) = (b.color(body), b.color("bone"));
    block(b, f, [0.0, 0.0, 0.0], [3.6, 2.4, 2.2], body);
    block(b, f, [0.0, 2.4, 0.0], [3.8, 0.6, 2.4], lid);
    strap(b, f, 1.4, 3.0, "rock_dark");
}

/// The closed box of the last eras, with what it holds marked on its face.
fn crate_box(b: &mut Builder, f: &Frame, mark: &str, what: &str) {
    let (shell, seam, tone) = (b.color("bone"), b.color("rock_mid"), b.color(mark));
    block(b, f, [0.0, 0.0, 0.0], [3.4, 2.8, 2.4], shell);
    block(b, f, [0.0, 1.9, 0.0], [3.5, 0.25, 2.5], seam);
    strap(b, f, 1.3, 2.8, "rock_dark");
    let z = 1.25;
    match what {
        "fish" => fish(b, f, [0.1, 1.0, z], 2.2),
        "bread" => bead(b, f, [0.0, 1.0, z], [1.0, 0.6, 0.25], tone),
        "grain" => {
            for x in [-0.6, 0.0, 0.6] {
                line(b, f, [x, 0.4, z], [x, 1.6, z], 0.3, tone);
            }
        }
        "flour" => block(b, f, [0.0, 0.5, z], [1.2, 1.1, 0.2], seam),
        _ => {
            bead(b, f, [0.0, 0.8, z], [1.1, 0.45, 0.2], seam);
            bead(b, f, [0.0, 1.35, z], [0.35, 0.3, 0.2], tone);
        }
    }
    block(b, f, [-1.2, 2.2, z - 0.05], [0.4, 0.4, 0.2], tone);
}

fn jug(b: &mut Builder, f: &Frame, clay: &str) {
    let clay = b.color(clay);
    let dark = b.shade(clay);
    bead(b, f, [0.0, 1.9, 0.0], [1.8, 1.9, 1.8], clay);
    let k = f.scale;
    tube(
        b,
        &[
            (f.p(0.0, 3.4, 0.0), 0.9 * k),
            (f.p(0.0, 4.2, 0.0), 0.6 * k),
            (f.p(0.0, 4.9, 0.0), 0.85 * k),
        ],
        7,
        clay,
    );
    for pair in [
        [[0.7, 4.7, 0.0], [1.7, GRIP, 0.0]],
        [[1.7, GRIP, 0.0], [2.1, 3.6, 0.0]],
        [[2.1, 3.6, 0.0], [1.5, 2.6, 0.0]],
    ] {
        line(b, f, pair[0], pair[1], 0.4, dark);
    }
}

fn bottle(b: &mut Builder, f: &Frame, glass: &str) {
    let (glass, cap) = (b.color(glass), b.color("bone"));
    let k = f.scale;
    tube(
        b,
        &[
            (f.p(0.0, 0.0, 0.0), 1.3 * k),
            (f.p(0.0, 3.2, 0.0), 1.3 * k),
            (f.p(0.0, 4.4, 0.0), 0.5 * k),
            (f.p(0.0, GRIP, 0.0), 0.5 * k),
        ],
        8,
        glass,
    );
    block(b, f, [0.0, GRIP, 0.0], [1.1, 0.5, 1.1], cap);
    block(b, f, [0.0, 1.2, 0.0], [2.7, 1.2, 2.7], cap);
}

/// Sticks tied in a faggot.
fn faggot(b: &mut Builder, f: &Frame) {
    let (bark, cut, cord) = (
        b.color("wood_mid"),
        b.color("wood_light"),
        b.color("thatch_dark"),
    );
    for (y, z, long) in [
        (0.5, -0.5, 2.5),
        (0.5, 0.5, 2.8),
        (1.3, 0.0, 3.0),
        (1.4, -0.8, 2.3),
        (1.4, 0.8, 2.4),
        (2.2, -0.3, 2.6),
        (2.2, 0.4, 2.2),
    ] {
        line(b, f, [-long, y, z], [long, y, z], 0.75, bark);
        for side in [-1.0, 1.0] {
            bead(b, f, [side * long, y, z], [0.15, 0.4, 0.4], cut);
        }
    }
    for x in [-1.2, 1.2] {
        block(b, f, [x, 0.0, 0.0], [0.35, 2.7, 2.4], cord);
    }
    strap(b, f, 1.2, 2.7, "thatch_dark");
}

/// A charged cell: what a home that no longer burns wood carries for its heat.
fn cell(b: &mut Builder, f: &Frame) {
    let (shell, band, lit) = (
        b.color("rock_light"),
        b.color("rock_dark"),
        b.color("water_foam"),
    );
    block(b, f, [0.0, 0.0, 0.0], [3.0, 3.2, 1.8], shell);
    block(b, f, [0.0, 0.5, 0.0], [3.1, 0.4, 1.9], band);
    for x in [-0.8, 0.0, 0.8] {
        block(b, f, [x, 1.6, 0.95], [0.45, 0.9, 0.1], lit);
    }
    strap(b, f, 1.0, 3.2, "rock_dark");
}

/// Books held by a strap, each with its own cover.
fn books(b: &mut Builder, f: &Frame, tie: &str) {
    let pages = b.color("parchment");
    let covers = ["cloth_madder", "cloth_indigo", "cloth_moss"];
    for (n, cover) in covers.iter().enumerate() {
        let color = b.color(cover);
        let y = n as f32 * 0.95;
        let x = (n as f32 - 1.0) * 0.25;
        block(b, f, [x, y, 0.0], [3.0, 0.25, 2.2], color);
        block(b, f, [x, y + 0.25, -0.05], [2.8, 0.45, 2.0], pages);
        block(b, f, [x, y + 0.7, 0.0], [3.0, 0.25, 2.2], color);
    }
    strap(b, f, 0.9, 2.85, tie);
}

/// The one flat slate that holds them all.
fn slate(b: &mut Builder, f: &Frame) {
    let (edge, face, line_tone) = (
        b.color("bone"),
        b.color("soft_black"),
        b.color("water_shallow"),
    );
    block(b, f, [0.0, 0.4, 0.0], [3.2, 4.0, 0.45], edge);
    block(b, f, [0.0, 0.7, 0.25], [2.7, 3.4, 0.1], face);
    for n in 0..4 {
        block(
            b,
            f,
            [-0.2, 1.3 + n as f32 * 0.65, 0.32],
            [1.8, 0.2, 0.05],
            line_tone,
        );
    }
    strap(b, f, 1.0, 4.4, "rock_dark");
}

/// Tools rolled in a cloth, their heads and handles out of the ends.
fn tool_roll(b: &mut Builder, f: &Frame, cloth: &str) {
    let (cloth, tie, wood, iron) = (
        b.color(cloth),
        b.color("thatch_dark"),
        b.color("wood_light"),
        b.color("rock_dark"),
    );
    let k = f.scale;
    tube(
        b,
        &[
            (f.p(-2.0, 1.4, 0.0), 1.2 * k),
            (f.p(2.0, 1.4, 0.0), 1.2 * k),
        ],
        8,
        cloth,
    );
    for x in [-1.0, 1.0] {
        block(b, f, [x, 0.1, 0.0], [0.3, 2.6, 2.6], tie);
    }
    line(b, f, [2.0, 1.8, 0.3], [3.6, 2.2, 0.3], 0.5, wood);
    block(b, f, [3.8, 1.6, 0.3], [0.6, 1.4, 0.7], iron);
    line(b, f, [-2.0, 1.2, -0.3], [-3.4, 1.0, -0.3], 0.5, wood);
    line(b, f, [-3.4, 1.0, -0.3], [-4.0, 2.2, -0.3], 0.35, iron);
    strap(b, f, 1.0, 2.6, "thatch_dark");
}

fn toolbox(b: &mut Builder, f: &Frame, body: &str) {
    let (body, iron) = (b.color(body), b.color("rock_dark"));
    block(b, f, [0.0, 0.0, 0.0], [4.2, 2.0, 2.0], body);
    let lid = b.shade(body);
    block(b, f, [0.0, 2.0, 0.0], [4.3, 0.5, 2.1], lid);
    block(b, f, [0.0, 1.6, 1.05], [0.8, 0.7, 0.15], iron);
    strap(b, f, 1.3, 2.5, "rock_dark");
}

/// A pot of food with a cloth tied over it, its four corners up in the hand.
fn dish(b: &mut Builder, f: &Frame, clay: &str, cloth: &str) {
    let (clay, cloth) = (b.color(clay), b.color(cloth));
    let k = f.scale;
    let rim = b.shade(clay);
    b.prism(f.p(0.0, 0.0, 0.0), 1.9 * k, 1.5 * k, 10, clay, rim, 0.0);
    bead(b, f, [0.0, 1.6, 0.0], [2.0, 0.9, 2.0], cloth);
    let fold = b.shade(cloth);
    for side in [-1.0, 1.0] {
        line(
            b,
            f,
            [side * 1.7, 1.6, 0.0],
            [side * 0.3, GRIP - 0.4, 0.0],
            0.55,
            cloth,
        );
    }
    bead(b, f, [0.0, GRIP - 0.2, 0.0], [0.7, 0.55, 0.6], fold);
}

macro_rules! carried {
    ($good:ident, $id:literal, $name:literal) => {
        [
            Model {
                id: concat!("carry_", $id),
                nombre: $name,
                build: |b| draw(b, &Frame::ground(U), Good::$good, 1),
            },
            Model {
                id: concat!("era3_carry_", $id),
                nombre: $name,
                build: |b| draw(b, &Frame::ground(U), Good::$good, 3),
            },
            Model {
                id: concat!("era5_carry_", $id),
                nombre: $name,
                build: |b| draw(b, &Frame::ground(U), Good::$good, 5),
            },
        ]
    };
}

const ROWS: [[Model; 3]; 10] = [
    carried!(FishString, "fish_string", "Sarta de pescado"),
    carried!(FishBasket, "fish_basket", "Cesta de pescado"),
    carried!(Bread, "bread", "Pan"),
    carried!(Sack, "sack", "Saco"),
    carried!(Flour, "flour", "Harina"),
    carried!(Jug, "jug", "Cántaro"),
    carried!(Firewood, "firewood", "Leña"),
    carried!(Books, "books", "Libros"),
    carried!(Tools, "tools", "Herramientas"),
    carried!(Dish, "dish", "Plato tapado"),
];

pub const MODELS: &[Model] = ROWS.as_flattened();

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::forms::{in_look, LOOKS};
    use crate::kit::{bounds, build, find};
    use crate::palette::Palette;

    #[test]
    fn everything_carried_hangs_under_the_hand_in_every_era() {
        let palette = Palette::load().unwrap();
        for good in Good::ALL {
            let mut seen = Vec::new();
            for look in 0..LOOKS {
                let id = in_look(good.model(), look);
                let model = find(id).unwrap_or_else(|| panic!("{id}"));
                let (mesh, missing) = build(model, &palette);
                assert!(missing.is_empty(), "{id}: {missing:?}");
                let (low, high) = bounds(&mesh);
                // It reaches the hand, and none of it is taller than a person's chest.
                assert!(high[1] >= (GRIP - 0.6) * U, "{id}: {}", high[1] / U);
                assert!(high[1] <= (GRIP + 1.4) * U, "{id}: {}", high[1] / U);
                assert!(low[1] >= -0.4 * U, "{id}");
                assert!(high[0] - low[0] <= 9.0 * U, "{id}");
                seen.push(mesh);
            }
            seen.dedup();
            assert_eq!(seen.len(), 3, "{good:?}: by hand, in paper, in a box");
        }
    }

    #[test]
    fn no_two_goods_look_alike() {
        let palette = Palette::load().unwrap();
        for look in [1, 3, 5] {
            let all: Vec<_> = Good::ALL
                .iter()
                .map(|good| build(find(in_look(good.model(), look)).unwrap(), &palette).0)
                .collect();
            for a in 0..all.len() {
                for b in a + 1..all.len() {
                    assert_ne!(all[a], all[b], "{:?} {:?}", Good::ALL[a], Good::ALL[b]);
                }
            }
        }
    }
}
