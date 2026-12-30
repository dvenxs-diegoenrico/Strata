// En Windows, el juego empaquetado abre sin consola.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
//! `cargo strata bevy`: the Bevy view of Strata (in progress, see docs/BEVY_PORT.md).
//!
//! `-- --captura archivo.png [--cuadros N] [--distancia D] [--pueblo P] [--dias N]` saves one
//! frame and closes, so the look can be checked without sitting at the game (also on a machine
//! with no screen, via Xvfb). `--pueblo` centres the camera on a town (1 to 5) and `--dias` lets
//! the world live that many days first, to see another season. `--panel` opens a panel
//! (cronica, historias, fin, linaje, censo, gobierno, guia, vida, decretos, abasto, fundar, obras or
//! inspector) over the view before the frame is saved; for `vida` the capture first follows the
//! island's first adult, `fundar` picks the first site for Puerto and `obras` founds it there. `--menu si`
//! shows the start menu and `--inicio si` the guide's welcome. Without `--captura` the game opens
//! on the start menu.
//! The life you follow plans each year and is asked when it is tempted, accused, could marry, or a seat
//! of its trade is to be filled: a capture's `--panel` also takes `anio`, `momento` and one kind of
//! moment, such as `ascenso`, `acusacion`, `gravamen`, `vecino`, `marcharse`, `alzamiento` or `visita`; `gente`
//! shows whom that life knows, `sustento` how a hungry child fends for itself, and `gente:charla` after a word with one of them.
//! `--decisiones` and `--carreras` (the trades of the land and the posts of a town), which used to turn on
//! what every game now has, are still accepted and do nothing.
//! A capture's `--panel` also takes `brazos` (how a town shares out its hands) and `talleres` (who
//! makes its flour, bread and beer).
//! `--mente` starts games where everyone has an inner life (off by default), and the sheet of the life
//! you follow a tab for it; with it a capture's `--panel` also takes `mente`, and who to look at:
//! `mente:duelo`, `mente:carga`, `mente:calma`, `mente:recuerdos`, `mente:infancia` or
//! `mente:dilema`.
//! `--hasta` lets the island live until it brings an `incendio`, a `volcan`, a `guerra` or an
//! `alzamiento`, or a family moving house is half way (`mudanza`), and turns the view there; `--luego` then lives some days more.
//! `--hora H` holds the sky at that hour, and people are seen at it too. `--vivir si` puts the clock on the
//! slow day («Vivir el día») and leaves it at that hour of the day it is: no day goes by while the picture is taken.
//! It exits with code 3 when the frame comes out nearly blank, which is how a shader that failed
//! to compile shows up (the CI runs it on Linux with a software GPU).
use std::path::PathBuf;

use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot, ScreenshotCaptured};
use strata_bevy::asked::{self, Ask, Whose};
use strata_bevy::camera::Orbit;
use strata_bevy::catalog::{CatalogPlugin, Step, View};
use strata_bevy::chunks;
use strata_bevy::cover::{Cover, CoverPlugin};
use strata_bevy::crisis::{CrisisPlugin, Preview, Signs};
use strata_bevy::dressing::DressingPlugin;
use strata_bevy::game::Game;
use strata_bevy::havoc::HavocPlugin;
use strata_bevy::hd2d::{Hd2dPlugin, HdLook};
use strata_bevy::journeys::JourneysPlugin;
use strata_bevy::lab::{Bench, Islands, LabPlugin};
use strata_bevy::life::LifePlugin;
use strata_bevy::look::LookPlugin;
use strata_bevy::names::NamesPlugin;
use strata_bevy::openings;
use strata_bevy::panels::Panels;
use strata_bevy::relief;
use strata_bevy::seats::{self, SeatsPlugin};
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::sound::{SoundPlugin, SpeakersPlugin};
use strata_bevy::telling;
use strata_bevy::touch::TouchPlugin;
use strata_bevy::until::Until;
use strata_bevy::wild::WildPlugin;
use strata_bevy::yard::{self, Yard, YardPlugin};
use strata_bevy::StrataPlugin;
use strata_panels::holding::Deed;
use strata_panels::menu::Order;
use strata_panels::pictures::Picture;
use strata_panels::tutorial::Stage;
use strata_panels::{Command, Kind};

/// A frame where the 3D view failed is one flat color. The toon look uses few colors on purpose, so
/// the bar is low. Only the lower half counts, away from the status line, whose smooth text has
/// colors of its own.
const MIN_COLORS: usize = 4;
/// The frame where `--panel obras` founds Puerto.
const FOUND_FRAME: u32 = 10;

/// Whoever's household has most things, and the field of theirs with the longest story.
fn greatest(world: &strata_sim::demo_world::World) -> Option<(usize, usize)> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    let people = (0..world.town_count()).flat_map(|town| world.residents(town));
    let owner = people.max_by_key(|&id| campaign.household_holdings(id).len())?;
    let theirs = campaign.household_holdings(owner).into_iter();
    let field = theirs
        .filter(|&id| campaign.holdings()[id].kind == strata_sim::campaign::HoldingKind::Field)
        .max_by_key(|&id| campaign.holdings()[id].history.len())?;
    Some((owner, field))
}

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
    /// Another island than the one the game opens with (`--semilla`).
    seed: Option<u32>,
    panel: Option<Kind>,
    /// Live on until the followed life is asked this (`--panel anio`, `momento` or a kind).
    ask: Option<Ask>,
    /// Open the government on who runs what (`--panel brazos`).
    hands: bool,
    /// Show the homes that expect a child (`--panel cuna`).
    cradles: bool,
    /// Follow someone of this ladder (`--sigue Judicatura`).
    calling: Option<&'static str>,
    /// Open the government on the way from the field to the table (`--panel talleres`).
    goods: bool,
    /// Follow whoever owns most and open one of their fields, not all they have (`--panel campo`).
    field: bool,
    /// Color the land by owner (`--duenos si`).
    owners: bool,
    /// Open the life on its mind, and whose (`--panel mente`).
    mind: Option<Whose>,
    /// For `--panel obras`: found Puerto on its first site before opening the planner.
    found: bool,
    /// Show the start menu, or the guide's welcome, in the frame.
    menu: bool,
    /// The picture beside the menu, and the how manieth of its kind (`--modo`).
    picture: Option<(Picture, usize)>,
    welcome: bool,
    /// Distinct colors in the saved frame, once it arrives.
    colors: Option<usize>,
    /// The HD-2D post pass (`--hd no` leaves it off, to compare).
    hd: bool,
    /// Hour the sky is held at (`--hora`).
    hour: f32,
    /// The clock on the slow day, stopped at that hour (`--vivir si`).
    living: bool,
    /// Materials without the pass, as the catalog is shown (`--hd no` drops them too).
    finishes: bool,
    /// Show a group of the model kit on a plate instead of the island (`--catalogo`).
    catalog: Option<View>,
    /// Save this many drawings of the catalog's animation loop, one file each (`--animar`).
    animate: u32,
    /// What the days wait for, and where it then happens (`--hasta guerra`).
    until: Option<Until>,
    focus: Option<Vec3>,
    /// Show every crisis sign in every town, to see the models in place (`--crisis si`).
    crisis: bool,
    /// Show every working building in every town, to see the models in place (`--oficios si`).
    trades: bool,
    /// Every keeper's door open or shut, and whether it is dusk (`--puertas`).
    doors: Option<(bool, bool)>,
    /// Start loading the saved game, to show the sheet of a load under way.
    load: bool,
    /// Show this scene of the followed life with `--panel vida`, or of the family with
    /// `--panel linaje` or a town with `--panel gobierno`, a story with `--panel historias` or
    /// the last day with `--panel fin` (`--escena`).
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

fn main() -> AppExit {
    let mut args = strata_bevy::start::arguments();
    let mut given = |flag: &str| {
        let before = args.len();
        args.retain(|arg| arg != flag);
        args.len() < before
    };
    // Every new game asks the followed life and has every trade: old commands that ask for them still
    // work.
    given("--decisiones");
    given("--carreras");
    let mind = given("--mente");
    let capture = match capture_from_args(args) {
        Ok(Some(capture)) if capture.mind.is_some() && !mind => {
            eprintln!("Strata: --panel mente va con --mente");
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
            mind,
            seed: (capture.as_ref())
                .and_then(|capture| capture.seed)
                .unwrap_or(strata_bevy::SEED),
        },
        LookPlugin,
        Hd2dPlugin,
        CrisisPlugin,
        HavocPlugin,
        JourneysPlugin,
        YardPlugin,
        LifePlugin,
        DressingPlugin,
        WildPlugin,
        NamesPlugin,
        LabPlugin,
        SeatsPlugin,
        CoverPlugin,
        TouchPlugin,
    ));
    if let Some(capture) = capture {
        if capture.crisis {
            app.insert_resource(Preview(Some(Signs::EVERY)));
        }
        if capture.trades {
            app.insert_resource(yard::Preview(Some(Yard::FULL)));
        }
        if let Some((open, dusk)) = capture.doors {
            app.insert_resource(openings::Forced)
                .insert_resource(openings::Doors::all(open))
                .insert_resource(openings::Dusk(dusk));
        }
        if let Some(view) = capture.catalog {
            app.add_plugins(CatalogPlugin(view));
        }
        app.insert_resource(HdLook {
            enabled: capture.hd,
            finishes: capture.finishes,
            ..default()
        })
        .insert_resource(strata_bevy::sky::SkyClock::held_at(held_hour(&capture)))
        .insert_resource(capture)
        .add_systems(Update, capture_frame);
    } else {
        app.add_plugins((SoundPlugin, SpeakersPlugin));
    }
    app.run()
}

/// The last hour a capture of the slow day is held at: a frame short of the midnight that would live
/// the next day.
const LAST_HOUR: f32 = 23.9;

/// The hour a capture's sky is held at. On the slow day it is the game's hour too, and stays inside
/// the day.
fn held_hour(capture: &Capture) -> f32 {
    let hour = capture.hour.rem_euclid(24.0);
    if capture.living {
        hour.min(LAST_HOUR)
    } else {
        hour
    }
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
                    seed: None,
                    panel: None,
                    ask: None,
                    hands: false,
                    cradles: false,
                    calling: None,
                    goods: false,
                    field: false,
                    owners: false,
                    mind: None,
                    menu: false,
                    picture: None,
                    found: false,
                    welcome: false,
                    colors: None,
                    hd: true,
                    hour: 10.0,
                    living: false,
                    finishes: true,
                    catalog: None,
                    animate: 0,
                    until: None,
                    focus: None,
                    crisis: false,
                    trades: false,
                    doors: None,
                    load: false,
                    scene: None,
                    lab: None,
                })
            }
            "--panel" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.ask = Ask::from_key(&value);
                if target.ask.is_some() {
                    continue;
                }
                target.mind = Whose::from_key(&value);
                if target.mind.is_some() {
                    target.panel = Some(Kind::Life);
                    continue;
                }
                target.panel = Some(match value.as_str() {
                    "cronica" => Kind::Chronicle,
                    "historias" => Kind::Stories,
                    "fin" => Kind::Ending,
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
                    "dia" => Kind::Day,
                    "cuna" => {
                        target.cradles = true;
                        Kind::Life
                    }
                    "hacienda" => Kind::Holding,
                    "campo" => {
                        target.field = true;
                        Kind::Holding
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
                            "--panel: cronica, historias, linaje, censo, gobierno, guia, vida, decretos, abasto, fundar, obras, inspector, brazos, talleres, hacienda o campo, mente (o mente:duelo, mente:carga, mente:calma, mente:recuerdos, mente:infancia, mente:dilema), cuna, espera, nacido, anio, momento, ascenso, oficio, enfermo, culpa, reto, burla, despedida, acusacion, gravamen, vecino, marcharse, alzamiento, visita, consuelo, rival, sustento o gente (o gente:charla)",
                        )
                    }
                });
            }
            "--catalogo" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.catalog = Some(View::from_key(&value).ok_or(
                    "--catalogo: personajes, poses, naturaleza, edificios, herramientas, objetos, desastres, terrenos, animales, edades, parajes, tecnicas, eras, enseres, origenes, internet, automatizacion, atuendos, procesos, hornos, enfermedades, oficios, utiles o escala",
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
            "--modo" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let (key, turn) = value.split_once(':').unwrap_or((&value, "0"));
                let picture = Picture::from_key(key);
                target.picture = Some(picture.zip(turn.parse().ok()).ok_or(
                    "--modo espera isla, vida, linaje, gobierno o laboratorio, y qué vuelta: vida:3",
                )?);
                target.menu = true;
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
                        .ok_or("--escena: casa, campo, boda… de una vida; ladera, retrato, casas… de una familia; sala, calle, granero… de un pueblo; dinastia, traicion, libros… de una historia; ultimo-dia, epocas, gente… del final (seats::*::Scene::key)")?,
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
            // Every keeper's door open, shut, or open with the lamps of dusk.
            "--puertas" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.doors = Some(match value.as_str() {
                    "abiertas" => (true, false),
                    "tarde" => (true, true),
                    "cerradas" => (false, false),
                    _ => return Err("--puertas espera abiertas, cerradas o tarde"),
                });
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
            "--hasta" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.until = Some(
                    Until::from_key(&value)
                        .ok_or("--hasta espera incendio, volcan, guerra, alzamiento o mudanza")?,
                );
            }
            "--duenos" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.owners = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--duenos espera si o no"),
                };
            }
            "--vivir" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.living = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--vivir espera si o no"),
                };
            }
            "--fueros" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                target.charters = match value.as_str() {
                    "si" => true,
                    "no" => false,
                    _ => return Err("--fueros espera si o no"),
                };
            }
            "--sigue" => {
                let target = capture.as_mut().ok_or("usa --captura antes")?;
                let named = (0..strata_sim::campaign::all_track_count())
                    .map(strata_sim::campaign::track_name)
                    .find(|name| *name == value)
                    .ok_or("--sigue espera un oficio: Comercio, Pesca, Judicatura, Milicia...")?;
                target.calling = Some(named);
            }
            "--cuadros" | "--distancia" | "--pueblo" | "--dias" | "--luego" | "--semilla" => {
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
                    "--semilla" => target.seed = Some(number("--semilla espera un número")?),
                    _ => {
                        target.distance =
                            Some(value.parse().map_err(|_| "--distancia espera un número")?)
                    }
                }
            }
            _ => {
                return Err(
                    "opciones: [--mente] --captura archivo.png [--cuadros N] [--distancia D] [--pueblo P] [--dias N] [--panel P] [--escena E] [--sigue OFICIO] [--menu si] [--modo M[:N]] [--inicio si] [--hd no] [--catalogo G] [--pagina N] [--animar N] [--crisis si] [--oficios si] [--cargar si] [--era 1-7] [--obra 0-8] [--desgaste 0-3] [--hasta H] [--luego N] [--fueros si] [--duenos si] [--casilla N] [--hora H] [--vivir si] [--puertas abiertas|cerradas|tarde] [--mirar G] [--rumbo G] [--semilla N]",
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
    (mut stage, mut cover, mut clock): (ResMut<seats::Stage>, ResMut<Cover>, ResMut<SimClock>),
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
    // The sky is held at the capture's hour and the clock takes it from there: no midnight comes.
    if std::mem::take(&mut capture.living) {
        clock.set_speed(strata_bevy::sim::LIVING);
    }
    // A few frames on, when everything has been drawn once, the rest of the days go by.
    if *frame == FOUND_FRAME + 4 && capture.then > 0 {
        sim.skip_days(std::mem::take(&mut capture.then));
    }
    // It may take another island, which the first frames can't build yet.
    if let Some(until) = capture.until.filter(|_| *frame == FOUND_FRAME) {
        capture.focus = until.seek(&mut sim);
        // Who is on the way somewhere would be gone before the picture is taken.
        if until == Until::Moving {
            clock.set_speed(0);
            clock.remainder = 0.0;
        }
        if capture.focus.is_none() {
            eprintln!("no ocurre en cinco islas");
        }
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
    if let Some((picture, turn)) = capture.picture.take() {
        // As it is seen before the first game.
        game.title.started = false;
        cover.pose(picture, turn);
    }
    if std::mem::take(&mut capture.menu) {
        game.title.open = true;
    }
    if std::mem::take(&mut capture.owners) {
        commands.insert_resource(strata_bevy::deeds::MapBy::Owner);
    }
    if std::mem::take(&mut capture.welcome) {
        game.tour = Some(Stage::Welcome);
    }
    if let Some(scene) = capture.scene.take() {
        stage.only = Some(scene);
        // An illness is over in days: the clock waits while its picture is taken.
        let sickbed = seats::Act::Life(seats::life::Scene::Sickbed);
        let outbreak = seats::Act::Rule(seats::rule::Scene::Sickness);
        if scene == sickbed || scene == outbreak {
            clock.set_speed(0);
        }
    }
    // These live on to where there is something to tell.
    if matches!(capture.panel, Some(Kind::Stories | Kind::Ending)) {
        if *frame < FOUND_FRAME {
            return;
        }
        if capture.panel == Some(Kind::Ending) {
            telling::finish(&mut sim);
        } else if let Some(seats::Act::Tale(scene, _)) = stage.only {
            if !telling::seek(&mut sim, scene) {
                eprintln!("ninguna isla cuenta esa historia");
            }
        }
    }
    // It may take another island, which the first frames can't build yet.
    if *frame == FOUND_FRAME {
        if let Some(ask) = capture.ask.take() {
            let came = asked::live_until(&mut sim, ask);
            if came && ask == Ask::Fend {
                clock.set_speed(0);
                clock.remainder = 0.0;
                panels.toggle(Kind::Life, 0);
                if let Some(view) = panels.view.as_mut() {
                    view.draft.fend = true;
                }
            }
            if came && matches!(ask, Ask::People { .. }) {
                // The day of the picture stays: a birthday would put its own page over this one.
                clock.set_speed(0);
                clock.remainder = 0.0;
                let world = sim.world();
                let campaign = world.campaign();
                let id = campaign.and_then(|campaign| campaign.followed());
                let known = id.map_or(Vec::new(), |id| world.people_known(id));
                let told = |id: &usize| campaign.is_some_and(|c| c.talk_outcome(*id).is_some());
                let friend = known.iter().find(|one| one.bond == "amistad");
                let person = known.iter().map(|one| one.id).find(told);
                panels.toggle(Kind::Life, 0);
                if let Some(view) = panels.view.as_mut() {
                    view.draft.people = true;
                    view.draft.person = person.or(friend.map(|one| one.id));
                }
            }
        }
    }
    if let Some(kind) = capture.panel.take() {
        if kind == Kind::Life && !capture.cradles {
            let whose = capture.mind.unwrap_or(Whose::First);
            // A sickbed is looked for where somebody lies ill, those of an outbreak first.
            let abed = matches!(
                stage.only,
                Some(seats::Act::Life(seats::life::Scene::Sickbed))
            );
            let sick = abed.then(|| seats::life::abed(sim.world())).flatten();
            let owing = (stage.only == Some(seats::Act::Life(seats::life::Scene::Accounts)))
                .then(|| seats::life::with_accounts(sim.world()))
                .flatten();
            let working = capture
                .calling
                .and_then(|track| seats::life::of_calling(sim.world(), track));
            if capture.calling.is_some() && working.is_none() {
                eprintln!("nadie sigue ese oficio todavía: prueba con más --dias");
            }
            if let Some(person) = sick.or(working).or(owing).or_else(|| whose.of(sim.world())) {
                // A capture only shows the panel; a person who can't be followed shows it empty.
                let _ = Command::Follow(person).run(sim.world_mut());
            }
        }
        let mut deed = Deed::Estate;
        if kind == Kind::Holding {
            if let Some((owner, field)) = greatest(sim.world()) {
                let _ = Command::Follow(owner).run(sim.world_mut());
                if capture.field {
                    deed = Deed::One(field);
                }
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
            if kind == Kind::Day {
                view.open = strata_bevy::sim::first_adult(sim.world());
            }
            view.rule = capture.hands.then(Default::default);
            view.draft.cradles = capture.cradles;
            view.goods = capture.goods;
            view.deed = deed;
            if capture.mind.is_some() {
                view.tab = strata_panels::mind::TAB;
            }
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
    if let Some(focus) = capture.focus.filter(|_| setting_view) {
        for mut orbit in &mut cameras {
            orbit.focus = focus;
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
