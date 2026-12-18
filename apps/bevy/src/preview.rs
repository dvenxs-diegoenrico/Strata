//! Vista previa del mundo. The macroquad menu drew the seed's map in 2D; here the 3D island
//! behind the menu is that preview: before a game starts it is rebuilt for the seed typed, and a
//! card at the right names its shape and what the tile under the cursor gives.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::preview;
use strata_sim::terrain::Terrain;

use crate::game::{words, Game, TitleRoot, EDGE, GOLD, MUTED, PANEL, TEXT};
use crate::hud::UiFont;
use crate::look::{view_point, PixelScreen};
use crate::panels::Panels;
use crate::plan::ground_hit;
use crate::sim::Sim;

/// Seconds the seed must stay the same before the island is built for it, so typing a long
/// seed doesn't build an island per digit.
pub const SETTLE: f64 = 0.35;

#[derive(Resource, Default)]
pub struct Preview {
    /// The seed the card describes, and its summary line.
    pub seed: Option<u32>,
    pub summary: String,
    /// The tile under the cursor: its name and what it gives.
    pub tile: Option<(String, String)>,
    /// A seed waiting to settle, and from when.
    waiting: Option<(u32, f64)>,
    drawn: Option<Card>,
}

#[derive(Clone, PartialEq)]
struct Card {
    lines: Vec<(String, f32, Color)>,
}

/// The menu's column and the card: the cursor over them reads no tile.
type Covers<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform),
    Or<(With<TitleRoot>, With<PreviewRoot>)>,
>;

/// The card's root.
#[derive(Component)]
pub struct PreviewRoot;

fn showing(game: &Game, panels: &Panels) -> bool {
    game.title.open && !panels.is_open()
}

/// Follow the seed field: describe its island, build it behind the menu when no game is under
/// way, and read the tile under the cursor.
#[allow(clippy::too_many_arguments)]
pub fn preview_world(
    time: Res<Time>,
    game: Res<Game>,
    panels: Res<Panels>,
    mut sim: ResMut<Sim>,
    mut preview: ResMut<Preview>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    covers: Covers,
    screens: Query<&Node, With<PixelScreen>>,
) {
    if !showing(&game, &panels) {
        preview.waiting = None;
        return;
    }
    let now = time.elapsed_secs_f64();
    let seed = game.title.seed().ok();
    if seed != preview.seed {
        preview.seed = seed;
        preview.tile = None;
        preview.summary = match seed {
            Some(seed) if seed == sim.world().seed() => sim
                .world()
                .campaign()
                .map(|campaign| preview::summary(campaign.terrain()))
                .unwrap_or_default(),
            Some(seed) => preview::summary(&Terrain::watersheds(seed)),
            None => String::new(),
        };
        preview.waiting = seed
            .filter(|&seed| !game.title.started && seed != sim.world().seed())
            .map(|seed| (seed, now));
    }
    if let Some((seed, since)) = preview.waiting {
        if game.title.started {
            preview.waiting = None;
        } else if now - since >= SETTLE {
            preview.waiting = None;
            sim.start(seed, game.title.difficulty);
        }
    }
    preview.tile = hovered(&sim, &windows, &cameras, &covers, &screens)
        .filter(|_| preview.seed == Some(sim.world().seed()))
        .and_then(|index| {
            let campaign = sim.world().campaign()?;
            preview::tile(campaign.terrain(), index)
        });
}

fn hovered(
    sim: &Sim,
    windows: &Query<&Window, With<PrimaryWindow>>,
    cameras: &Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    covers: &Covers,
    screens: &Query<&Node, With<PixelScreen>>,
) -> Option<usize> {
    let window = windows.iter().next()?;
    let cursor = window.cursor_position()?;
    let physical = window.physical_cursor_position()?;
    if covers
        .iter()
        .any(|(node, transform)| node.contains_point(*transform, physical))
    {
        return None;
    }
    let (camera, transform) = cameras.iter().next()?;
    let ray = camera
        .viewport_to_world(transform, view_point(cursor, screens.iter().next()))
        .ok()?;
    ground_hit(sim.world().campaign()?.terrain(), ray)
}

fn card(game: &Game, preview: &Preview, sim: &Sim) -> Card {
    let mut lines = vec![(preview::HEADING.to_string(), 24.0, TEXT)];
    let Some(seed) = preview.seed else {
        lines.push((preview::INVALID.into(), 17.0, MUTED));
        return Card { lines };
    };
    lines.push((preview.summary.clone(), 16.0, MUTED));
    if seed != sim.world().seed() {
        lines.push((
            if game.title.started {
                preview::IN_PLAY.into()
            } else {
                "Levantando la isla de esta semilla.".into()
            },
            16.0,
            MUTED,
        ));
    } else if let Some((caption, potential)) = &preview.tile {
        lines.push((caption.clone(), 18.0, GOLD));
        lines.push((potential.clone(), 15.0, TEXT));
    } else {
        lines.push((preview::HINT.into(), 16.0, MUTED));
    }
    Card { lines }
}

/// The card at the right of the menu, drawn again when what it says changes.
pub fn draw_preview(
    mut commands: Commands,
    font: Option<Res<UiFont>>,
    game: Res<Game>,
    panels: Res<Panels>,
    sim: Res<Sim>,
    mut preview: ResMut<Preview>,
    roots: Query<Entity, With<PreviewRoot>>,
) {
    let want = showing(&game, &panels).then(|| card(&game, &preview, &sim));
    if want == preview.drawn {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    preview.drawn = want.clone();
    let Some(card) = want else {
        return;
    };
    let font = font.map(|f| f.0.clone()).unwrap_or_default();
    let root = commands
        .spawn((
            PreviewRoot,
            Node {
                position_type: PositionType::Absolute,
                top: px(24),
                right: px(24),
                width: px(440),
                flex_direction: FlexDirection::Column,
                padding: UiRect::axes(px(22), px(18)),
                row_gap: px(6),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(PANEL.with_alpha(0.92)),
            BorderColor::all(EDGE),
            GlobalZIndex(20),
        ))
        .id();
    for (text, size, color) in card.lines {
        commands.spawn((words(&font, text, size, color), ChildOf(root)));
    }
}
