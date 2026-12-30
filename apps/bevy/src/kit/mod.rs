//! The model kit: small 3D models of what lives on the island (people, nature, buildings, tools
//! and objects), built in code from flat faces painted with the official palette, like the houses
//! and trees of `scenery`. The toon material gives them their light bands and their ink.
//!
//! Every model is a pure function that draws itself at the origin, standing on the ground (y = 0)
//! and facing +z, at the scale of the game: one unit is one hex across, a person is 0.075 tall and
//! a house is about 0.24 wide. `sheet` lays a whole group out on a plate for the catalog renders
//! (`--captura x.png --catalogo <grupo>`), each model enlarged to the same size so tools and
//! houses can be compared side by side.
pub mod ailments;
pub mod animals;
pub mod automation;
pub mod books;
pub mod buildings;
pub(crate) mod callings;
pub mod carry;
pub mod clocks;
pub mod disasters;
pub mod eras;
pub mod figures;
pub mod forms;
pub mod forsaken;
pub mod gear;
pub mod gestures;
pub mod journey;
pub mod labors;
pub mod later;
pub mod levies;
pub mod motion;
pub mod nature;
pub mod network;
pub mod origins;
pub mod props;
pub mod scorched;
pub mod shapes;
pub(crate) mod shops;
pub mod stages;
pub mod stalls;
pub mod terrain;
pub mod tools;
pub mod wild;
pub mod works;

use crate::palette::Palette;
use crate::relief::ReliefMesh;
pub(crate) use crate::scenery::{Builder, Point};
use crate::surface::{leafy, Finish};

/// One model of the kit.
pub struct Model {
    /// Stable id, in the naming of the art pipeline where one exists (`building_mill`).
    pub id: &'static str,
    /// What it is, in Spanish, for the catalog legend.
    pub nombre: &'static str,
    pub(crate) build: fn(&mut Builder),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Figures,
    Nature,
    Buildings,
    Tools,
    Props,
    Disasters,
    Terrain,
    Poses,
    Animals,
    Ages,
    Wild,
    Works,
    Eras,
    Later,
    Origins,
    Network,
    Automation,
    Outfits,
    Stages,
    Scorched,
    Levies,
    Journeys,
    /// The town's oven and its brewery in every era.
    Shops,
    /// The sick of each illness, the sign of each outbreak and what goes with them.
    Ailments,
    /// Who lives off the land and who holds a post, in every era.
    Callings,
    /// What they carry.
    Gear,
    /// The town's library in every era.
    Libraries,
    /// Market stalls in every era and state.
    Stalls,
    /// What people carry in their hands.
    Carried,
    Clocks,
}

impl Group {
    pub const ALL: [Group; 30] = [
        Group::Figures,
        Group::Nature,
        Group::Buildings,
        Group::Tools,
        Group::Props,
        Group::Disasters,
        Group::Terrain,
        Group::Poses,
        Group::Animals,
        Group::Ages,
        Group::Wild,
        Group::Works,
        Group::Eras,
        Group::Later,
        Group::Origins,
        Group::Network,
        Group::Automation,
        Group::Outfits,
        Group::Stages,
        Group::Scorched,
        Group::Levies,
        Group::Journeys,
        Group::Shops,
        Group::Ailments,
        Group::Callings,
        Group::Gear,
        Group::Libraries,
        Group::Stalls,
        Group::Carried,
        Group::Clocks,
    ];

    /// The name used on the command line and in file names.
    pub fn key(self) -> &'static str {
        match self {
            Group::Figures => "personajes",
            Group::Nature => "naturaleza",
            Group::Buildings => "edificios",
            Group::Tools => "herramientas",
            Group::Props => "objetos",
            Group::Disasters => "desastres",
            Group::Terrain => "terrenos",
            Group::Poses => "poses",
            Group::Animals => "animales",
            Group::Ages => "edades",
            Group::Wild => "parajes",
            Group::Works => "tecnicas",
            Group::Eras => "eras",
            Group::Later => "enseres",
            Group::Origins => "origenes",
            Group::Network => "internet",
            Group::Automation => "automatizacion",
            Group::Outfits => "atuendos",
            Group::Stages => "procesos",
            Group::Scorched => "quemados",
            Group::Levies => "levas",
            Group::Journeys => "mudanzas",
            Group::Shops => "hornos",
            Group::Ailments => "enfermedades",
            Group::Callings => "oficios",
            Group::Gear => "utiles",
            Group::Libraries => "bibliotecas",
            Group::Stalls => "puestos",
            Group::Carried => "cargas",
            Group::Clocks => "relojes",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|group| group.key() == key)
    }

    pub fn models(self) -> &'static [Model] {
        match self {
            Group::Figures => figures::MODELS,
            Group::Nature => nature::MODELS,
            Group::Buildings => buildings::MODELS,
            Group::Tools => tools::MODELS,
            Group::Props => props::MODELS,
            Group::Disasters => disasters::MODELS,
            Group::Terrain => terrain::MODELS,
            Group::Poses => figures::POSES,
            Group::Animals => animals::MODELS,
            Group::Ages => figures::AGES,
            Group::Wild => wild::MODELS,
            Group::Works => works::MODELS,
            Group::Eras => eras::MODELS,
            Group::Later => later::MODELS,
            Group::Origins => origins::MODELS,
            Group::Network => network::MODELS,
            Group::Automation => automation::MODELS,
            Group::Outfits => figures::OUTFITS,
            Group::Stages => stages::MODELS,
            Group::Scorched => scorched::MODELS,
            Group::Levies => levies::MODELS,
            Group::Journeys => journey::MODELS,
            Group::Shops => shops::MODELS,
            Group::Ailments => ailments::MODELS,
            Group::Callings => callings::MODELS,
            Group::Gear => gear::MODELS,
            Group::Libraries => books::MODELS,
            Group::Stalls => stalls::MODELS,
            Group::Carried => carry::MODELS,
            Group::Clocks => clocks::MODELS,
        }
    }
}

/// A model's mesh at the origin, and the color names it asked for that the palette lacks.
pub fn build(model: &Model, palette: &Palette) -> (ReliefMesh, Vec<String>) {
    let mut b = Builder::new(palette);
    (model.build)(&mut b);
    let missing = b.missing.take();
    (b.mesh, missing)
}

/// The scale of the world: a person of the kit is 16 figure units, 0.075 world units, and stands
/// for 1.7 m. Everything else is sized against that, so a door admits a person and a tool fits a hand.
pub const PERSON: f32 = 0.075;
pub const METRES_PER_UNIT: f32 = 1.7 / PERSON;

/// Height of a model in metres.
pub fn metres(mesh: &ReliefMesh) -> f32 {
    let (low, high) = bounds(mesh);
    (high[1] - low[1]) * METRES_PER_UNIT
}

impl Group {
    /// The least and the most a model of this group may stand tall, in metres. The proportions
    /// of the world are kept by test: a child is not an adult, no tool is taller than a pike, and
    /// no building is lower than its door or higher than a lighthouse, but for the wind turbine.
    pub fn heights(self) -> (f32, f32) {
        match self {
            Group::Figures => (1.0, 2.6),
            Group::Tools => (0.2, 2.1),
            Group::Props => (0.2, 9.0),
            Group::Nature => (0.15, 16.0),
            Group::Buildings => (2.2, 16.0),
            // A plume of smoke is the tallest thing a disaster raises.
            Group::Disasters => (0.5, 14.0),
            // A tile is one hex of ground: from open water to a peak.
            Group::Terrain => (1.0, 16.0),
            // A sleeper lies as low as their head is thick; arms thrown up reach over it.
            Group::Poses => (0.4, 2.6),
            // From a cat to a sheep: nothing a village keeps stands as tall as a person.
            Group::Animals => (0.25, 1.3),
            // From a toddler to a grown person.
            Group::Ages => (0.6, 2.0),
            // From lily pads on the water to a crag.
            Group::Wild => (0.1, 8.0),
            // From a greenhouse to a broadcasting mast.
            Group::Works => (2.2, 16.0),
            // The wind turbine is the one thing that stands over a lighthouse.
            Group::Eras => (2.0, 23.0),
            // From a dustbin to a house in a flood.
            Group::Later => (0.8, 9.0),
            // From the trodden earth of a yard to a tower of modules.
            Group::Origins | Group::Network | Group::Automation => (0.05, 16.0),
            Group::Outfits => (1.4, 2.2),
            // What a fire leaves of a hut is about as tall as a person.
            Group::Scorched => (0.8, 16.0),
            // With a spear or a bayonet upright over the head.
            Group::Levies => (1.4, 3.2),
            // A loaded cart comes up to the chest of whoever pulls it.
            Group::Journeys => (0.8, 2.6),
            Group::Stages | Group::Shops => (0.3, 16.0),
            // From a basin on the floor to the flag of a sick-tent.
            Group::Ailments => (0.3, 5.0),
            // A plume or a banner over the head.
            Group::Callings => (1.4, 2.6),
            Group::Gear => (0.2, 2.1),
            // From a hut of tablets to a house of brick with its pediment.
            Group::Libraries => (2.2, 16.0),
            // A counter under its awning, a little over a person.
            Group::Stalls => (0.5, 4.0),
            // From a sack of flour to a slate of books: all of it goes in one hand.
            Group::Carried => (0.25, 1.0),
            // From a stake in the ground to a bell under its roof.
            Group::Clocks => (0.8, 6.0),
        }
    }
}

/// Tones of one material, light to dark, as the palette has them. A model takes its main color
/// by name and gets the trim around it from here: the shadow under an eave, the lit edge of a
/// blade, the darker sole of a shoe. A repainted model keeps its trim in the same material.
pub const RAMPS: &[&[&str]] = &[
    &["bone", "plaster_shadow"],
    &["parchment", "aged_paper", "dust"],
    &[
        "roof_light",
        "terracotta",
        "roof_dark",
        "warm_charcoal",
        "soft_black",
    ],
    &["thatch_mid", "thatch_dark"],
    &["wood_light", "wood_mid", "wood_dark"],
    &["rock_light", "rock_mid", "rock_dark"],
    &["sand_light", "sand_mid", "sand_dark"],
    &["soil_light", "soil_mid", "soil_dark"],
    &["grass_hi", "grass_light", "grass_mid", "grass_dark"],
    &["leaf_light", "leaf_mid", "leaf_dark"],
    &["water_foam", "water_shallow", "water_mid", "water_deep"],
    &["ash_mid", "ash_dark"],
    &["pale_gold", "brass"],
    &["lava_hot", "lava_dark"],
    &["hair_white", "hair_gray"],
    &["hair_blond", "hair_auburn", "hair_brown", "hair_black"],
];

fn tone(name: &str, step: isize) -> Option<&'static str> {
    for ramp in RAMPS {
        if let Some(at) = ramp.iter().position(|tone| *tone == name) {
            let next = (at as isize + step).clamp(0, ramp.len() as isize - 1) as usize;
            return Some(ramp[next]);
        }
    }
    None
}

/// The next darker tone of a palette color, or the color itself when it has none. Cloth and skin
/// keep their own three tones in their names (`cloth_indigo_light`, `cloth_indigo`,
/// `cloth_indigo_dark`; `skin_a_light`, `skin_a`, `skin_a_shade`).
pub fn darker(name: &str) -> String {
    if let Some(tone) = tone(name, 1) {
        return tone.to_string();
    }
    if let Some(base) = name.strip_suffix("_light") {
        if name.starts_with("cloth_") || name.starts_with("skin_") {
            return base.to_string();
        }
    }
    if name.starts_with("cloth_") && !name.ends_with("_dark") {
        return format!("{name}_dark");
    }
    if name.starts_with("skin_") && !name.ends_with("_shade") {
        return format!("{name}_shade");
    }
    name.to_string()
}

/// The next lighter tone of a palette color, or the color itself when it has none.
pub fn lighter(name: &str) -> String {
    if let Some(tone) = tone(name, -1) {
        return tone.to_string();
    }
    if name.starts_with("cloth_") || name.starts_with("skin_") {
        if let Some(base) = name.strip_suffix("_dark").or(name.strip_suffix("_shade")) {
            return base.to_string();
        }
        if !name.ends_with("_light") {
            return format!("{name}_light");
        }
    }
    name.to_string()
}

/// The model with this id, whatever its group.
pub fn find(id: &str) -> Option<&'static Model> {
    Group::ALL
        .iter()
        .flat_map(|group| group.models())
        .find(|model| model.id == id)
}

/// Draws another model of the kit inside the one being built, at `at`, turned and at `scale`:
/// a real pine on a forest tile, a real boat on the sea. An id that is not in the kit is
/// reported like a color that is not in the palette.
pub(crate) fn set(b: &mut Builder, id: &str, at: Point, yaw: f32, scale: f32) {
    let Some(model) = find(id) else {
        b.missing.borrow_mut().push(id.to_string());
        return;
    };
    let mut part = b.child();
    (model.build)(&mut part);
    b.missing.borrow_mut().extend(part.missing.take());
    place_scaled(&mut b.mesh, &part.mesh, at, yaw, scale);
}

/// Adds `part` to `into`, turned by `yaw` around the vertical axis and set down at `at`.
pub fn place(into: &mut ReliefMesh, part: &ReliefMesh, at: Point, yaw: f32) {
    place_scaled(into, part, at, yaw, 1.0);
}

/// `place`, with the model grown or shrunk by `scale` about its foot: a young tree, a big house.
pub fn place_scaled(into: &mut ReliefMesh, part: &ReliefMesh, at: Point, yaw: f32, scale: f32) {
    let (s, c) = yaw.sin_cos();
    let turn = |p: &Point| -> Point { [p[0] * c - p[2] * s, p[1], p[0] * s + p[2] * c] };
    let base = into.positions.len() as u32;
    into.positions.extend(part.positions.iter().map(|p| {
        let p = turn(p);
        [
            p[0] * scale + at[0],
            p[1] * scale + at[1],
            p[2] * scale + at[2],
        ]
    }));
    into.normals.extend(part.normals.iter().map(turn));
    into.colors.extend(&part.colors);
    into.indices.extend(part.indices.iter().map(|i| i + base));
}

/// Moves a mesh sideways so its footprint is centred on the origin. A model drawn off centre (a
/// ruin with its rubble to one side, a leaning palm) then takes up the middle of its spot.
pub fn centre(mesh: &mut ReliefMesh) {
    if mesh.positions.is_empty() {
        return;
    }
    let (low, high) = bounds(mesh);
    let (cx, cz) = ((low[0] + high[0]) / 2.0, (low[2] + high[2]) / 2.0);
    for p in &mut mesh.positions {
        p[0] -= cx;
        p[2] -= cz;
    }
}

/// Repaints a mesh: every face of a `from` color takes its `to` color. Both are palette names,
/// so a repainted model is still painted from the palette.
pub fn repaint(mesh: &mut ReliefMesh, palette: &Palette, pairs: &[(&str, &str)]) {
    let swaps: Vec<([f32; 4], [f32; 4])> = pairs
        .iter()
        .filter_map(|(from, to)| {
            let turned = palette.get(to)?.linear();
            let leaf = Finish::of(from) == Finish::Leaf && Finish::of(to) != Finish::Wood;
            let to = if leaf { leafy(turned) } else { turned };
            Some((palette.get(from)?.linear(), to))
        })
        .collect();
    for color in &mut mesh.colors {
        if let Some((_, to)) = swaps.iter().find(|(from, _)| from == color) {
            *color = *to;
        }
    }
}

/// Lowest and highest corner of a mesh.
pub fn bounds(mesh: &ReliefMesh) -> (Point, Point) {
    let mut low = [f32::MAX; 3];
    let mut high = [f32::MIN; 3];
    for p in &mesh.positions {
        for axis in 0..3 {
            low[axis] = low[axis].min(p[axis]);
            high[axis] = high[axis].max(p[axis]);
        }
    }
    (low, high)
}

/// Where a tool or a part is drawn: an origin, a size and a lean. Tools are written once,
/// upright with the handle along +y, and a frame puts them on the ground for the catalog or in a
/// figure's hand, leaning forward.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    pub origin: Point,
    pub scale: f32,
    /// Lean toward +z, radians (0 upright).
    pub lean: f32,
    /// Turn around the vertical axis, radians.
    pub yaw: f32,
}

impl Frame {
    pub fn ground(scale: f32) -> Self {
        Self {
            origin: [0.0; 3],
            scale,
            lean: 0.0,
            yaw: 0.0,
        }
    }

    pub fn at(origin: Point, scale: f32, lean: f32, yaw: f32) -> Self {
        Self {
            origin,
            scale,
            lean,
            yaw,
        }
    }

    /// A point of the part, in its own units, as a point of the world.
    pub fn p(&self, x: f32, y: f32, z: f32) -> Point {
        let (ls, lc) = self.lean.sin_cos();
        let (y, z) = (y * lc - z * ls, y * ls + z * lc);
        let (ys, yc) = self.yaw.sin_cos();
        let (x, z) = (x * yc - z * ys, x * ys + z * yc);
        [
            self.origin[0] + x * self.scale,
            self.origin[1] + y * self.scale,
            self.origin[2] + z * self.scale,
        ]
    }
}

/// A flat convex outline in the frame's x-y plane, given thickness from `z0` to `z1`: blades,
/// axe heads, signs.
pub(crate) fn extrude(
    b: &mut Builder,
    frame: &Frame,
    outline: &[(f32, f32)],
    z0: f32,
    z1: f32,
    color: [f32; 4],
) {
    let n = outline.len() as f32;
    let (cx, cy) = outline
        .iter()
        .fold((0.0, 0.0), |(sx, sy), &(x, y)| (sx + x / n, sy + y / n));
    let inside = frame.p(cx, cy, (z0 + z1) / 2.0);
    for z in [z0, z1] {
        let cap: Vec<Point> = outline.iter().map(|&(x, y)| frame.p(x, y, z)).collect();
        b.face(&cap, color, inside);
    }
    for k in 0..outline.len() {
        let (ax, ay) = outline[k];
        let (bx, by) = outline[(k + 1) % outline.len()];
        b.face(
            &[
                frame.p(ax, ay, z0),
                frame.p(bx, by, z0),
                frame.p(bx, by, z1),
                frame.p(ax, ay, z1),
            ],
            color,
            inside,
        );
    }
}

/// Size every model is enlarged to on a catalog sheet (its longest side), and the grid cell.
pub const SHOWN: f32 = 0.5;
pub const CELL: f32 = 0.8;
/// Rows stand farther apart than columns, so a model's name fits between it and the row in front.
pub const ROW: f32 = 1.1;
/// Height of the plate the models stand on.
pub const PLATE: f32 = 0.04;

/// A group laid out for a catalog render.
pub struct Sheet {
    pub mesh: ReliefMesh,
    /// Width (x) and depth (z) of the plate, centred on the origin.
    pub size: [f32; 2],
    pub columns: usize,
    /// The models in reading order: rows from the back, left to right.
    pub order: Vec<&'static Model>,
    /// Centre of each model's cell on the plate (x, z), in the same order.
    pub cells: Vec<[f32; 2]>,
    /// True height of each model in metres, in the same order.
    pub metres: Vec<f32>,
    /// Height of the tallest model as it stands on the plate.
    pub tall: f32,
}

/// Columns of the grid for `count` models: wider than deep, like the window.
pub fn columns(count: usize) -> usize {
    ((count as f32 * 1.6).sqrt().ceil() as usize).clamp(1, count.max(1))
}

pub fn sheet(group: Group, palette: &Palette) -> Sheet {
    sheet_at(group, palette, None)
}

/// The sheet at one drawing of the models' loops. Every model keeps the place and size it has
/// at rest, so nothing on the plate jumps when a pose changes its outline.
pub fn sheet_at(group: Group, palette: &Palette, step: Option<u32>) -> Sheet {
    // Animals are long from nose to tail: seen head on they would hide their own shape.
    let turn = if group == Group::Animals {
        THREE_QUARTER
    } else {
        0.0
    };
    // The ages are one person growing: shown at their true sizes against each other.
    sheet_of(
        group.models(),
        palette,
        step,
        SHOWN,
        turn,
        group == Group::Ages,
    )
}

/// The turn that shows a model in three-quarter view on the plate: its front and one flank.
pub const THREE_QUARTER: f32 = -0.85;

/// How many models a close-up page holds, and how big each is shown on it.
pub const PAGE: usize = 2;
pub const CLOSE: f32 = 1.4;

/// Page `n` of a group seen close: a few models in one row, each much bigger than on the sheet,
/// to judge a model's drawing face by face. `None` past the last page.
pub fn page_at(group: Group, n: usize, palette: &Palette, step: Option<u32>) -> Option<Sheet> {
    // A calling is judged through the eras, all of them side by side.
    let each = if group == Group::Callings { 7 } else { PAGE };
    let models = group.models().chunks(each).nth(n)?;
    Some(sheet_of(
        models,
        palette,
        step,
        CLOSE,
        THREE_QUARTER,
        group == Group::Ages,
    ))
}

/// `models` on a plate, each with its longest side `shown` long.
pub fn sheet_of(
    models: &'static [Model],
    palette: &Palette,
    step: Option<u32>,
    shown: f32,
    turn: f32,
    together: bool,
) -> Sheet {
    // With `together`, every model is enlarged by the same amount: the biggest fills its
    // cell and the others keep their size against it.
    let biggest = models
        .iter()
        .map(|model| {
            let rest = build(model, palette).0;
            if rest.positions.is_empty() {
                return 0.0;
            }
            let (low, high) = bounds(&rest);
            (0..3)
                .map(|axis| high[axis] - low[axis])
                .fold(0.0, f32::max)
        })
        .fold(0.0, f32::max);
    let grow = shown / SHOWN;
    let (cell_wide, row_deep) = (CELL * grow, ROW * grow);
    let columns = columns(models.len());
    let rows = models.len().div_ceil(columns).max(1);
    let size = [columns as f32 * cell_wide, rows as f32 * row_deep];
    let mut b = Builder::new(palette);
    let (walls, lid) = (b.color("dust"), b.color("aged_paper"));
    b.block(
        [0.0, 0.0, 0.0],
        0.0,
        [size[0], PLATE, size[1]],
        walls,
        Some(lid),
    );
    let mut mesh = b.mesh;
    let cells: Vec<[f32; 2]> = (0..models.len())
        .map(|n| {
            [
                (n % columns) as f32 * cell_wide - size[0] / 2.0 + cell_wide / 2.0,
                (n / columns) as f32 * row_deep - size[1] / 2.0 + row_deep / 2.0,
            ]
        })
        .collect();
    let mut heights = Vec::new();
    for (n, model) in models.iter().enumerate() {
        let (rest, _) = build(model, palette);
        heights.push(metres(&rest));
        if rest.positions.is_empty() {
            continue;
        }
        let turned = |part: &ReliefMesh| {
            let mut out = ReliefMesh::default();
            place(&mut out, part, [0.0; 3], turn);
            out
        };
        let rest = turned(&rest);
        let (low, high) = bounds(&rest);
        let part = match step {
            Some(step) => turned(&motion::build_at(model, palette, step)),
            None => rest,
        };
        let longest = (0..3)
            .map(|axis| high[axis] - low[axis])
            .fold(0.0, f32::max);
        let scale = shown / if together { biggest } else { longest }.max(1e-4);
        let centre = [(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0];
        let cell = cells[n];
        let base = mesh.positions.len() as u32;
        mesh.positions.extend(part.positions.iter().map(|p| {
            [
                (p[0] - centre[0]) * scale + cell[0],
                (p[1] - centre[1]) * scale + PLATE,
                (p[2] - centre[2]) * scale + cell[1],
            ]
        }));
        mesh.normals.extend(&part.normals);
        mesh.colors.extend(&part.colors);
        mesh.indices.extend(part.indices.iter().map(|i| i + base));
    }
    Sheet {
        mesh,
        size,
        columns,
        order: models.iter().collect(),
        cells,
        metres: heights,
        tall: shown,
    }
}

/// How much the true-scale line-up enlarges the world, so a person is still a few pixels wide.
pub const LINEUP_SCALE: f32 = 5.0;

/// One of each kind side by side at their true relative size, shortest first: a child, an adult,
/// a soldier, a tool, and the smallest and the tallest of each other group. It is the picture that shows whether
/// the world's proportions hold.
pub fn lineup(palette: &Palette) -> Sheet {
    let find = |id: &str| {
        Group::ALL
            .iter()
            .flat_map(|group| group.models())
            .find(|model| model.id == id)
    };
    let mut chosen: Vec<&'static Model> = [
        "figure_child",
        "figure_farmer",
        "figure_soldier",
        "tool_hoe",
    ]
    .into_iter()
    .filter_map(find)
    .collect();
    for group in [
        Group::Props,
        Group::Nature,
        Group::Disasters,
        Group::Buildings,
    ] {
        let mut by_height: Vec<(f32, &'static Model)> = group
            .models()
            .iter()
            .map(|model| (metres(&build(model, palette).0), model))
            .collect();
        by_height.sort_by(|a, b| a.0.total_cmp(&b.0));
        let picks = [0, by_height.len().saturating_sub(1)];
        for (n, &pick) in picks.iter().enumerate() {
            if picks[..n].contains(&pick) {
                continue;
            }
            if let Some((_, model)) = by_height.get(pick) {
                chosen.push(model);
            }
        }
    }
    let mut parts: Vec<(&'static Model, ReliefMesh, f32)> = chosen
        .into_iter()
        .map(|model| {
            let mesh = build(model, palette).0;
            let tall = metres(&mesh);
            (model, mesh, tall)
        })
        .collect();
    parts.sort_by(|a, b| a.2.total_cmp(&b.2));
    let gap = 0.16;
    let widths: Vec<f32> = parts
        .iter()
        .map(|(_, mesh, _)| {
            let (low, high) = bounds(mesh);
            // A name needs room even under a thin tool.
            ((high[0] - low[0]) * LINEUP_SCALE).max(0.42)
        })
        .collect();
    let depth = parts
        .iter()
        .map(|(_, mesh, _)| {
            let (low, high) = bounds(mesh);
            (high[2] - low[2]) * LINEUP_SCALE
        })
        .fold(0.6, f32::max)
        + 0.7;
    let size = [
        widths.iter().sum::<f32>() + gap * (parts.len() as f32 + 1.0),
        depth,
    ];
    let mut b = Builder::new(palette);
    let (walls, lid) = (b.color("dust"), b.color("aged_paper"));
    b.block(
        [0.0, 0.0, 0.0],
        0.0,
        [size[0], PLATE, size[1]],
        walls,
        Some(lid),
    );
    let mut mesh = b.mesh;
    let mut cells = Vec::new();
    let mut x = -size[0] / 2.0 + gap;
    let mut tallest = 0.0_f32;
    for ((_, part, _), width) in parts.iter().zip(&widths) {
        let (low, high) = bounds(part);
        let centre = [(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0];
        let cell = [x + width / 2.0, -0.2];
        tallest = tallest.max((high[1] - low[1]) * LINEUP_SCALE);
        let base = mesh.positions.len() as u32;
        mesh.positions.extend(part.positions.iter().map(|p| {
            [
                (p[0] - centre[0]) * LINEUP_SCALE + cell[0],
                (p[1] - centre[1]) * LINEUP_SCALE + PLATE,
                (p[2] - centre[2]) * LINEUP_SCALE + cell[1],
            ]
        }));
        mesh.normals.extend(&part.normals);
        mesh.colors.extend(&part.colors);
        mesh.indices.extend(part.indices.iter().map(|i| i + base));
        cells.push(cell);
        x += width + gap;
    }
    Sheet {
        mesh,
        size,
        columns: parts.len(),
        order: parts.iter().map(|(model, _, _)| *model).collect(),
        cells,
        metres: parts.iter().map(|(_, _, tall)| *tall).collect(),
        tall: tallest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn palette() -> Palette {
        Palette::load().unwrap()
    }

    #[test]
    fn every_group_has_models_with_unique_ids_and_names() {
        let mut ids = BTreeSet::new();
        for group in Group::ALL {
            assert_eq!(Group::from_key(group.key()), Some(group));
            assert!(!group.models().is_empty(), "{} is empty", group.key());
            for model in group.models() {
                assert!(ids.insert(model.id), "{} appears twice", model.id);
                assert!(!model.nombre.is_empty());
            }
        }
        assert_eq!(Group::from_key("nada"), None);
    }

    #[test]
    fn every_model_is_solid_small_and_painted_from_the_palette() {
        let palette = palette();
        let swatches: BTreeSet<[u32; 4]> = palette_colors(&palette);
        for group in Group::ALL {
            for model in group.models() {
                let (mesh, missing) = build(model, &palette);
                let id = model.id;
                assert!(
                    missing.is_empty(),
                    "{id}: colors not in the palette: {missing:?}"
                );
                assert!(mesh.triangles() >= 8, "{id} is too simple to read");
                assert!(
                    mesh.triangles() <= 6_000,
                    "{id} has {} triangles",
                    mesh.triangles()
                );
                assert_eq!(mesh.positions.len(), mesh.normals.len(), "{id}");
                assert_eq!(mesh.positions.len(), mesh.colors.len(), "{id}");
                assert!(mesh
                    .indices
                    .iter()
                    .all(|&i| (i as usize) < mesh.positions.len()));
                assert!(
                    mesh.positions.iter().flatten().all(|v| v.is_finite()),
                    "{id}"
                );
                for normal in &mesh.normals {
                    let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
                    assert!((length - 1.0).abs() < 1e-3, "{id}: normal {normal:?}");
                }
                assert!(
                    mesh.colors
                        .iter()
                        .all(|&c| swatches.contains(&crate::surface::inked(c).map(f32::to_bits))),
                    "{id} has a color that is not a palette swatch"
                );
                let (low, high) = bounds(&mesh);
                assert!(
                    low[1].abs() < 0.01,
                    "{id} does not stand on the ground: {}",
                    low[1]
                );
                for axis in 0..3 {
                    let side = high[axis] - low[axis];
                    assert!(side <= 1.0, "{id} is {side} units along axis {axis}");
                }
                assert!(high[1] - low[1] >= 0.01, "{id} is flat");
                // Built twice, the same mesh: no hidden state, no randomness.
                assert_eq!(mesh, build(model, &palette).0, "{id} is not deterministic");
            }
        }
    }

    fn palette_colors(palette: &Palette) -> BTreeSet<[u32; 4]> {
        palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear().map(f32::to_bits))
            .collect()
    }

    #[test]
    fn every_model_keeps_the_proportions_of_its_group() {
        let palette = palette();
        for group in Group::ALL {
            let (least, most) = group.heights();
            for model in group.models() {
                let tall = metres(&build(model, &palette).0);
                assert!(
                    (least..=most).contains(&tall),
                    "{} ({}) is {tall:.2} m tall; {} stand between {least} and {most} m",
                    model.id,
                    model.nombre,
                    group.key()
                );
            }
        }
    }

    #[test]
    fn people_are_the_measure_of_everything() {
        let palette = palette();
        let tall = |id: &str| {
            let model = Group::ALL
                .iter()
                .flat_map(|group| group.models())
                .find(|model| model.id == id)
                .unwrap_or_else(|| panic!("{id} is missing"));
            metres(&build(model, &palette).0)
        };
        // An adult without headwear is about 1.7 m; a child reaches the chest.
        let adult = tall("figure_woodcutter");
        assert!((1.5..=1.9).contains(&adult), "{adult}");
        let child = tall("figure_child");
        assert!(
            child < adult * 0.8 && child > adult * 0.55,
            "{child} vs {adult}"
        );
        // Hand tools reach between the knee and the head; pole arms stand a little over it.
        for id in [
            "tool_axe",
            "tool_hammer",
            "tool_hoe",
            "tool_shovel",
            "tool_pick",
        ] {
            assert!((0.8..=adult).contains(&tall(id)), "{id}: {}", tall(id));
        }
        for id in ["tool_spear", "tool_banner", "tool_staff", "tool_scythe"] {
            assert!(
                tall(id) > adult * 0.9 && tall(id) < adult * 1.3,
                "{id}: {}",
                tall(id)
            );
        }
        // A house is two to four people high, and its damaged states are not taller than it.
        let house = tall("building_house");
        assert!(house > adult * 2.0 && house < adult * 4.0, "{house}");
        assert!(tall("disaster_burnt_house") < house);
        assert!(tall("disaster_flood_house") <= house + 0.01);
        // Smoke is seen from far away: it rises above the roofs.
        assert!(tall("disaster_smoke") > house);
    }

    #[test]
    fn a_sheet_holds_every_model_inside_its_plate() {
        let palette = palette();
        for group in Group::ALL {
            let sheet = sheet(group, &palette);
            assert_eq!(sheet.order.len(), group.models().len());
            assert_eq!(sheet.cells.len(), sheet.order.len());
            assert!(sheet.columns >= 1 && sheet.columns <= sheet.order.len());
            let (low, high) = bounds(&sheet.mesh);
            assert!(low[0] >= -sheet.size[0] / 2.0 - 1e-4 && high[0] <= sheet.size[0] / 2.0 + 1e-4);
            assert!(low[2] >= -sheet.size[1] / 2.0 - 1e-4 && high[2] <= sheet.size[1] / 2.0 + 1e-4);
            assert!(high[1] <= PLATE + SHOWN + 1e-4);
            assert_eq!(sheet.metres.len(), sheet.order.len());
        }
    }

    #[test]
    fn the_lineup_keeps_true_relative_sizes_shortest_first() {
        let palette = palette();
        let lineup = lineup(&palette);
        assert!(lineup.order.len() >= 8, "{} models", lineup.order.len());
        assert!(lineup.metres.windows(2).all(|pair| pair[0] <= pair[1]));
        let (low, high) = bounds(&lineup.mesh);
        assert!(low[0] >= -lineup.size[0] / 2.0 - 1e-4 && high[0] <= lineup.size[0] / 2.0 + 1e-4);
        // The tallest model stands on the plate at its true height times the one shared scale.
        let tallest = lineup.metres.last().unwrap() / METRES_PER_UNIT * LINEUP_SCALE;
        assert!((high[1] - PLATE - tallest).abs() < 1e-3);
        assert!((lineup.tall - tallest).abs() < 1e-3);
    }

    #[test]
    fn loops_close_and_moving_models_really_move() {
        let palette = palette();
        let mut moving = 0;
        for group in Group::ALL {
            for model in group.models() {
                // A loop is periodic: the drawing after the last is the first again.
                assert_eq!(
                    motion::build_at(model, &palette, 0),
                    motion::build_at(model, &palette, motion::STEPS),
                    "{} does not loop",
                    model.id
                );
                for step in 0..motion::STEPS {
                    let mesh = motion::build_at(model, &palette, step);
                    assert!(
                        mesh.positions.iter().flatten().all(|v| v.is_finite()),
                        "{}",
                        model.id
                    );
                    let (low, _) = bounds(&mesh);
                    assert!(
                        low[1] > -0.012,
                        "{} sinks at step {step}: {}",
                        model.id,
                        low[1]
                    );
                }
                moving += usize::from(motion::moves(model, &palette));
            }
        }
        // Every person moves, and so do fire, smoke, flags and water.
        for group in [Group::Figures] {
            for model in group.models() {
                assert!(motion::moves(model, &palette), "{} stands still", model.id);
            }
        }
        for id in [
            "tool_torch",
            "tool_banner",
            "disaster_fire_house",
            "disaster_smoke",
            "disaster_flood_house",
            "disaster_lava_vent",
            "disaster_blight_field",
            "terrain_sea",
            "terrain_river",
            "terrain_lava",
            "terrain_meadow",
        ] {
            let model = Group::ALL
                .iter()
                .flat_map(|group| group.models())
                .find(|model| model.id == id)
                .unwrap_or_else(|| panic!("{id} is missing"));
            assert!(motion::moves(model, &palette), "{id} stands still");
        }
        assert!(moving >= 40, "only {moving} models move");
    }

    #[test]
    fn the_wind_bends_plants_from_the_foot_and_leaves_rocks_alone() {
        assert!(motion::sways("nature_pine") && motion::sways("nature_wheat_patch"));
        assert!(!motion::sways("nature_boulder") && !motion::sways("nature_dead_tree"));
        assert!(!motion::sways("building_house") && !motion::sways("nature_stump"));
        let palette = palette();
        let pine = Group::Nature
            .models()
            .iter()
            .find(|m| m.id == "nature_pine")
            .unwrap();
        let rest = build(pine, &palette).0;
        let bent = motion::build_at(pine, &palette, 3);
        assert_ne!(rest, bent);
        let (low, high) = bounds(&rest);
        for (still, moved) in rest.positions.iter().zip(&bent.positions) {
            let shift = (moved[0] - still[0]).abs();
            // The foot does not slide, and nothing moves more than the top does.
            if still[1] - low[1] < 1e-5 {
                assert!(shift < 1e-6);
            }
            assert!(shift <= 0.05 * (high[1] - low[1]) + 1e-6);
            assert_eq!(still[1], moved[1]);
        }
        assert_eq!(motion::step_at(0.0), 0);
        assert_eq!(motion::step_at(1.0), 0);
        assert_eq!(motion::step_at(0.5), 6);
    }

    #[test]
    fn every_tone_of_every_ramp_is_in_the_palette_and_ramps_run_light_to_dark() {
        let palette = palette();
        let luma = |name: &str| {
            let [r, g, b, _] = palette
                .get(name)
                .unwrap_or_else(|| panic!("{name} is not in the palette"))
                .linear();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        let mut seen = BTreeSet::new();
        for ramp in RAMPS {
            for pair in ramp.windows(2) {
                assert!(
                    luma(pair[0]) > luma(pair[1]),
                    "{} is not lighter than {}",
                    pair[0],
                    pair[1]
                );
            }
            for name in ramp.iter() {
                assert!(seen.insert(*name), "{name} is in two ramps");
            }
        }
        // Stepping darker and lighter stays inside the palette and stops at the ends.
        for name in palette.names() {
            for next in [darker(name), lighter(name)] {
                assert!(
                    palette.get(&next).is_some(),
                    "{name} leads to {next}, not a color"
                );
            }
        }
        assert_eq!(darker("terracotta"), "roof_dark");
        assert_eq!(lighter("terracotta"), "roof_light");
        assert_eq!(darker("soft_black"), "soft_black");
        assert_eq!(darker("cloth_indigo_light"), "cloth_indigo");
        assert_eq!(darker("cloth_indigo"), "cloth_indigo_dark");
        assert_eq!(lighter("cloth_indigo_dark"), "cloth_indigo");
        assert_eq!(darker("skin_c"), "skin_c_shade");
        assert_eq!(lighter("skin_c"), "skin_c_light");
        assert_eq!(darker("ink"), "ink");
    }

    #[test]
    fn a_frame_leans_forward_and_turns() {
        let upright = Frame::ground(2.0);
        assert_eq!(upright.p(1.0, 1.0, 0.0), [2.0, 2.0, 0.0]);
        let leaning = Frame::at([0.0; 3], 1.0, std::f32::consts::FRAC_PI_2, 0.0);
        let tip = leaning.p(0.0, 1.0, 0.0);
        assert!(
            tip[1].abs() < 1e-6 && (tip[2] - 1.0).abs() < 1e-6,
            "{tip:?}"
        );
    }

    #[test]
    fn a_close_up_page_shows_a_few_models_much_bigger_and_turned() {
        let palette = Palette::load().unwrap();
        let group = Group::Props;
        let pages = group.models().len().div_ceil(PAGE);
        let mut seen = 0;
        for n in 0..pages {
            let page = page_at(group, n, &palette, None).unwrap();
            assert!(page.order.len() <= PAGE && !page.order.is_empty());
            assert_eq!(page.tall, CLOSE);
            assert_eq!(page.cells.len(), page.order.len());
            seen += page.order.len();
            // Every model stands on the plate, inside it.
            let (low, high) = bounds(&page.mesh);
            assert!(low[1] >= -1e-4 && high[1] <= PLATE + CLOSE + 1e-3);
            assert!(high[0] - low[0] <= page.size[0] + 1e-3);
        }
        assert_eq!(seen, group.models().len(), "every model is on one page");
        assert!(page_at(group, pages, &palette, None).is_none());
        const { assert!(CLOSE > SHOWN * 2.0) };
        // A page moves with the step like the sheet does, and the animals are shown turned.
        let rest = page_at(Group::Animals, 0, &palette, None).unwrap();
        let moving = page_at(Group::Animals, 0, &palette, Some(3)).unwrap();
        assert_ne!(rest.mesh, moving.mesh);
        let straight = sheet_of(Group::Animals.models(), &palette, None, SHOWN, 0.0, false);
        // The ages keep their sizes against each other: the toddler is the shortest on the
        // plate and the grown the tallest.
        let ages = sheet(Group::Ages, &palette);
        assert!(ages.metres[0] < ages.metres[1] && ages.metres[1] < ages.metres[3]);
        let own = sheet_of(Group::Ages.models(), &palette, None, SHOWN, 0.0, false);
        assert_ne!(ages.mesh, own.mesh);
        assert_ne!(sheet(Group::Animals, &palette).mesh, straight.mesh);
    }
}
