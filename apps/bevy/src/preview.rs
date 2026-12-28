//! Vista previa del mundo. The macroquad menu drew the seed's map in 2D; here the 3D island
//! behind the menu is that preview: before a game starts it is rebuilt for the seed typed, and a
//! card at the right names its shape and what the tile under the cursor gives.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::preview;
use strata_sim::terrain::Terrain;

use crate::cover::{Cover, CoverRoot};
use crate::game::{words, Game, TitleRoot, EDGE, GOLD, MENU_WIDTH, MUTED, PANEL, TEXT};
use crate::hud::UiFont;
use crate::look::Aim;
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
    width: f32,
}

/// The card's width when there is room, the least its words can be read in, and its margin.
const WIDE: f32 = 440.0;
const NARROW: f32 = 220.0;
const MARGIN: f32 = 24.0;

/// How wide the card is beside the menu in a window `window` wide. `None` when it would have to
/// cover the menu: then only the menu shows.
fn room(window: f32) -> Option<f32> {
    let left = (window - MENU_WIDTH - 2.0 * MARGIN).min(WIDE);
    (left >= NARROW).then_some(left)
}

/// The menu's column and the card: the cursor over them reads no tile.
type Covers<'w, 's> = Query<
    'w,
    's,
    (&'static ComputedNode, &'static UiGlobalTransform),
    Or<(With<TitleRoot>, With<PreviewRoot>, With<CoverRoot>)>,
>;

/// The card's root.
#[derive(Component)]
pub struct PreviewRoot;

fn showing(game: &Game, panels: &Panels, cover: &Cover) -> bool {
    game.on_menu(panels) && !cover.hides_the_island()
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
    cover: Res<Cover>,
    aim: Aim,
    covers: Covers,
) {
    if !game.on_menu(&panels) {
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
    preview.tile = hovered(&sim, &aim, &covers)
        .filter(|_| showing(&game, &panels, &cover))
        .filter(|_| preview.seed == Some(sim.world().seed()))
        .and_then(|index| {
            let campaign = sim.world().campaign()?;
            preview::tile(campaign.terrain(), index)
        });
}

fn hovered(sim: &Sim, aim: &Aim, covers: &Covers) -> Option<usize> {
    let physical = aim.on_paper()?;
    if covers
        .iter()
        .any(|(node, transform)| node.contains_point(*transform, physical))
    {
        return None;
    }
    ground_hit(sim.world().campaign()?.terrain(), aim.ray()?)
}

fn card(game: &Game, preview: &Preview, sim: &Sim, width: f32) -> Card {
    let mut lines = vec![(preview::HEADING.to_string(), 24.0, TEXT)];
    let Some(seed) = preview.seed else {
        lines.push((preview::INVALID.into(), 17.0, MUTED));
        return Card { lines, width };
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
    Card { lines, width }
}

/// The card at the right of the menu, drawn again when what it says changes.
#[allow(clippy::too_many_arguments)]
pub fn draw_preview(
    mut commands: Commands,
    font: Option<Res<UiFont>>,
    game: Res<Game>,
    panels: Res<Panels>,
    sim: Res<Sim>,
    cover: Res<Cover>,
    mut preview: ResMut<Preview>,
    roots: Query<Entity, With<PreviewRoot>>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    let window = windows.iter().next().map_or(f32::INFINITY, Window::width);
    let want = room(window)
        .filter(|_| showing(&game, &panels, &cover))
        .map(|width| card(&game, &preview, &sim, width));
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
                top: px(MARGIN),
                right: px(MARGIN),
                width: px(card.width),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_never_covers_the_menu() {
        for window in 300..2_000 {
            let window = window as f32;
            if let Some(width) = room(window) {
                assert!(window - MARGIN - width >= MENU_WIDTH + MARGIN, "{window}");
                assert!((NARROW..=WIDE).contains(&width));
            }
        }
        assert_eq!(room(1_280.0), Some(WIDE));
        assert!(room(800.0).is_some() && room(600.0).is_none());
    }
}
