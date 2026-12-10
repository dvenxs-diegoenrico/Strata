//! `cargo strata bevy`: the Bevy view of Strata (in progress, see docs/BEVY_PORT.md).
//!
//! `-- --captura archivo.png [--cuadros N] [--distancia D]` saves one frame and closes, so the
//! look can be checked without sitting at the game (also on a machine with no screen, via Xvfb).
//! It exits with code 3 when the frame comes out nearly blank, which is how a shader that failed
//! to compile shows up (the CI runs it on Linux with a software GPU).
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use strata_bevy::camera::Orbit;
use strata_bevy::look::LookPlugin;
use strata_bevy::StrataPlugin;

/// A frame where the 3D view failed is one flat color. The toon look uses few colors on purpose, so
/// the bar is low. Only the lower half counts, away from the status line, whose smooth text has
/// colors of its own.
const MIN_COLORS: usize = 4;

#[derive(Resource)]
struct Capture {
    path: PathBuf,
    frames: u32,
    distance: Option<f32>,
    /// Distinct colors in the saved frame, once it arrives.
    colors: Option<usize>,
}

fn main() -> AppExit {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Strata".into(),
            resolution: (1280, 864).into(),
            ..default()
        }),
        ..default()
    }))
    .add_plugins((StrataPlugin::default(), LookPlugin));
    match capture_from_args(std::env::args().skip(1).collect()) {
        Ok(Some(capture)) => {
            app.insert_resource(capture)
                .add_systems(Update, capture_frame);
        }
        Ok(None) => {}
        Err(message) => {
            eprintln!("Strata: {message}");
            std::process::exit(2);
        }
    }
    app.run()
}

fn capture_from_args(args: Vec<String>) -> Result<Option<Capture>, &'static str> {
    let mut capture = None::<Capture>;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let value = args.next().ok_or("falta el valor de una opción")?;
        match arg.as_str() {
            "--captura" => {
                capture = Some(Capture {
                    path: value.into(),
                    frames: 90,
                    distance: None,
                    colors: None,
                })
            }
            "--cuadros" | "--distancia" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                if arg == "--cuadros" {
                    target.frames = value.parse().map_err(|_| "--cuadros espera un número")?;
                } else {
                    target.distance =
                        Some(value.parse().map_err(|_| "--distancia espera un número")?);
                }
            }
            _ => return Err("opciones: --captura archivo.png [--cuadros N] [--distancia D]"),
        }
    }
    Ok(capture)
}

fn capture_frame(
    mut commands: Commands,
    mut capture: ResMut<Capture>,
    mut cameras: Query<&mut Orbit>,
    mut exit: MessageWriter<AppExit>,
    mut frame: Local<u32>,
) {
    *frame += 1;
    if let Some(distance) = capture.distance.take() {
        for mut orbit in &mut cameras {
            orbit.distance = distance;
        }
    }
    if *frame == capture.frames {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(capture.path.clone()))
            .observe(count_colors);
    }
    if *frame >= capture.frames + 30 {
        match capture.colors {
            Some(colors) if colors >= MIN_COLORS => {
                exit.write(AppExit::Success);
            }
            colors => {
                eprintln!(
                    "Strata: la captura salió casi lisa ({} colores): falló un shader o la vista no tiene nada que mostrar.",
                    colors.unwrap_or(0)
                );
                exit.write(AppExit::from_code(3));
            }
        }
    }
}

fn count_colors(captured: On<ScreenshotCaptured>, mut capture: ResMut<Capture>) {
    let image = &captured.image;
    let lower_half = (image.height() / 2 * image.width() * 4) as usize;
    let colors = image.data.as_ref().map_or(0, |data| {
        data[lower_half.min(data.len())..]
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| [pixel[0], pixel[1], pixel[2]])
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    });
    capture.colors = Some(colors);
}
