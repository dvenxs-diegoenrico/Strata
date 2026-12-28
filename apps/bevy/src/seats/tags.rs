//! Names under the people of a scene: who each one is, hung from their place as the camera moves.
use bevy::prelude::*;

use super::{on_stage, Stage};
use crate::camera::Orbit;
use crate::catalog;
use crate::hud::UiFont;
use crate::look::PixelView;
use crate::scenery::Point;

const WIDTH: f32 = 160.0;

/// A name on the stage, and the point of the scene it hangs from.
#[derive(Component)]
pub struct Tag(Point);

/// Keeps a label for each name of the scene that is on.
pub(super) fn write(
    mut commands: Commands,
    stage: Res<Stage>,
    font: Option<Res<UiFont>>,
    tags: Query<Entity, With<Tag>>,
    mut shown: Local<Vec<(Point, String)>>,
) {
    let set = stage.set.as_ref().filter(|_| stage.open);
    let wanted = set.map_or(&[][..], |set| &set.names[..]);
    if *shown == wanted {
        return;
    }
    for tag in &tags {
        commands.entity(tag).despawn();
    }
    *shown = wanted.to_vec();
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    for (at, words) in &*shown {
        let (name, more) = words.split_once('\n').unwrap_or((words, ""));
        let line = |text: &str, size: f32, color: Color| {
            (
                Text::new(text),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(size),
                    ..default()
                },
                TextColor(color),
            )
        };
        commands.spawn((
            Tag(*at),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: px(WIDTH),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![(
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(6), px(2)),
                    ..default()
                },
                BackgroundColor(Color::srgba_u8(24, 36, 35, 205)),
                children![
                    line(name, 13.0, Color::srgb_u8(244, 235, 207)),
                    line(more, 11.0, Color::srgb_u8(240, 190, 103)),
                ],
            )],
        ));
    }
}

/// Hangs each name from its place, unless that is under the panel or the menu.
pub(super) fn place(
    view: Option<Res<PixelView>>,
    stage: Res<Stage>,
    windows: Query<&Window>,
    cameras: Query<(&Transform, &Projection), With<Orbit>>,
    mut tags: Query<(&Tag, &mut Node, &mut Visibility)>,
) {
    let (Some(view), Ok((camera, Projection::Perspective(lens)))) = (view, cameras.single()) else {
        return;
    };
    let frame = stage.frame();
    let least = if frame.left > 0.0 {
        frame.left + WIDTH / 2.0
    } else {
        f32::MIN
    };
    let most = windows.iter().next().map_or(f32::MAX, Window::width) - frame.right;
    for (tag, mut node, mut visibility) in &mut tags {
        let point = on_stage(tag.0, 0.0, 1.0).translation;
        let spot = catalog::on_screen(camera, lens.fov, view.grid, point);
        match spot.filter(|at| at.x < most && at.x > least) {
            Some(at) => {
                node.left = px(at.x - WIDTH / 2.0);
                node.top = px(at.y);
                *visibility = Visibility::Inherited;
            }
            None => *visibility = Visibility::Hidden,
        }
    }
}
