//! The workshop the experiment stands in: a wooden bench instead of the open sea, each island in
//! its tray of water under glass, and beside it the things its question is about. In front lie
//! the scales of the verdicts (`balance`). The models are drawn once and only move.
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use strata_panels::lab::{Level, Question, Stage};

use super::balance::{balance, lean, STEPS};
use super::stage::{Layout, Table};
use super::table::{self, PLACE};
use super::Bench;
use crate::coarse::coarse;
use crate::kit;
use crate::library::{Copy, Library};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::Builder;
use crate::Paints;

/// How far the bench lies under the water of the trays.
const DEEP: f32 = 0.42;
/// Water around the land in a tray, and how round its corners are.
const SHORE: f32 = 0.9;
const ROUND: f32 = 1.7;
/// How wide the brass is, and how high over the water.
const BRASS: f32 = 0.26;
const LIP: f32 = 0.16;
/// Depth of the bench kept in front of one row of islands for the scales.
const FRONT: f32 = 7.4;
/// Islands this deep are seen from so near that everything has its own size.
const NEAR: f32 = 17.0;
/// The scales: how many, how big, how far apart at most and how much they lean back, to be read
/// from above.
const SCALES: usize = 3;
const SIZE: f32 = 1.5;
const APART: f32 = 8.0;
const BACK: f32 = -0.95;
/// How big a tool lies on the bench, how finely it is drawn, and how many an island has.
const TOOL: f32 = 2.4;
const FAR_TOOL: f32 = 3.0;
const GRAIN: f32 = 24.0;
const TOOLS: usize = 3;
/// What lies there for a rule with nothing of its own.
const RULE_BOOK: &str = "tool_tablet";
/// From the land to the outer edge of its tray.
pub(super) const EDGE: f32 = SHORE + BRASS + 0.34;
/// How fast a scale comes to rest.
const SETTLE: f32 = 2.5;
/// How much it sways while the islands live.
const SWAY: f32 = 0.12;

/// Something of the workshop.
#[derive(Component, Clone, Copy, Debug)]
pub struct Workshop;

/// What the kit has to stand for a rule of the simulation.
fn tool(rule: &str) -> &'static str {
    match rule {
        "trade" => "prop_fishing_boat",
        "state" | "council" | "politics" | "polity" | "era_rules" => "building_civic",
        "justice" | "codes" => "prop_stele",
        "rumors" => "prop_signpost",
        "unrest" | "rebellion" => "disaster_barricade",
        "diplomacy" => "tool_banner",
        "migration" => "prop_cart",
        "funerals" => "prop_grave",
        "floods" => "disaster_flood_house",
        "fire" => "disaster_fire_house",
        "volcano" => "disaster_lava_vent",
        "climate" => "disaster_drought_field",
        "damage" => "building_ruin",
        "epidemics" | "diseases" => "disaster_quarantine",
        "learned_health" | "wounds" => "tool_mortar",
        "spoilage" => "prop_barrel",
        "aftermath" => "tool_bucket",
        "economy" | "price_signal" => "prop_public_scale",
        "ecology" => "nature_pine",
        "traits" => "tool_hammer",
        "careers" | "offices" => "building_workshop",
        "land" => "tool_hoe",
        "discoveries" | "later_eras" | "era_steps" | "lore" => "building_school",
        "letters" => "tool_ledger",
        "treasury" | "mint" | "indexation" => "prop_crate",
        "posito" => "building_granary",
        "hands" => "prop_plough",
        "posts" => "tool_staff",
        "promotions" => "prop_bench",
        "childhood" => "prop_laundry",
        // The highest thing about, to jump from.
        "childhood_surprises" => "prop_haystack",
        // Whoever comes to the door with a question.
        "surprises" => "tool_torch",
        // Where people stop to talk.
        "ties" => "prop_well",
        // What a hand can gather for the day.
        "survival" => "tool_sickle",
        // A roof for whoever has none.
        "refuge" => "building_hut",
        // The light each one carries inside.
        "psyche" => "prop_lamp",
        "hamlets" | "charters" | "districts" | "empty_hamlets" => "building_hut",
        "building" => "building_construction",
        "husbandry" => "animal_sheep",
        "largesse" | "diet" | "necessity" | "daily_bread" => "prop_sacks",
        "drive" => "tool_sickle",
        "credit" => "tool_scale",
        "temper" => "tool_scale",
        "provision" => "prop_sacks",
        "goods" => "building_bakery",
        // Whose it is: the fence at the edge of a field.
        "holdings" => "prop_fence",
        // What a price is agreed over.
        "deals" => "prop_bench",
        "landlords" | "lodgers" => "prop_bench",
        // What the town lights for those it lost.
        "remembrance" => "prop_stele",
        "bosses" => "building_bakery",
        // Where the catch is landed and sold.
        "fish_trade" => "prop_dock",
        // What goes from one landing to another town's plaza.
        "fish_road" => "prop_cart",
        // What a small hand reaches for.
        "minors" => "prop_baskets",
        // Where the bread is laid out.
        "customs" => "prop_bench",
        _ => RULE_BOOK,
    }
}

/// The things a question is about, which lie on the bench beside its island.
pub(super) fn tools(question: &Question) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    if question.is_about_hardship() {
        out.extend(["disaster_drought_field", "prop_grave", "tool_sickle"]);
    }
    for name in question.names() {
        let tool = tool(name);
        if !out.contains(&tool) {
            out.push(tool);
        }
    }
    out.truncate(TOOLS);
    out
}

/// How much bigger the scales are for a table of islands `deep`, seen from farther away.
fn grown(deep: f32) -> f32 {
    (deep / NEAR).clamp(1.0, 1.9)
}

/// Depth of the bench kept in front of islands `deep` altogether.
pub(super) fn front(deep: f32) -> f32 {
    FRONT * grown(deep)
}

/// Where each scale stands, for a bench whose islands are laid so.
pub(super) fn scales(layout: &Layout) -> [Vec3; SCALES] {
    let islands = table::islands(layout.grid, layout.frame.size());
    let apart = (islands.x / SCALES as f32).min(APART * grown(islands.y));
    let front = front(islands.y);
    std::array::from_fn(|n| {
        let aside = (n as f32 - (SCALES - 1) as f32 / 2.0) * apart;
        PLACE + Vec3::new(aside, -DEEP, islands.y / 2.0 + front * 0.66)
    })
}

/// A rectangle with round corners, all its points in order.
fn outline(half: Vec2, round: f32, y: f32) -> Vec<[f32; 3]> {
    const CORNER: usize = 7;
    let round = round.min(half.min_element()).max(0.01);
    let middle = half - Vec2::splat(round);
    [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .enumerate()
        .flat_map(|(corner, (x, z))| {
            (0..CORNER).map(move |k| {
                let part = corner as f32 + k as f32 / (CORNER - 1) as f32;
                let (s, c) = (part * std::f32::consts::FRAC_PI_2).sin_cos();
                [x * middle.x + round * c, y, z * middle.y + round * s]
            })
        })
        .collect()
}

/// The strip between two outlines with as many points.
fn strip(b: &mut Builder, from: &[[f32; 3]], to: &[[f32; 3]], color: [f32; 4], inside: [f32; 3]) {
    for k in 0..from.len() {
        let n = (k + 1) % from.len();
        b.face(&[from[k], from[n], to[n], to[k]], color, inside);
    }
}

/// The tray of an island `half` as wide and deep, its water at height 0, and the glass over it.
fn tray(b: &mut Builder, half: Vec2) {
    let [wood, brass, gold, water, shallow, glass] = [
        "wood_dark",
        "brass",
        "pale_gold",
        "water_mid",
        "water_shallow",
        "bone",
    ]
    .map(|name| b.color(name));
    let half = half + Vec2::splat(SHORE);
    let ring = |grow: f32, y: f32| outline(half + Vec2::splat(grow), ROUND + grow, y);
    let (inner, below) = ([0.0, -9.0, 0.0], [0.0, -0.3, 0.0]);
    // The wooden foot, the brass round the water and the water.
    let foot = EDGE - SHORE;
    strip(b, &ring(foot, -DEEP), &ring(foot, -DEEP + 0.2), wood, below);
    strip(
        b,
        &ring(foot, -DEEP + 0.2),
        &ring(BRASS, -DEEP + 0.2),
        wood,
        inner,
    );
    strip(b, &ring(BRASS, -DEEP), &ring(BRASS, LIP), brass, below);
    strip(b, &ring(BRASS, LIP), &ring(0.0, LIP), gold, inner);
    b.face(&ring(0.0, 0.0), water, inner);
    strip(b, &ring(0.0, 0.004), &ring(-0.16, 0.004), shallow, inner);
    // The glass is only seen where it catches the light: its edge, and a long and a short glint
    // on the side the light comes from.
    let (edge, high) = (ring(-0.2, 1.0), ring(-0.27, 1.02));
    let count = edge.len();
    // The far edge alone: near the eye it would only be specks over the water.
    for k in (count / 2..count).filter(|k| k % 7 != 6) {
        b.face(&[edge[k], edge[k + 1], high[k + 1], high[k]], glass, inner);
    }
    let arc = |b: &mut Builder, inset: f32, wide: f32, y: f32, from: usize, to: usize| {
        let (out, back) = (ring(-inset, y), ring(-inset - wide, y));
        for k in from..to {
            b.face(&[out[k], out[k + 1], back[k + 1], back[k]], glass, inner);
        }
    };
    let wide = (half.x / 5.0).max(1.0);
    arc(b, 0.75, 0.2 * wide, 1.9, 14, 20);
    arc(b, 0.95 + 0.35 * wide, 0.1 * wide, 2.1, 15, 19);
}

/// The top of the bench: long planks, and the sheet where the verdicts are written down.
fn top(b: &mut Builder) {
    const LONG: f32 = 90.0;
    const PLANK: f32 = 3.1;
    let plain = b.color("wood_mid");
    // A board is only a little darker than the next: they are the ground of everything else.
    let dim = b.shade(plain);
    let mix = |t: f32| std::array::from_fn(|i| plain[i] + (dim[i] - plain[i]) * t);
    let tones = [plain, mix(0.22), mix(0.1)];
    let gap = b.color("wood_dark");
    b.face(
        &[
            [-LONG, -0.04, -LONG],
            [LONG, -0.04, -LONG],
            [LONG, -0.04, LONG],
            [-LONG, -0.04, LONG],
        ],
        gap,
        [0.0, -9.0, 0.0],
    );
    let rows = (LONG / PLANK) as i32;
    for row in -rows..rows {
        let z = row as f32 * PLANK;
        // Each row is made of boards of its own length.
        let mut x = -LONG + (row.rem_euclid(5) as f32) * 4.7;
        let mut n = row.rem_euclid(7) as usize;
        while x < LONG {
            let end = x + 17.0 + (n % 3) as f32 * 5.0;
            let tone = tones[(n * 2 + row.rem_euclid(3) as usize) % 3];
            b.face(
                &[
                    [x + 0.05, 0.0, z + 0.05],
                    [end - 0.05, 0.0, z + 0.05],
                    [end - 0.05, 0.0, z + PLANK - 0.05],
                    [x + 0.05, 0.0, z + PLANK - 0.05],
                ],
                tone,
                [x, -9.0, z],
            );
            (x, n) = (end, n + 1);
        }
    }
}

/// The sheet under the scales, `wide` across.
fn sheet(b: &mut Builder, wide: f32, deep: f32) {
    let (paper, line) = (b.color("parchment"), b.color("aged_paper"));
    b.soft([0.0, 0.0, 0.0], 0.0, [wide, 0.05, deep], 0.02, line, paper);
    for side in [-1.0, 1.0] {
        let at = [0.0, 0.05, side * (deep / 2.0 - 0.3)];
        b.block(at, 0.0, [wide - 0.6, 0.012, 0.09], line, Some(line));
    }
}

/// Where what the scale at `at` weighs is written, at its foot.
pub(super) fn slip(layout: &Layout, at: Vec3) -> Vec3 {
    let deep = table::islands(layout.grid, layout.frame.size()).y;
    at + Vec3::Z * 1.25 * grown(deep)
}

/// A thing of the workshop, by what it takes to draw it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Top,
    /// The tray of islands this wide and deep, from their middle.
    Tray(Vec2),
    Tool(&'static str),
    Sheet(Vec2),
    Scale(i32),
}

impl Part {
    fn name(self) -> String {
        match self {
            Part::Top => "lab/bench".into(),
            Part::Tray(half) => format!("lab/tray/{:.2}x{:.2}", half.x, half.y),
            Part::Tool(model) => format!("lab/tool/{model}"),
            Part::Sheet(size) => format!("lab/sheet/{:.1}x{:.1}", size.x, size.y),
            Part::Scale(step) => format!("lab/scale/{step}"),
        }
    }

    fn make(self, palette: &Palette) -> ReliefMesh {
        let mut b = Builder::new(palette);
        match self {
            Part::Top => top(&mut b),
            Part::Tray(half) => tray(&mut b, half),
            Part::Tool(model) => {
                return kit::find(model)
                    .map(|model| one_long(coarse(&kit::build(model, palette).0, GRAIN)))
                    .unwrap_or_default()
            }
            Part::Sheet(size) => sheet(&mut b, size.x, size.y),
            Part::Scale(step) => balance(&mut b, step),
        }
        b.mesh
    }
}

/// The model with its longest side 1 and its middle over the origin, on the ground.
fn one_long(mut mesh: ReliefMesh) -> ReliefMesh {
    let (low, high) = kit::bounds(&mesh);
    let long = (0..3).map(|i| high[i] - low[i]).fold(1e-6, f32::max);
    let from = [(low[0] + high[0]) / 2.0, low[1], (low[2] + high[2]) / 2.0];
    for at in &mut mesh.positions {
        *at = std::array::from_fn(|i| (at[i] - from[i]) / long);
    }
    mesh
}

/// Everything on the bench and where it stands.
fn arrange(layout: &Layout, asked: &[Question], leans: [i32; SCALES]) -> Vec<(Part, Transform)> {
    let floor = Vec3::NEG_Y * DEEP;
    let mut out = vec![(Part::Top, Transform::from_translation(PLACE + floor))];
    let half = layout.frame.size() / 2.0;
    for stand in &layout.stands {
        let tray = Transform::from_translation(stand.middle);
        out.push((Part::Tray(half), tray));
        let question = stand.island.checked_sub(1).and_then(|at| asked.get(at));
        for (n, tool) in question.map(tools).unwrap_or_default().iter().enumerate() {
            // From afar on both sides of the name; up close there is only room below it.
            let long = if layout.close { TOOL } else { FAR_TOOL };
            let (x, below) = if layout.close {
                ((n as f32 - 1.0) * long * 1.1, 1.0)
            } else {
                let left = 0.8 - half.x;
                ([left, left + long * 1.1, half.x - 0.8][n], 0.1)
            };
            let at = Vec3::new(x, 0.0, half.y + EDGE + below + long * 0.5) + floor;
            let place = Transform::from_translation(stand.middle + at)
                .with_rotation(Quat::from_rotation_y(0.4 - n as f32 * 0.35))
                .with_scale(Vec3::splat(long));
            out.push((Part::Tool(tool), place));
        }
    }
    let stands = scales(layout);
    let deep = table::islands(layout.grid, layout.frame.size()).y;
    let grown = grown(deep);
    let wide = stands[SCALES - 1].x - stands[0].x + 6.6 * grown;
    let paper = stands[1].with_z(stands[1].z - 0.4 * grown);
    let size = Vec2::new(wide, front(deep) - 2.0 * grown);
    out.push((Part::Sheet(size), Transform::from_translation(paper)));
    for (at, step) in stands.into_iter().zip(leans) {
        // Leaning back over the paper, so its beam is seen from above.
        let place = Transform::from_translation(at + Vec3::new(0.0, 0.2, 0.9) * grown)
            .with_rotation(Quat::from_rotation_x(BACK))
            .with_scale(Vec3::splat(SIZE * grown));
        out.push((Part::Scale(step), place));
    }
    out
}

/// How much of the bench shows across the window behind the questions.
pub(super) const WIDE: f32 = 36.0;

/// The bench while the questions are chosen: what each will need is taken out and laid in a row
/// under the page, for a window `tall` for its width.
fn prepare(asked: &[Question], tall: f32) -> Vec<(Part, Transform)> {
    let floor = PLACE + Vec3::NEG_Y * DEEP;
    let mut out = vec![(Part::Top, Transform::from_translation(floor))];
    let mut things: Vec<&str> = Vec::new();
    for tool in asked.iter().flat_map(tools) {
        if !things.contains(&tool) {
            things.push(tool);
        }
    }
    let apart = ((WIDE - 4.0) / things.len().max(1) as f32).min(3.6);
    let near = WIDE * tall / 2.0 - FAR_TOOL * 0.8;
    for (n, thing) in things.iter().enumerate() {
        let x = (n as f32 - (things.len() - 1) as f32 / 2.0) * apart;
        let place = Transform::from_translation(floor + Vec3::new(x, 0.0, near))
            .with_rotation(Quat::from_rotation_y(0.4 - (n % 3) as f32 * 0.35))
            .with_scale(Vec3::splat(FAR_TOOL.min(apart * 0.9)));
        out.push((Part::Tool(thing), place));
    }
    out
}

/// The workshop as it is now, to touch it only when something in it changes.
#[derive(Clone, PartialEq)]
pub(super) struct Seen {
    /// How the islands are laid, or how tall the window is for its width while there are none.
    laid: Result<Layout, f32>,
    asked: Vec<Question>,
    leans: [i32; SCALES],
}

/// Sets out the workshop around the islands on show, and lets the scales come to rest.
#[allow(clippy::too_many_arguments)]
pub(super) fn set_out(
    mut commands: Commands,
    bench: Res<Bench>,
    mut table: ResMut<Table>,
    mut library: ResMut<Library>,
    paints: Res<Paints>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut paint: Local<Option<Handle<ToonMaterial>>>,
    mut leans: Local<[f32; SCALES]>,
    mut seen: Local<Option<Seen>>,
) {
    let Some(lab) = bench.lab.as_ref().filter(|_| bench.on()) else {
        if seen.take().is_some() {
            table.workshop.clear(&mut commands);
        }
        return;
    };
    let step = (time.delta_secs() * SETTLE).min(1.0);
    let living = lab.stage == Stage::Living;
    let islands = bench.islands.as_ref().filter(|_| living);
    let verdicts = islands.map_or(Vec::new(), |all| lab.verdicts(lab.shown, &all.lived()));
    for (n, verdict) in verdicts.iter().enumerate().take(SCALES) {
        let now = |island: usize| {
            let last = islands.and_then(|all| all.history(island).last());
            last.map_or(0, |reading| reading.get(verdict.measure))
        };
        let want = if verdict.level == Level::Waiting {
            // Until the verdict, the two islands on the table as they are now.
            let beat = if lab.paused { 0.0 } else { SWAY };
            let sway = (time.elapsed_secs() * 1.3 + n as f32 * 2.0).sin() * beat;
            lean(verdict.level, now(lab.shown + 1), now(0)) + sway
        } else {
            lean(verdict.level, verdict.changed, verdict.usual)
        };
        leans[n] += (want - leans[n]) * step;
    }
    let laid = match table.layout.clone().filter(|_| living) {
        Some(layout) => Ok(layout),
        None if living => return,
        None => Err(windows
            .iter()
            .next()
            .map_or(0.6, |window| window.height() / window.width())),
    };
    let now = Seen {
        leans: leans.map(|lean| (lean * STEPS as f32).round() as i32),
        asked: lab.asked.clone(),
        laid,
    };
    if seen.as_ref() == Some(&now) {
        return;
    }
    let palette = &paints.0;
    let paint = paint
        .get_or_insert_with(|| {
            let mut material = table::material(palette).without_snow();
            material.look.bands.w = 0.6;
            materials.add(material)
        })
        .clone();
    let parts = match &now.laid {
        Ok(layout) => arrange(layout, &now.asked, now.leans),
        Err(tall) => prepare(&now.asked, *tall),
    };
    let copies: Vec<Copy> = parts
        .into_iter()
        .filter_map(|(part, place)| {
            let shape = library.shape(&mut meshes, &part.name(), || part.make(palette))?;
            Some(Copy { shape, place })
        })
        .collect();
    table
        .workshop
        .show(&mut commands, &Workshop, &paint, copies);
    *seen = Some(now);
}

#[cfg(test)]
mod tests {
    use super::super::stage::Stand;
    use super::super::table::Frame;
    use super::*;
    use crate::sim::Sim;

    fn layout(count: usize, aspect: f32) -> Layout {
        let sim = Sim::new(42);
        let frame = Frame::island(sim.world().campaign().unwrap().terrain());
        let grid = table::grid(count, frame.size(), aspect);
        Layout {
            frame,
            grid,
            stands: (0..count)
                .map(|island| Stand {
                    island,
                    middle: table::place(island, grid, frame.size()),
                })
                .collect(),
            close: false,
        }
    }

    #[test]
    fn every_question_lays_its_own_things_on_the_bench() {
        for question in Question::all() {
            let tools = tools(&question);
            assert!(!tools.is_empty() && tools.len() <= TOOLS, "{question:?}");
            for tool in tools {
                assert!(kit::find(tool).is_some(), "{tool}");
            }
        }
        for layer in strata_sim::lab::LAYERS {
            // The rule book is for a rule that has nothing of its own: say so on purpose.
            let own = tool(layer.name) != RULE_BOOK;
            assert!(own || ["choices"].contains(&layer.name), "{}", layer.name);
        }
    }

    #[test]
    fn the_things_of_the_bench_keep_apart() {
        for count in 2..=6 {
            let layout = layout(count, 1.0);
            let asked = &Question::all()[..count - 1];
            let parts = arrange(&layout, asked, [0; SCALES]);
            let half = layout.frame.size() / 2.0 + Vec2::splat(EDGE);
            let outside = |at: Vec3, reach: f32| {
                layout.stands.iter().all(|stand| {
                    let away = (at - stand.middle).abs();
                    away.x >= half.x + reach || away.z >= half.y + reach
                })
            };
            let trays = parts.iter().filter(|(p, _)| matches!(p, Part::Tray(_)));
            assert_eq!(trays.count(), count);
            for (part, place) in &parts {
                let reach = match part {
                    Part::Tool(_) => FAR_TOOL * 0.4,
                    Part::Scale(_) => 1.0,
                    _ => continue,
                };
                assert!(outside(place.translation, reach), "{count}: {part:?}");
            }
            for (n, a) in layout.stands.iter().enumerate() {
                for b in &layout.stands[..n] {
                    let gap = (a.middle - b.middle).abs();
                    assert!(gap.x > half.x * 2.0 || gap.z > half.y * 2.0, "{count}");
                }
            }
        }
    }

    #[test]
    fn each_question_chosen_puts_its_things_out_once() {
        let things = |asked: &[Question]| {
            let parts = prepare(asked, 0.67);
            let names: Vec<_> = parts.iter().map(|(part, _)| part.name()).collect();
            let mut once = names.clone();
            once.sort();
            once.dedup();
            assert_eq!(once.len(), names.len(), "nothing is out twice");
            for (_, place) in &parts {
                assert!((place.translation.x - PLACE.x).abs() < WIDE / 2.0);
            }
            names.len()
        };
        let all = Question::all();
        assert_eq!(things(&[]), 1, "an empty bench");
        assert!(things(&all[..1]) > 1);
        assert!(things(&all[..5]) > things(&all[..1]));
    }

    #[test]
    fn the_workshop_is_light_and_only_uses_the_palette() {
        let palette = Palette::load().unwrap();
        let parts = [
            Part::Top,
            Part::Tray(Vec2::new(9.0, 6.0)),
            Part::Sheet(Vec2::new(20.0, 5.0)),
            Part::Scale(-STEPS),
            Part::Scale(STEPS),
            Part::Tool("building_civic"),
        ];
        for part in parts {
            let mesh = part.make(&palette);
            assert!(mesh.triangles() > 0, "{part:?}");
            assert!(mesh.triangles() < 12_000, "{part:?} {}", mesh.triangles());
        }
        let mut b = Builder::new(&palette);
        top(&mut b);
        tray(&mut b, Vec2::new(9.0, 6.0));
        sheet(&mut b, 20.0, 5.0);
        balance(&mut b, 3);
        assert!(b.missing.take().is_empty());
    }
}
