// En Windows, el juego empaquetado abre sin consola.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! `cargo strata bevy`: the Bevy view of Strata (in progress, see docs/BEVY_PORT.md).
//!
//! `-- --captura archivo.png [--cuadros N] [--distancia D] [--pueblo P] [--dias N]` saves one
//! frame and closes, so the look can be checked without sitting at the game (also on a machine
//! with no screen, via Xvfb). `--pueblo` centres the camera on a town (1 to 5) and `--dias` lets
//! the world live that many days first, to see another season. `--panel` opens a panel
//! (cronica, historias, linaje, censo, gobierno, guia, vida, decretos, abasto, fundar, obras or
//! inspector) over the view before the frame is saved; for `vida` the capture first follows the
//! island's first adult, `fundar` picks the first site for Puerto and `obras` founds it there. `--menu si`
//! shows the start menu and `--inicio si` the guide's welcome. Without `--captura` the game opens
//! on the start menu.
//! `--decisiones` starts games where the life you follow plans each year and is asked when it is
//! tempted, could marry, or a seat of its trade is to be filled (off by default); with it a
//! capture's `--panel` also takes `anio`, `momento` and `ascenso`.
//! `--gobierno` starts games where each town shares out its hands and someone is at the head of each
//! post (off by default); with it a capture's `--panel` also takes `brazos`.
//! `--talleres` starts games where flour, bread and beer are made by somebody: homes, neighbours and
//! then the town's workshops (off by default); with it a capture's `--panel` also takes `talleres`.
//! It exits with code 3 when the frame comes out nearly blank, which is how a shader that failed
//! to compile shows up (the CI runs it on Linux with a software GPU).
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use strata_bevy::camera::Orbit;
use strata_bevy::catalog::{CatalogPlugin, Step, View};
use strata_bevy::chunks;
use strata_bevy::crisis::{CrisisPlugin, Preview, Signs};
use strata_bevy::dressing::DressingPlugin;
use strata_bevy::game::Game;
use strata_bevy::hd2d::{Hd2dPlugin, HdLook};
use strata_bevy::lab::{Bench, Islands, LabPlugin};
use strata_bevy::life::LifePlugin;
use strata_bevy::look::LookPlugin;
use strata_bevy::names::NamesPlugin;
use strata_bevy::panels::Panels;
use strata_bevy::relief;
use strata_bevy::seats::{self, SeatsPlugin};
use strata_bevy::sim::{first_adult, Sim};
use strata_bevy::sound::{SoundPlugin, SpeakersPlugin};
use strata_bevy::touch::TouchPlugin;
use strata_bevy::wild::WildPlugin;
use strata_bevy::yard::{self, Yard, YardPlugin};
use strata_bevy::StrataPlugin;
use strata_panels::menu::Order;
use strata_panels::tutorial::Stage;
use strata_panels::{Command, Kind};

/// A frame where the 3D view failed is one flat color. The toon look uses few colors on purpose, so
/// the bar is low. Only the lower half counts, away from the status line, whose smooth text has
/// colors of its own.
const MIN_COLORS: usize = 4;
/// The frame where `--panel obras` founds Puerto.
const FOUND_FRAME: u32 = 10;

#[derive(Resource)]
struct Capture {
    path: PathBuf,
    frames: u32,
    distance: Option<f32>,
    /// How far to look up, in degrees (`--mirar`), and turned to where (`--rumbo`).
    lift: f32,
    heading: Option<f32>,
    town: Option<usize>,
    days: u32,
    /// Days to skip once the view has looked at the island: what happens in them is seen
    /// to happen, like a market that the town gains and raises (`--luego`).
    then: u32,
    /// Play with town charters on, so a crowded town's hamlet becomes a town (`--fueros si`).
    charters: bool,
    /// Look at this tile of the island instead of a town (`--casilla`).
    tile: Option<usize>,
    panel: Option<Kind>,
    /// Live on until the followed life is asked this (`--panel anio` or `momento`).
    ask: Option<Ask>,
    /// Open the government on who runs what (`--panel brazos`).
    hands: bool,
    /// Show the homes that expect a child (`--panel cuna`, with `--decisiones`).
    cradles: bool,
    /// Open the government on the way from the field to the table (`--panel talleres`).
    goods: bool,
    /// For `--panel obras`: found Puerto on its first site before opening the planner.
    found: bool,
    /// Show the start menu, or the guide's welcome, in the frame.
    menu: bool,
    welcome: bool,
    /// Distinct colors in the saved frame, once it arrives.
    colors: Option<usize>,
    /// The HD-2D post pass (`--hd no` leaves it off, to compare).
    hd: bool,
    /// Hour the sky is held at (`--hora`).
    hour: f32,
    /// Materials without the pass, as the catalog is shown (`--hd no` drops them too).
    finishes: bool,
    /// Show a group of the model kit on a plate instead of the island (`--catalogo`).
    catalog: Option<View>,
    /// Save this many drawings of the catalog's animation loop, one file each (`--animar`).
    animate: u32,
    /// Show every crisis sign in every town, to see the models in place (`--crisis si`).
    crisis: bool,
    /// Show every working building in every town, to see the models in place (`--oficios si`).
    trades: bool,
    /// Start loading the saved game, to show the sheet of a load under way.
    load: bool,
    /// Show this scene of the followed life with `--panel vida`, or of the family with
    /// `--panel linaje` or a town with `--panel gobierno` (`--escena`).
    scene: Option<seats::Act>,
    /// Show the lab: its questions (0), or an experiment with this many of them (`--laboratorio`).
    lab: Option<LabShot>,
}

/// The lab as a capture shows it: how many questions, the town seen up close and the years its
/// islands have already lived.
#[derive(Clone, Copy, Debug, Default)]
struct LabShot {
    asked: usize,
    town: Option<usize>,
    year: u32,
}

impl LabShot {
    /// `0` (the questions; `0:3` with three of them chosen), `3`, `3:0` (town 0 up
    /// close) or `3:0:5` (after five years); `3::5` keeps all the islands.
    fn read(value: &str) -> Option<Self> {
        let mut parts = value.split(':');
        let asked = parts.next()?.parse().ok()?;
        let town = match parts.next() {
            None | Some("") => None,
            Some(town) => Some(town.parse().ok()?),
        };
        let year = match parts.next() {
            None => 0,
            Some(year) => year.parse().ok()?,
        };
        let known = asked <= strata_panels::lab::MAX_QUESTIONS && year < 25;
        known.then_some(Self { asked, town, year })
    }
}

/// What a capture waits to be asked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    Year,
    Moment,
    Promotion,
    /// A first trade, after a childhood beside a parent at work (`--panel oficio`, `--decisiones`).
    Trade,
}

fn main() -> AppExit {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut given = |flag: &str| {
        let before = args.len();
        args.retain(|arg| arg != flag);
        args.len() < before
    };
    let (choices, govern) = (given("--decisiones"), given("--gobierno"));
    let goods = given("--talleres");
    let capture = match capture_from_args(args) {
        Ok(Some(capture)) if (capture.ask.is_some() || capture.cradles) && !choices => {
            eprintln!("Strata: --panel cuna, anio, momento y ascenso van con --decisiones");
            std::process::exit(2);
        }
        Ok(Some(capture)) if capture.hands && !govern => {
            eprintln!("Strata: --panel brazos va con --gobierno");
            std::process::exit(2);
        }
        Ok(Some(capture)) if capture.goods && !goods => {
            eprintln!("Strata: --panel talleres va con --talleres");
            std::process::exit(2);
        }
        Ok(capture) => capture,
        Err(message) => {
            eprintln!("Strata: {message}");
            std::process::exit(2);
        }
    };
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: "Strata".into(),
            resolution: (1280, 864).into(),
            // On the web the game draws into the page's canvas and fills it (apps/bevy/web/index.html).
            canvas: cfg!(target_arch = "wasm32").then(|| "#strata".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            ..default()
        }),
        ..default()
    }))
    .add_plugins((
        StrataPlugin {
            title: capture.is_none(),
            choices,
            govern,
            goods,
            ..default()
        },
        LookPlugin,
        Hd2dPlugin,
        CrisisPlugin,
        YardPlugin,
        LifePlugin,
        DressingPlugin,
        WildPlugin,
        NamesPlugin,
        LabPlugin,
        SeatsPlugin,
        TouchPlugin,
    ));
    if let Some(capture) = capture {
        if capture.crisis {
            app.insert_resource(Preview(Some(Signs::EVERY)));
        }
        if capture.trades {
            app.insert_resource(yard::Preview(Some(Yard::FULL)));
        }
        if let Some(view) = capture.catalog {
            app.add_plugins(CatalogPlugin(view));
        }
        app.insert_resource(HdLook {
            enabled: capture.hd,
            finishes: capture.finishes,
            ..default()
        })
        .insert_resource(strata_bevy::sky::SkyClock::held_at(capture.hour))
        .insert_resource(capture)
        .add_systems(Update, capture_frame);
    } else {
        app.add_plugins((SoundPlugin, SpeakersPlugin));
    }
    app.run()
}

/// Frames between two drawings of a saved animation: time for the plate to be drawn again.
const DRAWING_FRAMES: u32 = 6;

/// `vista.png` as `vista_03.png`, for the drawings of an animation.
fn numbered(path: &std::path::Path, drawing: u32) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("captura");
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("png");
    path.with_file_name(format!("{stem}_{drawing:02}.{extension}"))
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
                    lift: 0.0,
                    heading: None,
                    town: None,
                    days: 0,
                    then: 0,
                    charters: false,
                    tile: None,
                    panel: None,
                    ask: None,
                    hands: false,
                    cradles: false,
                    goods: false,
                    menu: false,
                    found: false,
                    welcome: false,
                    colors: None,
                    hd: true,
                    hour: 10.0,
                    finishes: true,
                    catalog: None,
                    animate: 0,
                    crisis: false,
                    trades: false,
                    load: false,
                    scene: None,
                    lab: None,
                })
            }
            "--panel" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.ask = match value.as_str() {
                    "anio" => Some(Ask::Year),
                    "momento" => Some(Ask::Moment),
                    "ascenso" => Some(Ask::Promotion),
                    "oficio" => Some(Ask::Trade),
                    _ => None,
                };
                if target.ask.is_some() {
                    continue;
                }
                target.panel = Some(match value.as_str() {
                    "cronica" => Kind::Chronicle,
                    "historias" => Kind::Stories,
                    "linaje" => Kind::Lineage,
                    "censo" => Kind::Census,
                    "gobierno" => Kind::Government,
                    "brazos" => {
                        target.hands = true;
                        Kind::Government
                    }
                    "talleres" => {
                        target.goods = true;
                        Kind::Government
                    }
                    "guia" => Kind::Guide,
                    "vida" => Kind::Life,
                    "cuna" => {
                        target.cradles = true;
                        Kind::Life
                    }
                    "decretos" => Kind::Decrees,
                    "abasto" => Kind::Supply,
                    "fundar" => {
                        target.found = false;
                        Kind::Works
                    }
                    "obras" => {
                        target.found = true;
                        Kind::Works
                    }
                    "inspector" => Kind::Inspector,
                    _ => {
                        return Err(
                            "--panel: cronica, historias, linaje, censo, gobierno, guia, vida, decretos, abasto, fundar, obras, inspector, brazos, talleres, cuna, oficio, anio, ascenso o momento",
                        )
                    }
                });
            }
            "--catalogo" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.catalog = Some(View::from_key(&value).ok_or(
                    "--catalogo: personajes, poses, naturaleza, edificios, herramientas, objetos, desastres, terrenos, animales, edades, parajes, tecnicas, eras, enseres, origenes, internet, automatizacion, atuendos, procesos o escala",
                )?);
                // The models are judged flat: no blur, vignette or cloud shade unless asked for.
                target.hd = false;
            }
            "--pagina" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let page = value
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n >= 1)
                    .ok_or("--pagina espera un número desde 1")?;
                target.catalog = match target.catalog {
                    Some(View::Group(group)) | Some(View::Page(group, _)) => {
                        Some(View::Page(group, page - 1))
                    }
                    _ => return Err("--pagina va después de --catalogo con un grupo"),
                };
            }
            "--hd" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.hd = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--hd espera si o no"),
                };
                target.finishes = target.hd;
            }
            "--menu" | "--inicio" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let on = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--menu y --inicio esperan si o no"),
                };
                if arg == "--menu" {
                    target.menu = on;
                } else {
                    target.welcome = on;
                }
            }
            "--laboratorio" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.lab = Some(
                    LabShot::read(&value)
                        .ok_or("--laboratorio espera preguntas[:pueblo[:año]], como 3 o 3:0:5")?,
                );
            }
            "--escena" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.scene = Some(
                    seats::Act::from_key(&value)
                        .ok_or("--escena: casa, campo, boda… de una vida; ladera, retrato, casas… de una familia; sala, calle, granero… de un pueblo (seats::*::Scene::key)")?,
                );
            }
            "--obra" | "--desgaste" => {
                capture.as_ref().ok_or("usa --captura antes")?;
                let most = if arg == "--obra" { 8 } else { 3 };
                let n = value
                    .parse::<u8>()
                    .ok()
                    .filter(|n| *n <= most)
                    .ok_or("--obra espera de 0 a 8 y --desgaste de 0 a 3")?;
                if arg == "--obra" {
                    strata_bevy::kit::stages::preview_part(n);
                } else {
                    strata_bevy::kit::stages::preview_wear(n);
                }
            }
            "--era" => {
                capture.as_ref().ok_or("usa --captura antes")?;
                let look = value
                    .parse::<u8>()
                    .ok()
                    .filter(|look| (1..=7).contains(look))
                    .ok_or("--era espera de 1 (Orígenes) a 7 (Horizonte): el aspecto de esa era")?;
                strata_bevy::scenery::preview_look(look - 1);
            }
            "--crisis" | "--oficios" | "--cargar" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let on = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--crisis, --oficios y --cargar esperan si o no"),
                };
                match arg.as_str() {
                    "--crisis" => target.crisis = on,
                    "--oficios" => target.trades = on,
                    _ => target.load = on,
                }
            }
            "--animar" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.animate = value
                    .parse::<u32>()
                    .ok()
                    .filter(|count| (1..=48).contains(count))
                    .ok_or("--animar espera cuántos dibujos guardar, de 1 a 48")?;
            }
            "--casilla" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.tile = Some(value.parse().map_err(|_| "--casilla espera un número")?);
            }
            "--hora" | "--mirar" | "--rumbo" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let n = value
                    .parse::<f32>()
                    .ok()
                    .filter(|n| n.is_finite())
                    .ok_or("--hora, --mirar y --rumbo esperan un número")?;
                match arg.as_str() {
                    "--hora" => target.hour = n,
                    "--mirar" => target.lift = n.clamp(0.0, 100.0),
                    _ => target.heading = Some(n),
                }
            }
            "--fueros" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.charters = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--fueros espera si o no"),
                };
            }
            "--cuadros" | "--distancia" | "--pueblo" | "--dias" | "--luego" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let number = |message| value.parse::<u32>().map_err(|_| message);
                match arg.as_str() {
                    "--cuadros" => target.frames = number("--cuadros espera un número")?,
                    "--pueblo" => {
                        let town = number("--pueblo espera un número desde el 1")?;
                        target.town = Some(town.checked_sub(1).ok_or("--pueblo empieza en 1")? as usize);
                    }
                    "--dias" => target.days = number("--dias espera un número")?,
                    "--luego" => target.then = number("--luego espera un número")?,
                    _ => {
                        target.distance =
                            Some(value.parse().map_err(|_| "--distancia espera un número")?)
                    }
                }
            }
            _ => {
                return Err(
                    "opciones: [--decisiones] [--gobierno] [--talleres] --captura archivo.png [--cuadros N] [--distancia D] [--pueblo P] [--dias N] [--panel P] [--escena E] [--menu si] [--inicio si] [--hd no] [--catalogo G] [--pagina N] [--animar N] [--crisis si] [--oficios si] [--cargar si] [--era 1-7] [--obra 0-8] [--desgaste 0-3] [--luego N] [--fueros si] [--casilla N] [--hora H] [--mirar G] [--rumbo G]",
                )
            }
        }
    }
    Ok(capture)
}

/// Opens the lab with its first questions already on the table.
fn show_lab(commands: &mut Commands, shot: LabShot) {
    use strata_panels::lab::{Lab, Press, Question, Speed, View};
    let mut lab = Lab::new(strata_bevy::SEED, default(), false);
    let chosen = match shot.asked {
        0 => shot.town.unwrap_or(0),
        asked => asked,
    };
    for question in Question::all().into_iter().take(chosen) {
        lab.press(Press::Ask(question), 0);
    }
    lab.press(Press::Years(25), 0);
    let mut bench = Bench::default();
    if shot.asked > 0 {
        lab.press(Press::Start, 0);
        let mut islands = Islands::new(&lab);
        while islands.year() < shot.year {
            bench.note(islands.live(Speed::Skip, 0.0));
        }
        bench.islands = Some(islands);
        // The camera only goes to the news from a town: a capture of all the islands keeps them.
        lab.follow = shot.town.is_some();
        if let Some(town) = shot.town {
            lab.press(Press::Look(View::Town(town)), 0);
        }
    }
    bench.lab = Some(lab);
    commands.insert_resource(bench);
}

#[allow(clippy::too_many_arguments)]
fn capture_frame(
    mut commands: Commands,
    mut capture: ResMut<Capture>,
    mut sim: ResMut<Sim>,
    mut panels: ResMut<Panels>,
    mut game: ResMut<Game>,
    mut cameras: Query<&mut Orbit>,
    mut exit: MessageWriter<AppExit>,
    mut step: Option<ResMut<Step>>,
    mut stage: ResMut<seats::Stage>,
    island: Option<Res<chunks::Island>>,
    mut frame: Local<u32>,
) {
    *frame += 1;
    // The picture waits for what is still being drawn behind the scenes (`chunks`).
    if *frame + 3 == capture.frames && island.is_some_and(|island| !island.is_done()) {
        *frame -= 1;
    }
    if std::mem::take(&mut capture.charters) {
        let options = strata_sim::campaign::CampaignOptions {
            charters: true,
            ..strata_sim::campaign::CampaignOptions::GAME
        };
        let seed = sim.world().seed();
        sim.replace(strata_sim::demo_world::World::new_seeded_campaign(
            seed,
            strata_bevy::sim::FOUNDERS,
            strata_sim::campaign::Difficulty::Gentle,
            options,
        ));
    }
    if capture.days > 0 {
        sim.skip_days(std::mem::take(&mut capture.days));
    }
    // A few frames on, when everything has been drawn once, the rest of the days go by.
    if *frame == FOUND_FRAME + 4 && capture.then > 0 {
        sim.skip_days(std::mem::take(&mut capture.then));
    }
    // Founding builds a new camera, so the view is set again until it stands.
    let setting_view = *frame <= FOUND_FRAME + 2;
    if setting_view {
        for mut orbit in &mut cameras {
            orbit.lift = capture.lift.to_radians();
            // Degrees from north towards the east, as a compass reads.
            if let Some(heading) = capture.heading {
                orbit.yaw = -heading.to_radians();
            }
        }
    }
    if let Some(distance) = capture.distance.filter(|_| setting_view) {
        for mut orbit in &mut cameras {
            orbit.distance = distance;
        }
    }
    if *frame > FOUND_FRAME + 2 && std::mem::take(&mut capture.load) {
        game.carry_out(Order::Load, &mut sim, &mut panels, 0.0);
    }
    if let Some(shot) = capture.lab.filter(|_| *frame == FOUND_FRAME) {
        game.title.open = true;
        show_lab(&mut commands, shot);
        game.lab = true;
    }
    if std::mem::take(&mut capture.menu) {
        game.title.open = true;
    }
    if std::mem::take(&mut capture.welcome) {
        game.tour = Some(Stage::Welcome);
    }
    if let Some(scene) = capture.scene.take() {
        stage.only = Some(scene);
    }
    if let Some(ask) = capture.ask.take() {
        live_until(&mut sim, ask);
    }
    if let Some(kind) = capture.panel.take() {
        if kind == Kind::Life && !capture.cradles {
            if let Some(person) = first_adult(sim.world()) {
                // A capture only shows the panel; a person who can't be followed shows it empty.
                let _ = Command::Follow(person).run(sim.world_mut());
            }
        }
        let mut site = None;
        if kind == Kind::Works {
            site = sim.world().campaign().and_then(|campaign| {
                strata_panels::settlement::sites(campaign, strata_sim::campaign::WorkKind::Farm)
                    .first()
                    .copied()
            });
            // As in a new game, the clock waits while Puerto has no site.
            game.founding = site.is_some();
            if capture.found {
                site = None;
            }
        }
        panels.toggle(kind, capture.town.unwrap_or(0));
        if let Some(view) = panels.view.as_mut() {
            view.open = site;
            view.rule = capture.hands.then(Default::default);
            view.draft.cradles = capture.cradles;
            view.goods = capture.goods;
        }
    }
    // Founding rebuilds the island, which the first frames can't take yet, so `obras` founds
    // Puerto a few frames in, on the first site, while the clock still waits.
    if *frame == FOUND_FRAME && std::mem::take(&mut capture.found) {
        let site = sim.world().campaign().and_then(|campaign| {
            strata_panels::settlement::sites(campaign, strata_sim::campaign::WorkKind::Farm)
                .first()
                .copied()
        });
        if let Some(tile) = site {
            if Command::Found(tile).run(sim.world_mut()).is_ok() {
                sim.founded();
            }
        }
        game.founding = false;
    }
    if let Some(town) = capture.town.filter(|_| setting_view) {
        if let Some(focus) = sim.town_point(town) {
            for mut orbit in &mut cameras {
                orbit.focus = focus;
            }
        }
    }
    if let Some(tile) = capture.tile.filter(|_| setting_view) {
        let terrain = sim.world().campaign().map(|campaign| campaign.terrain());
        if let Some(terrain) = terrain.filter(|terrain| tile < terrain.tiles.len()) {
            let [x, z] = relief::center(terrain, tile % terrain.width, tile / terrain.width);
            for mut orbit in &mut cameras {
                orbit.focus = Vec3::new(x, relief::height(terrain, tile), z);
            }
        }
    }
    // An animation is saved one drawing at a time: set the step, give the plate a few frames to
    // be drawn again, save `nombre_00.png`, and on to the next.
    let drawings = capture.animate.max(1);
    let last = capture.frames + (drawings - 1) * DRAWING_FRAMES;
    if capture.animate > 0 && *frame >= capture.frames.saturating_sub(DRAWING_FRAMES) {
        let ahead = *frame + DRAWING_FRAMES - capture.frames;
        if ahead.is_multiple_of(DRAWING_FRAMES) && ahead / DRAWING_FRAMES < drawings {
            if let Some(step) = step.as_mut() {
                step.0 = Some(ahead / DRAWING_FRAMES);
            }
        }
    }
    if *frame >= capture.frames
        && *frame <= last
        && (*frame - capture.frames).is_multiple_of(DRAWING_FRAMES)
    {
        let drawing = (*frame - capture.frames) / DRAWING_FRAMES;
        let path = if capture.animate > 0 {
            numbered(&capture.path, drawing)
        } else {
            capture.path.clone()
        };
        let mut shot = commands.spawn(Screenshot::primary_window());
        shot.observe(save_to_disk(path));
        if *frame == last {
            shot.observe(count_colors);
        }
    }
    if *frame >= last + 30 {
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

/// Follows the island's first adult through planned years until they are asked `ask`. The game then
/// stops the days and opens the sheet on its own, as it does for a player.
fn live_until(sim: &mut Sim, ask: Ask) {
    if ask == Ask::Trade {
        return live_childhood(sim);
    }
    let Some(id) = first_adult(sim.world()) else {
        return;
    };
    let _ = Command::Follow(id).run(sim.world_mut());
    if ask == Ask::Promotion {
        // Whoever leads a trade gives its seats: once the founders have theirs, follow one.
        sim.skip_days(40);
        if let Some(id) = leader(sim.world()) {
            let _ = Command::Follow(id).run(sim.world_mut());
            return live_as(sim, ask, id);
        }
    }
    live_as(sim, ask, id);
}

/// Follows a child of eight who goes along to a parent's work every year, until they choose a trade.
fn live_childhood(sim: &mut Sim) {
    for _ in 0..30 * 12 {
        let world = sim.world();
        let child = world.residents(0).find(|&id| {
            world.person(id).age(world.month()) == 8 && world.trade_at_home(id).is_some()
        });
        let Some(id) = child else {
            sim.skip_days(28);
            continue;
        };
        let _ = Command::Follow(id).run(sim.world_mut());
        while sim.world().alive(id) {
            let world = sim.world();
            if world.moment_kind(id) == Some(strata_sim::campaign::MomentKind::FirstTrade) {
                return;
            }
            if world.moment(id).is_some() {
                let _ = Command::Answer(id, None).run(sim.world_mut());
            } else if world.year_due(id) {
                let page = world.year_page(id);
                let along = page.and_then(|page| page.options.last().map(|option| option.index));
                let picks = along.map_or(0, |index| 1 << index);
                if Command::Year(id, picks).run(sim.world_mut()).is_err() {
                    let _ = Command::Year(id, 0).run(sim.world_mut());
                }
            }
            sim.skip_days(1);
        }
    }
}

/// The first of those who rank highest in their trade, with years ahead.
fn leader(world: &strata_sim::demo_world::World) -> Option<usize> {
    let campaign = world.campaign()?;
    world
        .residents(0)
        .filter(|&id| world.person(id).age(world.month()) < 45)
        .max_by_key(|&id| {
            let rank = campaign.job(id).map_or(0, |job| job.rank);
            (rank, std::cmp::Reverse(id))
        })
}

fn live_as(sim: &mut Sim, ask: Ask, id: usize) {
    let mut years = 0;
    while sim.world().person(id).died.is_none() && years < 60 {
        if sim.world().moment(id).is_some() {
            let promotion =
                sim.world().moment_kind(id) == Some(strata_sim::campaign::MomentKind::Promotion);
            if ask == Ask::Moment || ask == Ask::Promotion && promotion {
                return;
            }
            let _ = Command::Answer(id, None).run(sim.world_mut());
        }
        if sim.world().year_due(id) {
            if ask == Ask::Year && years == 2 {
                return;
            }
            // Studying and people, when there is room for both.
            let picked = Command::Year(id, 1 << 2 | 1 << 3).run(sim.world_mut());
            if picked.is_err() {
                let _ = Command::Year(id, 0).run(sim.world_mut());
            }
            years += 1;
        }
        sim.skip_days(1);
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
