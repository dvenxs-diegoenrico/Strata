//! «Hoy en el pueblo»: from nightfall, a strip over the island with the longest way anything went
//! from hand to hand that day in the town under the eye. A press opens the day of whoever it ended
//! with, where each link can be opened. It only reads the plan.
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use bevy::window::PrimaryWindow;
use strata_panels::{day, Kind, View};

use crate::camera::Orbit;
use crate::game::{self, Game};
use crate::hud::UiFont;
use crate::openings::lamps;
use crate::panels::{Base, Panels};
use crate::people::Folk;
use crate::sim::{Sim, SimClock};

/// The strip is read again every so many minutes of the day.
const STEP: u16 = 30;

/// The row the strip sits in, taken down and drawn anew together.
#[derive(Component)]
struct Row;

/// The strip itself, and whose day a press on it opens.
#[derive(Component)]
struct Strip(usize);

#[allow(clippy::too_many_arguments)]
fn draw_strip(
    mut commands: Commands,
    sim: Res<Sim>,
    game: Res<Game>,
    panels: Res<Panels>,
    folk: Option<Res<Folk>>,
    clock: Res<SimClock>,
    font: Option<Res<UiFont>>,
    cameras: Query<&Orbit>,
    rows: Query<Entity, With<Row>>,
    mut drawn: Local<Option<(u32, u32, u16, usize)>>,
) {
    let world = sim.world();
    let covered = game.title.open
        || game.lab
        || game.founding
        || game.tour.is_some()
        || game.loading().is_some()
        || panels.is_open();
    let minute = clock.minute() / STEP * STEP;
    // The lived town the camera is over, once it is dark.
    let wanted = (|| {
        let campaign = world.campaign()?;
        let (folk, orbit) = (folk.as_ref()?, cameras.iter().next()?);
        if covered || !clock.living() || !lamps(world.month() % 12, minute) || minute < 720 {
            return None;
        }
        let far = |town: &usize| {
            folk.places
                .hall
                .get(*town)
                .copied()
                .flatten()
                .map_or(f32::MAX, |hall| {
                    (hall[0] - orbit.focus.x).hypot(hall[2] - orbit.focus.z)
                })
        };
        let town = *folk.lived.keys().min_by(|a, b| far(a).total_cmp(&far(b)))?;
        Some((sim.generation(), campaign.day(), minute, town))
    })();
    if wanted == *drawn {
        return;
    }
    *drawn = wanted;
    for row in &rows {
        commands.entity(row).despawn();
    }
    let Some((.., town)) = wanted else {
        return;
    };
    let told = folk
        .as_ref()
        .and_then(|folk| folk.lived.get(&town))
        .and_then(|lived| day::today(world, &lived.plan, minute));
    let Some((line, last)) = told else {
        return;
    };
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: px(72),
            width: percent(100),
            justify_content: JustifyContent::Center,
            padding: UiRect::horizontal(px(12)),
            ..default()
        })
        .insert(Row)
        .with_children(|row| {
            row.spawn((
                Strip(last),
                Base(game::PANEL),
                Node {
                    max_width: px(720),
                    padding: UiRect::axes(px(14), px(9)),
                    border: UiRect::all(px(1)),
                    ..default()
                },
                BackgroundColor(game::PANEL),
                BorderColor::all(game::EDGE),
                children![game::words(&font, &line, 16.0, game::TEXT)],
            ));
        });
}

/// A press on the strip opens that day, and does not reach the island behind.
fn press_strip(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    strips: Query<(&Strip, &ComputedNode, &UiGlobalTransform)>,
    sim: Res<Sim>,
    mut panels: ResMut<Panels>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let cursor = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position);
    let Some(at) = cursor else {
        return;
    };
    let hit = strips
        .iter()
        .find(|(_, node, transform)| node.contains_point(**transform, at));
    let Some((&Strip(who), ..)) = hit else {
        return;
    };
    let Some(person) = sim.world().try_person(who) else {
        return;
    };
    buttons.clear_just_pressed(MouseButton::Left);
    let mut view = View::new(Kind::Day, person.town);
    view.open = Some(who);
    panels.view = Some(view);
}

pub struct TodayPlugin;

impl Plugin for TodayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_strip)
            .add_systems(PreUpdate, press_strip.after(bevy::input::InputSystems));
    }
}
