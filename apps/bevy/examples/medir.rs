//! What the picture costs, without a window or a GPU: how many vertices and bytes each kind of
//! mesh keeps, how many bytes go to the graphics card every second, and how long the processor
//! takes to prepare a new drawing (12 a second) with the days stopped.
//!
//! `cargo run --release -p strata-bevy --example medir -- [años] [distancia]`
//!
//! Memory is counted twice where a mesh is also kept in main memory (`RenderAssetUsages`).
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use bevy::asset::RenderAssetUsages;
use bevy::ecs::message::MessageCursor;
use bevy::input::InputPlugin;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use strata_bevy::camera::Orbit;
use strata_bevy::crisis::{CrisisPlugin, CrisisSigns};
use strata_bevy::dressing::{Dressing, DressingPlugin};
use strata_bevy::havoc::{Havoc, HavocPlugin};
use strata_bevy::journeys::JourneysPlugin;
use strata_bevy::life::{Ambient, Hearths, LifePlugin};
use strata_bevy::people::Crowd;
use strata_bevy::sim::{Sim, SimClock};
use strata_bevy::wild::{Wild, WildPlugin};
use strata_bevy::yard::{YardMesh, YardPlugin};
use strata_bevy::StrataPlugin;

/// Two whole loops of the models: one to warm up, one to measure.
const DRAWINGS: u32 = 24;

type Extra = fn(&mut App);

/// The game some years on. A world cannot be copied, but the same seed gives the same one.
fn app(years: u32, distance: f32, extras: &[Extra]) -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), InputPlugin))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<strata_bevy::look::ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 12.0,
        )))
        .add_plugins(StrataPlugin {
            seed: 42,
            ..default()
        });
    for extra in extras {
        extra(&mut app);
    }
    app.world_mut().resource_mut::<Sim>().skip_days(years * 336);
    app.world_mut().resource_mut::<SimClock>().set_speed(0);
    // Closed to a town, as one plays.
    let at = app.world().resource::<Sim>().town_point(0);
    app.update();
    let mut orbits = app.world_mut().query::<&mut Orbit>();
    for mut orbit in orbits.iter_mut(app.world_mut()) {
        orbit.distance = distance;
        if let Some(at) = at {
            orbit.focus = at;
        }
    }
    app
}

fn bytes(mesh: &Mesh) -> usize {
    mesh.get_vertex_buffer_size() + mesh.get_index_buffer_bytes().map_or(0, <[u8]>::len)
}

/// Milliseconds of processor per drawing.
fn pace(app: &mut App) -> f64 {
    for _ in 0..DRAWINGS {
        app.update();
    }
    let start = Instant::now();
    for _ in 0..DRAWINGS {
        app.update();
    }
    start.elapsed().as_secs_f64() * 1000.0 / f64::from(DRAWINGS)
}

/// What kind of mesh an entity shows. A new marker goes in this list, or it counts as unmarked.
fn kind(world: &World, entity: Entity) -> &'static str {
    let is = [
        (
            world.get::<strata_bevy::Relief>(entity).is_some(),
            "relieve",
        ),
        (world.get::<strata_bevy::SeaTiles>(entity).is_some(), "mar"),
        (world.get::<strata_bevy::Towns>(entity).is_some(), "casas"),
        (world.get::<strata_bevy::Woods>(entity).is_some(), "bosques"),
        (world.get::<Crowd>(entity).is_some(), "gente"),
        (
            world.get::<Dressing>(entity).is_some(),
            "enseres y animales",
        ),
        (world.get::<Hearths>(entity).is_some(), "humo"),
        (world.get::<Ambient>(entity).is_some(), "barcos y gaviotas"),
        (world.get::<YardMesh>(entity).is_some(), "obras y corrales"),
        (world.get::<Wild>(entity).is_some(), "parajes"),
        (world.get::<CrisisSigns>(entity).is_some(), "crisis"),
        (world.get::<Havoc>(entity).is_some(), "fuego y guerra"),
    ];
    is.iter()
        .find(|(yes, _)| *yes)
        .map_or("(sin marca)", |(_, name)| name)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let years: u32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(30);
    let distance: f32 = args.next().and_then(|a| a.parse().ok()).unwrap_or(5.0);
    let all: [(&str, Extra); 6] = [
        ("vida (humo, viento, mar)", |app| {
            app.add_plugins(LifePlugin);
        }),
        ("enseres y animales", |app| {
            app.add_plugins(DressingPlugin);
        }),
        ("parajes", |app| {
            app.add_plugins(WildPlugin);
        }),
        ("obras y corrales", |app| {
            app.add_plugins(YardPlugin);
        }),
        ("crisis", |app| {
            app.add_plugins(CrisisPlugin);
        }),
        ("fuego, volcán y guerra", |app| {
            app.add_plugins((HavocPlugin, JourneysPlugin));
        }),
    ];

    // Memory and what is sent to the card.
    let extras: Vec<Extra> = all.iter().map(|(_, extra)| *extra).collect();
    let mut full = app(years, distance, &extras);
    println!(
        "año {years} · {} habitantes · distancia {distance}",
        full.world().resource::<Sim>().world().population()
    );
    let whole = pace(&mut full);
    let mut kinds: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    let mut owner: BTreeMap<AssetId<Mesh>, &str> = BTreeMap::new();
    {
        let mut found = full.world_mut().query::<(Entity, &Mesh3d)>();
        let list: Vec<_> = found
            .iter(full.world())
            .map(|(entity, mesh)| (entity, mesh.0.id()))
            .collect();
        for (entity, id) in list {
            let name = kind(full.world(), entity);
            let row = kinds.entry(name).or_default();
            row[0] += 1;
            // A mesh shared by many entities is kept once.
            if owner.insert(id, name).is_some() {
                continue;
            }
            if let Some(mesh) = full.world().resource::<Assets<Mesh>>().get(id) {
                row[1] += mesh.count_vertices();
                row[2] += bytes(mesh);
                if mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD) {
                    row[3] += bytes(mesh);
                }
            }
        }
    }
    // The drawings the library keeps ready and nobody shows at this moment.
    for (id, mesh) in full.world().resource::<Assets<Mesh>>().iter() {
        if !owner.contains_key(&id) {
            let row = kinds.entry("(guardadas)").or_default();
            row[1] += mesh.count_vertices();
            row[2] += bytes(mesh);
            if mesh.asset_usage.contains(RenderAssetUsages::MAIN_WORLD) {
                row[3] += bytes(mesh);
            }
        }
    }
    let mut seen = MessageCursor::<AssetEvent<Mesh>>::default();
    seen.clear(full.world().resource::<Messages<AssetEvent<Mesh>>>());
    for _ in 0..12 {
        full.update();
        let world = full.world();
        let events = world.resource::<Messages<AssetEvent<Mesh>>>();
        for event in seen.read(events) {
            if let AssetEvent::Modified { id } | AssetEvent::Added { id } = event {
                if let Some(mesh) = world.resource::<Assets<Mesh>>().get(*id) {
                    let name = owner.get(id).copied().unwrap_or("(sin marca)");
                    kinds.entry(name).or_default()[4] += bytes(mesh);
                }
            }
        }
    }
    let mb = |n: usize| n as f64 / 1_048_576.0;
    println!(
        "\nmalla                 piezas  vértices   B/vért  MB tarjeta  MB memoria  MB/s enviados"
    );
    let mut sum = [0; 5];
    for (name, row) in &kinds {
        for (total, n) in sum.iter_mut().zip(row) {
            *total += n;
        }
        println!(
            "{name:<21} {:>6} {:>9} {:>8.1} {:>11.2} {:>11.2} {:>14.2}",
            row[0],
            row[1],
            row[2] as f64 / row[1].max(1) as f64,
            mb(row[2]),
            mb(row[3]),
            mb(row[4])
        );
    }
    println!(
        "{:<21} {:>6} {:>9} {:>8.1} {:>11.2} {:>11.2} {:>14.2}",
        "TOTAL",
        sum[0],
        sum[1],
        sum[2] as f64 / sum[1].max(1) as f64,
        mb(sum[2]),
        mb(sum[3]),
        mb(sum[4])
    );

    // Processor, part by part: each plugin over the game without any of them.
    println!("\nprocesador por dibujo (12 por segundo)");
    let base = pace(&mut app(years, distance, &[]));
    println!("  {:<26} {base:>7.2} ms", "base (con la gente)");
    for (name, extra) in all {
        let with = pace(&mut app(years, distance, &[extra]));
        println!("  {name:<26} {:>7.2} ms", with - base);
    }
    println!("  {:<26} {whole:>7.2} ms", "TODO");
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for line in status.lines().filter(|line| line.starts_with("VmHWM")) {
            println!("\nmemoria máxima del proceso: {}", line[6..].trim());
        }
    }
}
