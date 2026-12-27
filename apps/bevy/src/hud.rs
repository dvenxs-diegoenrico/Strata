//! The status line at the top of the screen and the time keys. The panels are in `panels`.
use bevy::prelude::*;

use crate::camera::{Orbit, Scale};
use crate::sim::{Sim, SimClock};

#[derive(Component)]
pub struct StatusLine;

/// The interface font, shared by the status line and the panels.
#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

/// The words on the status line. Pure, so the wording is tested without a window.
pub fn status(sim: &Sim, clock: &SimClock, scale: Scale) -> String {
    let calendar = sim.calendar();
    let speed = if clock.speed == 0 {
        "En pausa".to_string()
    } else {
        format!("Velocidad {}", clock.speed)
    };
    let era = sim
        .world()
        .campaign()
        .and_then(|c| c.current_era())
        .map_or(String::new(), |(_, label)| format!(" · {label}"));
    format!(
        "Año {:02} · Mes {:02} · Día {:02}{era} · {} habitantes · {} · {} · G guía",
        calendar.year + 1,
        calendar.month + 1,
        calendar.day_of_month + 1,
        sim.world().population(),
        scale.name(),
        speed
    )
}

/// The interface font (Atkinson Hyperlegible, OFL), the same the macroquad game used, so Spanish
/// accents render.
const FONT: &[u8] = include_bytes!("../../../assets/fonts/AtkinsonHyperlegible-Regular.ttf");

pub fn spawn_status(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let font = fonts.add(Font::from_bytes(FONT.to_vec()));
    commands.insert_resource(UiFont(font.clone()));
    commands.spawn((
        StatusLine,
        Text::new(""),
        TextFont {
            font: font.into(),
            font_size: FontSize::Px(19.0),
            ..default()
        },
        Node {
            position_type: PositionType::Absolute,
            top: px(14),
            left: px(16),
            ..default()
        },
    ));
}

pub fn update_status(
    sim: Res<Sim>,
    clock: Res<SimClock>,
    game: Res<crate::game::Game>,
    cameras: Query<&Orbit>,
    mut lines: Query<&mut Text, With<StatusLine>>,
) {
    let scale = cameras
        .iter()
        .next()
        .map_or(Scale::Region, |orbit| orbit.scale());
    // The lab has a year of its own.
    let text = if game.lab {
        String::new()
    } else {
        status(&sim, &clock, scale)
    };
    for mut line in &mut lines {
        if line.0 != text {
            line.0.clone_from(&text);
        }
    }
}

pub fn speed_keys(keys: Res<ButtonInput<KeyCode>>, mut clock: ResMut<SimClock>) {
    if keys.just_pressed(KeyCode::Space) {
        clock.toggle_pause();
    }
    for (key, speed) in [
        (KeyCode::Digit1, 1),
        (KeyCode::Digit2, 2),
        (KeyCode::Digit3, 3),
        (KeyCode::Digit4, 4),
    ] {
        if keys.just_pressed(key) {
            clock.set_speed(speed);
        }
    }
}
