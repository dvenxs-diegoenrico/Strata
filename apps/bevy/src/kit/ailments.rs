//! What each illness does to a body, and what goes with it: the marks on the skin, the wraps, and
//! the things a sickroom or a town under a disease has about it. The simulation says who is ill
//! and of what (`Campaign::outbreak_case`, `Life::condition`); this only draws it.
use std::f32::consts::TAU;

use strata_sim::campaign::{Campaign, Condition};

use super::buildings::Drum;
use super::disasters::{flame, quarantine};
use super::figures::{sick, Pose};
use super::gestures;
use super::shapes::{ball, tube};
use super::tools::U;
use super::{Builder, Model, Point};
use crate::surface::airy;

type Color = [f32; 4];

/// An illness that can be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ailment {
    /// Flushed, sweating, a wet cloth on the brow. Also the outbreaks that have no name.
    Fever,
    /// Pale and hollow-eyed, doubled over the belly.
    Flux,
    /// Wrapped to the chin, a red nose and a cough.
    Lung,
    /// Red spots on the face and the arms, and the itch of them.
    Pox,
    /// The shivers of the marshes, under a blanket.
    Marsh,
    /// Dark swellings on the neck, dark fingers, and no strength at all.
    Plague,
}

impl Ailment {
    pub const ALL: [Self; 6] = [
        Self::Fever,
        Self::Flux,
        Self::Lung,
        Self::Pox,
        Self::Marsh,
        Self::Plague,
    ];

    /// The illness of an outbreak, by the id of `data/world/diseases.json`.
    pub fn of_disease(id: &str) -> Option<Self> {
        Some(match id {
            "pox" => Self::Pox,
            "flux" => Self::Flux,
            "marsh_fever" => Self::Marsh,
            "plague" => Self::Plague,
            "lung" => Self::Lung,
            _ => return None,
        })
    }

    /// An illness of one's own. A wound is not one: it has its bandages.
    pub fn of_condition(condition: Condition) -> Option<Self> {
        match condition {
            Condition::Fever => Some(Self::Fever),
            Condition::Flux => Some(Self::Flux),
            Condition::Lung => Some(Self::Lung),
            Condition::Pox => Some(Self::Pox),
            Condition::Wound => None,
        }
    }

    /// What a town's outbreak is, if it has one or is warned of one.
    pub fn of_town(campaign: &Campaign, town: usize) -> Self {
        campaign
            .outbreak_disease(town)
            .and_then(|(id, _)| Self::of_disease(id))
            .unwrap_or(Self::Fever)
    }

    /// What a person is ill of today: what goes about the town first, then what is only theirs.
    pub fn of(campaign: &Campaign, person: usize) -> Option<Self> {
        match campaign.outbreak_case(person) {
            Some(case) => Some(
                case.disease
                    .and_then(|(id, _)| Self::of_disease(id))
                    .unwrap_or(Self::Fever),
            ),
            None => campaign
                .life(person)
                .and_then(|life| life.condition)
                .and_then(Self::of_condition),
        }
    }

    /// Whether the blood has left the face.
    pub(super) fn pale(self) -> bool {
        matches!(self, Self::Flux | Self::Marsh | Self::Plague)
    }

    /// The sign of a town that keeps its sick of this apart.
    pub fn quarantine(self) -> &'static str {
        match self {
            Self::Fever => "disaster_quarantine",
            Self::Flux => "disaster_quarantine_flux",
            Self::Lung => "disaster_quarantine_lung",
            Self::Pox => "disaster_quarantine_pox",
            Self::Marsh => "disaster_quarantine_marsh",
            Self::Plague => "disaster_quarantine_plague",
        }
    }
}

/// Paints on a figure in its own units, as `figures::posed` does.
pub(super) struct Pen {
    pub k: f32,
    pub bob: f32,
}

impl Pen {
    pub(super) fn at(&self, [x, y, z]: Point) -> Point {
        let k = self.k;
        [x * k, (y + self.bob) * k, z * k]
    }

    pub(super) fn solid(&self, b: &mut Builder, at: Point, size: Point, color: Color) {
        b.block(
            self.at(at),
            0.0,
            size.map(|v| v * self.k),
            color,
            Some(color),
        );
    }

    pub(super) fn soft(
        &self,
        b: &mut Builder,
        at: Point,
        size: Point,
        cut: f32,
        color: Color,
        top: Color,
    ) {
        let size = size.map(|v| v * self.k);
        b.soft(self.at(at), 0.0, size, cut * self.k, color, top);
    }

    /// A mark on the face: `x` and `y` are its middle.
    pub(super) fn dab(
        &self,
        b: &mut Builder,
        [x, y]: [f32; 2],
        [w, h]: [f32; 2],
        out: f32,
        color: Color,
    ) {
        self.solid(b, [x, y - h / 2.0, 2.1 + out / 2.0], [w, h, out], color);
    }

    pub(super) fn beam(&self, b: &mut Builder, from: Point, to: Point, wide: f32, color: Color) {
        b.beam(self.at(from), self.at(to), wide * self.k, color);
    }
}

/// Where the spots of the pox come out on a face, clear of the eyes.
const SPOTS: [[f32; 2]; 10] = [
    [-1.75, 10.85],
    [-1.15, 10.25],
    [-0.35, 9.95],
    [0.85, 10.05],
    [1.55, 10.55],
    [1.9, 11.35],
    [-1.92, 11.75],
    [0.1, 12.2],
    [-0.4, 11.5],
    [1.1, 10.95],
];

/// What an illness leaves on the head. `skin_shade` is the shade of the skin it is on.
pub(super) fn on_head(b: &mut Builder, pen: &Pen, ailment: Ailment, skin_shade: Color) {
    let (red, blush, sweat, linen) = (
        b.color("cloth_madder"),
        b.color("cloth_madder_light"),
        b.color("water_foam"),
        b.color("bone"),
    );
    let hollow = |b: &mut Builder, color: Color| {
        for side in [-1.0, 1.0] {
            pen.dab(b, [side * 1.05, 11.05], [1.15, 0.35], 0.08, color);
        }
    };
    let beads = |b: &mut Builder| {
        for at in [[-1.75, 11.9], [1.8, 11.6], [1.5, 10.35]] {
            pen.dab(b, at, [0.3, 0.55], 0.2, sweat);
        }
    };
    match ailment {
        Ailment::Fever => {
            for side in [-1.0, 1.0] {
                pen.dab(b, [side * 1.5, 10.75], [1.0, 0.75], 0.07, blush);
            }
            beads(b);
            // A folded cloth on the brow, still dripping.
            pen.solid(b, [0.0, 12.45, 1.85], [3.9, 0.95, 1.15], linen);
            pen.solid(b, [0.0, 12.7, 1.95], [4.0, 0.2, 1.2], sweat);
            pen.dab(b, [-1.45, 12.2], [0.28, 0.5], 0.3, sweat);
        }
        Ailment::Flux => {
            hollow(b, skin_shade);
            beads(b);
        }
        Ailment::Lung => {
            pen.solid(b, [0.0, 10.72, 2.3], [0.7, 0.8, 0.5], red);
            for side in [-1.0, 1.0] {
                pen.dab(b, [side * 1.5, 10.6], [0.8, 0.5], 0.07, blush);
            }
        }
        Ailment::Pox => {
            for at in SPOTS {
                pen.dab(b, at, [0.5, 0.5], 0.16, red);
                pen.dab(b, at, [0.2, 0.2], 0.24, linen);
            }
            for side in [-1.0, 1.0] {
                for (y, z) in [(10.2, 1.2), (11.4, 1.6), (10.5, -0.6)] {
                    pen.solid(b, [side * 2.22, y, z], [0.18, 0.5, 0.5], red);
                }
            }
        }
        Ailment::Marsh => {
            hollow(b, b.color("cloth_ochre_dark"));
            beads(b);
        }
        Ailment::Plague => {
            let (dark, bruise) = (b.color("cloth_berry_dark"), b.color("cloth_berry"));
            hollow(b, bruise);
            for (at, size) in [([-1.6, 10.3], [0.8, 0.6]), ([1.35, 10.75], [0.6, 0.5])] {
                pen.dab(b, at, size, 0.1, bruise);
            }
            // The swellings under the jaw.
            for (x, z, r) in [(-1.95, 1.15, 0.85), (2.0, 0.6, 0.7)] {
                let c = pen.at([x, 9.65, z]);
                ball(b, c, [r * pen.k; 3], 0.0, [bruise, dark, dark]);
            }
        }
    }
}

/// What is wrapped round someone ill who is up: `dye` is the cloth of their home.
pub(super) fn on_body(b: &mut Builder, pen: &Pen, ailment: Ailment, dye: &str, lying: bool) {
    match ailment {
        Ailment::Marsh if !lying => {
            // A blanket over the back and the shoulders, held shut in front.
            let (wool, band) = (b.color("cloth_undyed"), b.color(&format!("cloth_{dye}")));
            let light = b.tint(wool);
            pen.soft(b, [0.0, 8.7, -0.35], [7.7, 1.0, 4.1], 0.4, wool, light);
            pen.solid(b, [0.0, 3.6, -2.2], [7.4, 5.3, 0.7], wool);
            pen.solid(b, [0.0, 4.2, -2.3], [7.5, 0.7, 0.75], band);
            for side in [-1.0, 1.0] {
                pen.solid(b, [side * 3.95, 3.6, -0.3], [0.7, 5.4, 4.2], wool);
                pen.solid(b, [side * 4.0, 4.2, -0.3], [0.75, 0.7, 4.3], band);
                pen.solid(b, [side * 2.9, 3.6, 2.0], [1.7, 5.4, 0.6], light);
            }
        }
        Ailment::Lung => {
            // A scarf twice round the neck, with its end hanging.
            let wool = b.color(&format!("cloth_{dye}"));
            let (light, dark) = (b.tint(wool), b.shade(wool));
            pen.soft(b, [0.0, 8.85, 0.1], [5.0, 0.95, 4.5], 0.4, wool, light);
            pen.soft(b, [0.1, 9.5, 0.1], [4.7, 0.75, 4.6], 0.35, light, light);
            if !lying {
                pen.solid(b, [1.25, 5.9, 1.85], [1.2, 3.1, 0.4], wool);
                pen.solid(b, [1.25, 5.9, 1.9], [1.25, 0.45, 0.4], dark);
            }
        }
        _ => {}
    }
}

/// What an illness leaves on a hand and the arm above it, from the elbow to the wrist.
pub(super) fn on_arm(b: &mut Builder, k: f32, ailment: Ailment, elbow: Point, hand: Point) {
    let along = |t: f32| std::array::from_fn(|n| elbow[n] + (hand[n] - elbow[n]) * t);
    match ailment {
        Ailment::Pox => {
            let red = b.color("cloth_madder");
            for (n, t) in [0.45, 0.72, 0.98].into_iter().enumerate() {
                let mut at: Point = along(t);
                at[0] += 0.25 * k * (n as f32 - 1.0);
                at[1] -= 0.75 * k;
                b.block(at, 0.0, [0.5 * k, 1.45 * k, 1.4 * k], red, Some(red));
            }
        }
        Ailment::Plague => {
            let dark = b.color("cloth_berry_dark");
            let (from, to) = (along(1.02), along(1.75));
            // Only as far as the fingers go, however long the forearm is.
            let far = crate::scenery::normalize(crate::scenery::sub(to, from));
            let tip = std::array::from_fn(|n| hand[n] + far[n] * 1.0 * k);
            let start = std::array::from_fn(|n| hand[n] + far[n] * 0.35 * k);
            b.beam(start, tip, 1.62 * k, dark);
        }
        _ => {}
    }
}

/// Mosquitoes about a point: each goes round its own ring, a whole number of turns a loop.
pub(crate) fn gnats(b: &mut Builder, at: Point, spread: f32) {
    let (body, wing) = (b.color("soft_black"), airy(b.color("water_foam")));
    for k in 0..9 {
        let own = k as f32 / 9.0;
        let turns = [1.0, -1.0, 2.0][k % 3];
        let a = TAU * (own * 2.0 + turns * b.phase());
        let r = spread * (0.35 + 0.65 * ((k * 5 % 9) as f32 / 8.0));
        let p = [
            at[0] + r * a.cos(),
            at[1] + spread * (0.5 * own + 0.14 * b.wave(own * 3.0)),
            at[2] + 0.75 * r * a.sin(),
        ];
        b.block(p, a, [0.0017, 0.0015, 0.0032], body, None);
        let up = [p[0], p[1] + 0.0014, p[2]];
        b.block(up, a, [0.0052, 0.0006, 0.0016], wing, None);
    }
}

/// Still water among reeds, and what it breeds.
pub(crate) fn pool(b: &mut Builder) {
    let (mud, water, shine) = (
        b.color("soil_dark"),
        b.color("water_deep"),
        b.color("water_mid"),
    );
    // An uneven rim, so it is a puddle of the land and not a plate.
    let rim = |r: f32, y: f32| -> Vec<Point> {
        (0..14)
            .map(|n| {
                let a = n as f32 * TAU / 14.0;
                let r = r * (1.0 + 0.13 * (a * 3.0).sin() + 0.07 * (a * 5.0).cos());
                [1.35 * r * a.cos(), y, r * a.sin()]
            })
            .collect()
    };
    let below = [0.0, -1.0, 0.0];
    b.face(&rim(0.047, 0.0016), mud, below);
    b.face(&rim(0.041, 0.0026), water, below);
    let glint = [
        [-0.026, 0.0032, 0.004],
        [0.012, 0.0032, 0.009],
        [0.016, 0.0032, 0.006],
        [-0.022, 0.0032, 0.0005],
    ];
    b.face(&glint, shine, below);
    let (reed, head) = (b.color("cloth_moss_dark"), b.color("wood_dark"));
    for (n, (x, z)) in [
        (-0.056, -0.012),
        (-0.049, -0.024),
        (-0.04, -0.031),
        (0.052, -0.02),
        (0.058, -0.008),
        (0.044, -0.03),
    ]
    .into_iter()
    .enumerate()
    {
        let tall = 0.05 + 0.007 * ((n * 2) % 5) as f32;
        let lean = 0.004 * b.wave(n as f32 * 0.17) + if x < 0.0 { -0.004 } else { 0.004 };
        b.beam([x, 0.0, z], [x + lean, tall, z], 0.0022, reed);
        if n % 2 == 0 {
            b.beam(
                [x + lean * 0.8, tall * 0.8, z],
                [x + lean, tall, z],
                0.005,
                head,
            );
        }
    }
    gnats(b, [0.0, 0.026, 0.0], 0.042);
}

/// A rat, its nose to the front: it noses about, and its tail goes from side to side.
fn rat(b: &mut Builder, at: Point, yaw: f32, beat: f32) {
    let mut own = b.child();
    let (fur, light, dark, pink) = (
        b.color("warm_charcoal"),
        b.color("rock_dark"),
        b.color("soft_black"),
        b.color("cloth_madder_light"),
    );
    let nose = 0.0016 * b.wave(beat);
    ball(
        &mut own,
        [0.0, 0.0062, -0.002],
        [0.0062, 0.0062, 0.0105],
        0.0,
        [light, fur, dark],
    );
    ball(
        &mut own,
        [nose, 0.0064 + nose.abs(), 0.0105],
        [0.0038, 0.0038, 0.0056],
        0.0,
        [light, fur, dark],
    );
    own.block([nose, 0.0058, 0.0163], 0.0, [0.0016; 3], pink, None);
    for side in [-1.0, 1.0] {
        let ear = [side * 0.0032 + nose, 0.0092, 0.0082];
        own.block(ear, 0.0, [0.0026, 0.003, 0.001], pink, None);
        let foot = [side * 0.004, 0.0, 0.004];
        own.block(foot, 0.0, [0.002, 0.0022, 0.004], pink, None);
    }
    let whip = 0.007 * b.wave(beat + 0.3);
    let tail: Vec<(Point, f32)> = (0..5)
        .map(|n| {
            let t = n as f32 / 4.0;
            let x = whip * (t * 3.0).sin();
            ([x, 0.0036, -0.011 - 0.017 * t], 0.0014 - 0.0009 * t)
        })
        .collect();
    tube(&mut own, &tail, 5, pink);
    super::place(&mut b.mesh, &own.mesh, at, yaw);
}

/// Grain left open and the rats at it.
pub(crate) fn rats(b: &mut Builder) {
    let (sack, light, knot, grain) = (
        b.color("thatch_mid"),
        b.color("sand_light"),
        b.color("thatch_dark"),
        b.color("pale_gold"),
    );
    for (x, z, tall, yaw) in [(-0.028, -0.014, 0.032, 0.2), (0.012, -0.024, 0.036, -0.15)] {
        b.soft([x, 0.0, z], yaw, [0.03, tall, 0.024], 0.005, sack, light);
        b.soft([x, tall, z], yaw, [0.011, 0.006, 0.01], 0.002, knot, light);
    }
    // One on its side, with its grain on the ground.
    b.soft(
        [0.047, 0.0, -0.006],
        0.5,
        [0.04, 0.02, 0.026],
        0.006,
        sack,
        light,
    );
    Drum::new([0.032, 0.0, 0.02], [0.017, 0.002], 0.0075, 14).draw(b, grain, Some(grain));
    rat(b, [0.013, 0.0, 0.036], 1.2, 0.0);
    rat(b, [0.055, 0.0, 0.034], -1.9, 0.4);
    rat(b, [-0.026, 0.0315, -0.012], 0.4, 0.7);
}

/// An iron bowl of live coals on three feet.
pub(crate) fn brazier(b: &mut Builder) {
    let (iron, rim, coal, hot) = (
        b.color("rock_dark"),
        b.color("rock_mid"),
        b.color("soft_black"),
        b.color("lava_hot"),
    );
    for n in 0..3 {
        let a = n as f32 * TAU / 3.0 + 0.5;
        let (x, z) = (a.cos(), a.sin());
        b.beam(
            [0.021 * x, 0.0, 0.021 * z],
            [0.013 * x, 0.02, 0.013 * z],
            0.003,
            iron,
        );
    }
    Drum::new([0.0, 0.015, 0.0], [0.011, 0.021], 0.011, 18).draw(b, iron, None);
    Drum::new([0.0, 0.026, 0.0], [0.022, 0.022], 0.0022, 18).draw(b, rim, Some(coal));
    for n in 0..7 {
        let a = n as f32 * TAU / 6.0;
        let r = if n == 6 { 0.0 } else { 0.0125 };
        let glow = 0.0008 * b.wave(n as f32 * 0.29);
        b.prism(
            [r * a.cos(), 0.0275, r * a.sin()],
            0.0044,
            0.004 + glow,
            6,
            if n % 3 == 1 { coal } else { hot },
            hot,
            a,
        );
    }
    flame(b, [0.003, 0.0305, 0.0], 0.24, 0.1);
    flame(b, [-0.007, 0.0305, 0.004], 0.17, 0.6);
}

/// A basin of water with a cloth over its rim.
pub(crate) fn basin(b: &mut Builder, metal: Color) {
    let (water, linen, fold) = (
        b.color("water_shallow"),
        b.color("bone"),
        b.color("plaster_shadow"),
    );
    let light = b.tint(metal);
    Drum::new([0.0; 3], [0.0085, 0.0075], 0.0025, 18).draw(b, metal, Some(metal));
    Drum::new([0.0, 0.0025, 0.0], [0.0095, 0.0165], 0.0075, 20).draw(b, metal, Some(water));
    Drum::new([0.0, 0.0092, 0.0], [0.0172, 0.0172], 0.001, 20).draw(b, light, None);
    b.soft(
        [0.0145, 0.0095, 0.002],
        0.15,
        [0.009, 0.002, 0.013],
        0.0006,
        linen,
        linen,
    );
    b.block(
        [0.0188, 0.0015, 0.002],
        0.15,
        [0.0016, 0.009, 0.0125],
        linen,
        Some(fold),
    );
}

/// A pail and a jug: whoever has the flux needs both.
pub(crate) fn pail(b: &mut Builder, wood: Color, metal: Color) {
    let (clay, water) = (b.color("terracotta"), b.color("water_shallow"));
    Drum::new([0.0; 3], [0.0095, 0.0125], 0.018, 16).draw(b, wood, Some(b.color("soft_black")));
    for y in [0.003, 0.0125] {
        let r = 0.0098 + 0.003 * y / 0.018;
        Drum::new([0.0, y, 0.0], [r, r + 0.0003], 0.002, 16).draw(b, metal, Some(metal));
    }
    let handle: Vec<(Point, f32)> = (0..=8)
        .map(|n| {
            let a = std::f32::consts::PI * n as f32 / 8.0;
            ([0.0122 * a.cos(), 0.017 + 0.011 * a.sin(), 0.0], 0.0009)
        })
        .collect();
    tube(b, &handle, 6, metal);
    let at = [0.026, 0.0, 0.008];
    Drum::new(at, [0.0055, 0.0085], 0.007, 14).draw(b, clay, None);
    Drum::new([at[0], 0.007, at[2]], [0.0085, 0.0045], 0.007, 14).draw(b, clay, None);
    Drum::new([at[0], 0.014, at[2]], [0.0045, 0.0058], 0.004, 14).draw(b, clay, Some(water));
}

/// Jars of salve, a spoon and a roll of linen on a tray.
pub(crate) fn salves(b: &mut Builder, wood: Color) {
    let (linen, clay, green, red) = (
        b.color("bone"),
        b.color("terracotta"),
        b.color("cloth_moss"),
        b.color("cloth_madder"),
    );
    b.soft(
        [0.0; 3],
        0.0,
        [0.044, 0.0024, 0.026],
        0.0008,
        wood,
        b.tint(wood),
    );
    for (x, z, tall, lid) in [
        (-0.0135, -0.004, 0.012, green),
        (-0.001, -0.005, 0.0095, red),
        (0.0105, -0.0045, 0.011, linen),
    ] {
        Drum::new([x, 0.0024, z], [0.0044, 0.0048], tall, 14).draw(b, clay, Some(clay));
        Drum::new([x, 0.0024 + tall, z], [0.0051, 0.0046], 0.0022, 14).draw(b, lid, Some(lid));
    }
    super::buildings::cylinder(
        b,
        [-0.014, 0.0055, 0.0075],
        [0.0, 0.0055, 0.0075],
        0.0032,
        12,
        linen,
        Some(b.color("plaster_shadow")),
    );
}

/// Dirty water round a tipped pail.
pub(crate) fn foul(b: &mut Builder) {
    let (murk, edge, wood, metal) = (
        b.color("cloth_ochre_dark"),
        b.color("soil_mid"),
        b.color("wood_mid"),
        b.color("rock_dark"),
    );
    let blot = |r: f32, y: f32| -> Vec<Point> {
        (0..12)
            .map(|n| {
                let a = n as f32 * TAU / 12.0;
                let r = r * (1.0 + 0.2 * (a * 2.0 + 0.6).sin() + 0.08 * (a * 5.0).cos());
                [1.25 * r * a.cos(), y, r * a.sin()]
            })
            .collect()
    };
    let below = [0.0, -1.0, 0.0];
    b.face(&blot(0.036, 0.0014), edge, below);
    b.face(&blot(0.031, 0.0022), murk, below);
    super::buildings::cylinder(
        b,
        [-0.046, 0.0115, -0.012],
        [-0.024, 0.0115, -0.006],
        0.0112,
        16,
        wood,
        Some(b.color("soft_black")),
    );
    super::buildings::cylinder(
        b,
        [-0.029, 0.0115, -0.0074],
        [-0.0265, 0.0115, -0.0067],
        0.0119,
        16,
        metal,
        Some(metal),
    );
    let (fly, shine) = (b.color("soft_black"), b.color("water_mid"));
    for n in 0..5 {
        let a = TAU * (n as f32 / 5.0 + b.phase());
        let p = [
            0.02 * a.cos(),
            0.014 + 0.004 * b.wave(n as f32 * 0.3),
            0.014 * a.sin(),
        ];
        b.block(p, a, [0.0018, 0.0015, 0.0024], fly, Some(shine));
    }
}

/// The sick-tent of a town, under the flag of a disease and with what it comes from beside it.
fn tent(b: &mut Builder, ailment: Ailment) {
    let flag = match ailment {
        Ailment::Fever => "berry",
        Ailment::Flux => "cloth_ochre",
        Ailment::Lung => "cloth_indigo",
        Ailment::Pox => "cloth_madder",
        Ailment::Marsh => "cloth_moss",
        Ailment::Plague => "cloth_charcoal",
    };
    quarantine(b, flag);
    let mut by = b.child();
    let at = [-0.155, 0.0, 0.05];
    match ailment {
        Ailment::Fever => basin(&mut by, b.color("rock_mid")),
        Ailment::Flux => foul(&mut by),
        Ailment::Lung => brazier(&mut by),
        Ailment::Pox => pyre_of_cloth(&mut by),
        Ailment::Marsh => pool(&mut by),
        Ailment::Plague => rats(&mut by),
    }
    super::place(&mut b.mesh, &by.mesh, at, 0.0);
}

/// The clothes and the straw of the sick on a low fire.
fn pyre_of_cloth(b: &mut Builder) {
    let (log, linen, red, straw) = (
        b.color("wood_dark"),
        b.color("plaster_shadow"),
        b.color("cloth_madder_dark"),
        b.color("thatch_mid"),
    );
    for n in 0..4 {
        let a = n as f32 * TAU / 8.0 + 0.2;
        let (x, z) = (0.03 * a.cos(), 0.03 * a.sin());
        b.beam([-x, 0.0052, -z], [x, 0.0052, z], 0.0085, log);
    }
    b.soft(
        [0.0, 0.0095, 0.0],
        0.4,
        [0.036, 0.007, 0.028],
        0.002,
        straw,
        straw,
    );
    b.soft(
        [-0.006, 0.0165, 0.002],
        -0.3,
        [0.024, 0.006, 0.018],
        0.002,
        linen,
        linen,
    );
    b.soft(
        [0.009, 0.0165, -0.004],
        0.7,
        [0.018, 0.005, 0.014],
        0.002,
        red,
        red,
    );
    for (x, z, size, beat) in [
        (-0.014, 0.006, 0.42, 0.0),
        (0.012, 0.004, 0.5, 0.35),
        (0.0, -0.01, 0.38, 0.7),
    ] {
        flame(b, [x, 0.019, z], size, beat);
    }
}

/// Someone of the catalog with an illness, sitting as it leaves them.
fn patient(b: &mut Builder, ailment: Ailment) {
    let pose = gestures::ill_with(b.step.unwrap_or(0), Some(ailment));
    sick(b, ailment, pose);
}

/// The same on their back, as they lie in bed.
fn lying(b: &mut Builder, ailment: Ailment) {
    let pose: Pose = gestures::in_bed(b.step.unwrap_or(0), Some(ailment));
    sick(b, ailment, pose);
}

pub const MODELS: &[Model] = &[
    Model {
        id: "ill_fever",
        nombre: "Fiebre",
        build: |b| patient(b, Ailment::Fever),
    },
    Model {
        id: "ill_flux",
        nombre: "Disentería",
        build: |b| patient(b, Ailment::Flux),
    },
    Model {
        id: "ill_lung",
        nombre: "Pulmonía",
        build: |b| patient(b, Ailment::Lung),
    },
    Model {
        id: "ill_pox",
        nombre: "Viruela",
        build: |b| patient(b, Ailment::Pox),
    },
    Model {
        id: "ill_marsh",
        nombre: "Tercianas",
        build: |b| patient(b, Ailment::Marsh),
    },
    Model {
        id: "ill_plague",
        nombre: "Peste",
        build: |b| patient(b, Ailment::Plague),
    },
    Model {
        id: "ill_abed",
        nombre: "Pulmonía, en cama",
        build: |b| lying(b, Ailment::Lung),
    },
    Model {
        id: "disaster_quarantine_flux",
        nombre: "Cuarentena: disentería",
        build: |b| tent(b, Ailment::Flux),
    },
    Model {
        id: "disaster_quarantine_lung",
        nombre: "Cuarentena: pulmonía",
        build: |b| tent(b, Ailment::Lung),
    },
    Model {
        id: "disaster_quarantine_pox",
        nombre: "Cuarentena: viruela",
        build: |b| tent(b, Ailment::Pox),
    },
    Model {
        id: "disaster_quarantine_marsh",
        nombre: "Cuarentena: tercianas",
        build: |b| tent(b, Ailment::Marsh),
    },
    Model {
        id: "disaster_quarantine_plague",
        nombre: "Cuarentena: peste",
        build: |b| tent(b, Ailment::Plague),
    },
    Model {
        id: "ill_pool",
        nombre: "Agua estancada",
        build: pool,
    },
    Model {
        id: "ill_rats",
        nombre: "Ratas en el grano",
        build: rats,
    },
    Model {
        id: "ill_brazier",
        nombre: "Brasero",
        build: brazier,
    },
    Model {
        id: "ill_foul",
        nombre: "Agua sucia",
        build: foul,
    },
    Model {
        id: "ill_care",
        nombre: "Palangana, cubo y ungüentos",
        build: |b| {
            let (metal, wood) = (b.color("rock_mid"), b.color("wood_mid"));
            for (n, x) in [-0.045, 0.0, 0.05].into_iter().enumerate() {
                let mut by = b.child();
                match n {
                    0 => basin(&mut by, metal),
                    1 => pail(&mut by, wood, b.color("rock_dark")),
                    _ => salves(&mut by, wood),
                }
                super::place(&mut b.mesh, &by.mesh, [x, 0.0, 0.0], 0.0);
            }
        },
    },
];

/// The size of a figure's units, for whoever paints on one.
pub(super) fn pen(size: f32, bob: f32) -> Pen {
    Pen { k: U * size, bob }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;

    #[test]
    fn every_disease_of_the_data_and_every_condition_has_its_own_look() {
        let mut seen = std::collections::BTreeSet::new();
        for id in strata_sim::campaign::disease_ids() {
            let ailment = Ailment::of_disease(id).unwrap_or_else(|| panic!("{id} has no look"));
            assert!(seen.insert(ailment), "{id} looks like another");
            assert!(super::super::find(ailment.quarantine()).is_some(), "{id}");
        }
        let looks = Ailment::ALL.map(|ailment| {
            let palette = Palette::load().unwrap();
            let mut b = Builder::new(&palette);
            sick(&mut b, ailment, Pose::REST);
            assert!(b.missing.borrow().is_empty(), "{:?}", b.missing);
            b.mesh
        });
        for a in 0..looks.len() {
            for b in a + 1..looks.len() {
                assert_ne!(looks[a], looks[b], "{:?}", Ailment::ALL[a]);
            }
        }
    }

    #[test]
    fn who_is_sick_in_an_outbreak_is_seen_sick_and_of_that_disease() {
        let mut sim = crate::sim::Sim::new(42);
        let mut seen = 0;
        for _ in 0..336 * 12 {
            sim.skip_days(1);
            let world = sim.world();
            let campaign = world.campaign().unwrap();
            for town in 0..world.town_count() {
                for id in campaign.epidemic_cases(town) {
                    if world.person(id).died.is_some() {
                        continue;
                    }
                    let kit = crate::people::Kit::of(world, id);
                    assert_eq!(kit.ill, Some(Ailment::of_town(campaign, town)));
                    seen += 1;
                }
            }
            if seen > 60 {
                break;
            }
        }
        assert!(seen > 0, "no outbreak in twelve years");
    }
}
