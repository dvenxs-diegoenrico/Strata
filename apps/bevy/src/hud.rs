//! The status line at the top of the screen, the time keys and the time buttons. The panels are in
//! `panels`.
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::{Orbit, Scale};
use crate::game::{self, Game};
use crate::panels::{Base, Panels};
use crate::sim::{Sim, SimClock, LIVING};
use strata_sim::demo_world::TOWN_NAMES;

#[derive(Component)]
pub struct StatusLine;

/// Which color is whose, under the time button, while the map colors the land.
#[derive(Component)]
pub struct Legend;

/// The interface font, shared by the status line and the panels.
#[derive(Resource, Clone)]
pub struct UiFont(pub Handle<Font>);

/// The words on the status line. Pure, so the wording is tested without a window.
pub fn status(sim: &Sim, clock: &SimClock, scale: Scale) -> String {
    let calendar = sim.calendar();
    let speed = if clock.speed == 0 {
        "En pausa".to_string()
    } else if clock.speed == LIVING {
        // The one speed slow enough for the hour to be read.
        let minute = clock.minute();
        format!("Vivir el día · {:02}:{:02}", minute / 60, minute % 60)
    } else {
        format!("Velocidad {}", clock.speed)
    };
    let era = sim
        .world()
        .campaign()
        .and_then(|c| c.current_era())
        .map_or(String::new(), |(_, label)| format!(" · {label}"));
    let cradle = sim.world().expecting().map_or(String::new(), |life| {
        format!(" · Esperando a nacer en {}", TOWN_NAMES[life.town])
    });
    format!(
        "Año {:02} · Mes {:02} · Día {:02}{era}{cradle} · {} habitantes · {} · {} · G guía",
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
    let line = |top| {
        (
            Text::new(""),
            TextFont {
                font: font.clone().into(),
                font_size: FontSize::Px(19.0),
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                top: px(top),
                left: px(16),
                padding: UiRect::axes(px(8), px(3)),
                ..default()
            },
            // Over snow or a pale sky bare words cannot be read. Nothing to say, no strip.
            BackgroundColor(crate::theme::VEIL),
            TextColor(crate::theme::TEXT),
            Visibility::Hidden,
        )
    };
    commands.spawn((StatusLine, line(9)));
    commands.spawn((Legend, line(104)));
}

fn shown_if(any: bool) -> Visibility {
    if any {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// The legend shows where the time button does: with the island in sight.
pub fn update_legend(
    game: Res<Game>,
    panels: Res<Panels>,
    clock: Res<SimClock>,
    map: Res<crate::deeds::MapBy>,
    sim: Res<Sim>,
    mut lines: Query<(&mut Text, &mut Visibility), With<Legend>>,
) {
    let owned = sim.world().campaign().is_some_and(|c| c.holdings_enabled());
    let seen = owned && time_label(&game, &panels, &clock).is_some();
    let text = if seen { map.legend() } else { "" };
    for (mut line, mut sight) in &mut lines {
        if line.0 != text {
            *sight = shown_if(!text.is_empty());
            line.0 = text.to_string();
        }
    }
}

pub fn update_status(
    sim: Res<Sim>,
    clock: Res<SimClock>,
    game: Res<crate::game::Game>,
    cameras: Query<&Orbit>,
    mut lines: Query<(&mut Text, &mut Visibility), With<StatusLine>>,
) {
    let scale = cameras
        .iter()
        .next()
        .map_or(Scale::Region, |orbit| orbit.scale());
    // The lab has a year of its own, and beside the menu there may be another island.
    let text = if game.lab || game.title.open {
        String::new()
    } else {
        status(&sim, &clock, scale)
    };
    for (mut line, mut sight) in &mut lines {
        if line.0 != text {
            *sight = shown_if(!text.is_empty());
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
        // The slow one stands apart from the four that hurry.
        (KeyCode::Digit0, LIVING),
    ] {
        if keys.just_pressed(key) {
            clock.set_speed(speed);
        }
    }
}

/// The button under the status line that stops the days and lets them go on, for whoever plays
/// without a keyboard.
#[derive(Component)]
pub struct TimeButton;

/// What the button says; `None` while there is no time to stop or something covers the island.
pub fn time_label(game: &Game, panels: &Panels, clock: &SimClock) -> Option<&'static str> {
    // A scene of the followed life takes the island's place, panel at the side or not.
    let covered = panels.staged || (panels.is_open() && !panels.docked());
    if game.lab || game.title.open || game.welcoming() || game.founding || covered {
        return None;
    }
    if game.loading().is_some() {
        return None;
    }
    Some(if clock.speed == 0 { "Seguir" } else { "Pausar" })
}

/// The button beside the time button, which goes into the slow day and back out of it: the keys
/// `0` and `1` for whoever plays without a keyboard.
#[derive(Component)]
pub struct DayButton;

/// What that one says, wherever the time button shows.
pub fn day_label(game: &Game, panels: &Panels, clock: &SimClock) -> Option<&'static str> {
    time_label(game, panels, clock)?;
    Some(if clock.living() {
        "Tiempo normal"
    } else {
        "Vivir el día"
    })
}

/// The two buttons side by side, under the status line.
#[derive(Component)]
pub struct TimeBar;

/// Draws the buttons again when what they say changes.
pub fn draw_time(
    mut commands: Commands,
    game: Res<Game>,
    panels: Res<Panels>,
    clock: Res<SimClock>,
    font: Option<Res<UiFont>>,
    bars: Query<Entity, With<TimeBar>>,
    mut drawn: Local<Option<[&'static str; 2]>>,
) {
    let time = time_label(&game, &panels, &clock);
    let want = time.and_then(|time| Some([time, day_label(&game, &panels, &clock)?]));
    if want == *drawn {
        return;
    }
    *drawn = want;
    for bar in &bars {
        commands.entity(bar).despawn();
    }
    let Some([time, day]) = want else {
        return;
    };
    let font = font.map(|font| font.0.clone()).unwrap_or_default();
    let button = |label: &'static str| {
        (
            Base(game::PANEL),
            Node {
                padding: UiRect::axes(px(16), px(11)),
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor(game::PANEL),
            BorderColor::all(game::EDGE),
            children![game::words(&font, label, 19.0, game::TEXT)],
        )
    };
    commands.spawn((
        TimeBar,
        Node {
            position_type: PositionType::Absolute,
            top: px(46),
            left: px(16),
            column_gap: px(8),
            ..default()
        },
        children![(TimeButton, button(time)), (DayButton, button(day))],
    ));
}

type Drawn<'a> = (&'a ComputedNode, &'a UiGlobalTransform);

/// A press on either button. With a decision waiting, going on brings its sheet back.
pub fn press_time(
    mut buttons: ResMut<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    time: Query<Drawn, With<TimeButton>>,
    day: Query<Drawn, With<DayButton>>,
    mut clock: ResMut<SimClock>,
) {
    if !buttons.just_pressed(MouseButton::Left) {
        return;
    }
    let Some(cursor) = windows
        .iter()
        .next()
        .and_then(Window::physical_cursor_position)
    else {
        return;
    };
    let on = |(node, transform): Drawn| node.contains_point(*transform, cursor);
    if time.iter().any(on) {
        buttons.clear_just_pressed(MouseButton::Left);
        clock.toggle_pause();
    } else if day.iter().any(on) {
        buttons.clear_just_pressed(MouseButton::Left);
        let next = if clock.living() { 1 } else { LIVING };
        clock.set_speed(next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_button_leaves_room_for_a_scene() {
        let mut game = Game::new(1, false);
        game.tour = None;
        let clock = SimClock::default();
        let mut panels = Panels::default();
        assert_eq!(time_label(&game, &panels, &clock), Some("Pausar"));
        assert_eq!(day_label(&game, &panels, &clock), Some("Vivir el día"));
        panels.staged = true;
        assert_eq!(time_label(&game, &panels, &clock), None);
        assert_eq!(day_label(&game, &panels, &clock), None);
    }

    #[test]
    fn the_slow_day_says_its_hour_and_how_to_leave_it() {
        let mut game = Game::new(1, false);
        game.tour = None;
        let panels = Panels::default();
        let sim = Sim::new(7);
        let mut clock = SimClock::default();
        let line = |clock: &SimClock| status(&sim, clock, Scale::Region);
        assert!(
            line(&clock).contains(" · Velocidad 1 · "),
            "{}",
            line(&clock)
        );
        clock.set_speed(4);
        assert!(
            line(&clock).contains(" · Velocidad 4 · "),
            "{}",
            line(&clock)
        );
        clock.set_speed(LIVING);
        assert!(
            line(&clock).contains(" · Vivir el día · 06:00 · "),
            "{}",
            line(&clock)
        );
        assert_eq!(day_label(&game, &panels, &clock), Some("Tiempo normal"));
        clock.hour = 19.76;
        assert!(
            line(&clock).contains("Vivir el día · 19:45"),
            "{}",
            line(&clock)
        );
        clock.hour = 24.0;
        assert!(
            line(&clock).contains("Vivir el día · 23:59"),
            "{}",
            line(&clock)
        );
        // Stopped in the middle of it, it is still that day one comes back to.
        clock.toggle_pause();
        assert!(line(&clock).contains(" · En pausa · "), "{}", line(&clock));
        assert_eq!(time_label(&game, &panels, &clock), Some("Seguir"));
        assert_eq!(day_label(&game, &panels, &clock), Some("Tiempo normal"));
        clock.set_speed(2);
        assert_eq!(day_label(&game, &panels, &clock), Some("Vivir el día"));
    }
}
