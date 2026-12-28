//! The islands of the table as they are now: their ground in the season's paint, what stands on
//! them and whoever moves there. What stands is looked at a few times a second; what moves is
//! drawn twelve times a second, like everything that moves in the game.
use bevy::prelude::*;
use strata_panels::lab::View;

use super::folk::{self, Figure};
use super::pieces::{self, Happening};
use super::plots::Plots;
use super::stage::{made, Layout, Scene, Stand, Table, WISP};
use super::{sea, table, Bench};
use crate::coarse::coarse;
use crate::kit::motion;
use crate::library::{Copy, Library};
use crate::life;
use crate::look::ToonMaterial;
use crate::seasons::Climate;
use crate::{relief_mesh, Paints};

use super::screen::Room;
use bevy::window::PrimaryWindow;

/// How often what stands is looked at again, in seconds.
const LOOK: f32 = 0.3;
/// Seconds that a fire, a flood or an eruption is seen: the days it lasts go by too fast.
const SEEN: f64 = 9.0;
/// Cells along a model drawn far away and close (`coarse`).
const FAR: f32 = 13.0;
const NEAR: f32 = 26.0;
/// How much bigger everything is drawn when a whole island is looked at.
const BIG: f32 = 2.3;
/// Shapes made for the first time in one drawing.
const AT_ONCE: usize = 5;
/// How big the smoke of a hearth is.
const SMOKE: f32 = 6.0;

/// Lays the table for what the player looks at, and paints the ground of each island as its
/// season and its woods are.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay(
    mut commands: Commands,
    mut bench: ResMut<Bench>,
    mut table: ResMut<Table>,
    paints: Res<Paints>,
    time: Res<Time<Real>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    let (table, bench) = (&mut *table, &mut *bench);
    if std::mem::take(&mut bench.fresh) || bench.islands.is_none() {
        if table.layout.is_some() {
            table.clear(&mut commands);
        }
        table.looked = 0.0;
    }
    let (Some(lab), Some(islands)) = (&bench.lab, &bench.islands) else {
        return;
    };
    if !bench.on() {
        return;
    }
    let Some(terrain) = islands.worlds()[0].campaign().map(|c| c.terrain()) else {
        return;
    };
    let palette = &paints.0;
    if table.plots.is_empty() {
        let climate = Climate::of(&islands.worlds()[0]);
        table.plots = vec![Plots::of(terrain, &climate); islands.worlds().len()];
    }
    let shown = lab.on_show();
    let aspect = Room::of(&windows, bench.pictured).aspect();
    let (frame, close) = match lab.view {
        // Two towns share the room: beside each other when it is wide, or one over the other.
        View::Town(town) => {
            let slim = if aspect > 0.8 {
                aspect / 1.9
            } else {
                aspect * 2.4
            };
            (table.plots[0].frame(town, slim.clamp(0.58, 1.7)), true)
        }
        _ => (table::Frame::island(terrain), false),
    };
    let grid = table::grid(shown.len(), frame.size(), aspect);
    let layout = Layout {
        frame,
        grid,
        stands: shown
            .iter()
            .enumerate()
            .map(|(at, &island)| Stand {
                island,
                middle: table::place(at, grid, frame.size()),
            })
            .collect(),
        close,
    };
    let laid = table.layout.as_ref() != Some(&layout);
    if laid {
        table.looked = 0.0;
        table.layout = Some(layout.clone());
    }
    table.looked -= time.delta_secs();
    if table.looked > 0.0 {
        return;
    }
    table.looked = LOOK;
    let paint = table
        .paint
        .get_or_insert_with(|| materials.add(table::material(palette)))
        .clone();
    let season = Climate::of(&islands.worlds()[0]).season;
    if let Some(mut material) = materials.get_mut(&paint) {
        material.set_season(season);
        if !close {
            // From afar the snow is painted on the land (`table::land`).
            material.look.season.w = 0.0;
        }
    }
    for (at, stand) in layout.stands.iter().enumerate() {
        let world = &islands.worlds()[stand.island];
        let climate = Climate::of(world);
        // The year does not change the paint; everything else in the climate does.
        let name = format!("{:?}/{:?}", frame, Climate { year: 0, ..climate });
        if table.grounds.len() > 24 && !table.grounds.contains_key(&name) {
            let on = &table.shown;
            table
                .grounds
                .retain(|kept, _| on.iter().any(|(_, shown)| shown == kept));
        }
        let ground = table
            .grounds
            .entry(name.clone())
            .or_insert_with(|| {
                meshes.add(relief_mesh(table::land(terrain, palette, &climate, &frame)))
            })
            .clone();
        let corner = Vec3::new(frame.centre.x, 0.0, frame.centre.y) * table::SCALE;
        let there = Transform::from_translation(stand.middle - corner)
            .with_scale(Vec3::splat(table::SCALE));
        let model = (table::Model(stand.island), Mesh3d(ground), there);
        match table.shown.get_mut(at) {
            Some((entity, shown)) => {
                if laid || *shown != name {
                    commands.entity(*entity).insert(model);
                    *shown = name;
                }
            }
            None => {
                let entity = commands.spawn((model, MeshMaterial3d(paint.clone()))).id();
                table.shown.push((entity, name));
            }
        }
    }
    for (entity, _) in table
        .shown
        .drain(layout.stands.len().min(table.shown.len())..)
    {
        commands.entity(entity).despawn();
    }
    look_around(table, bench, time.elapsed_secs_f64());
}

/// Reads again what stands and who is about on the islands on show.
fn look_around(table: &mut Table, bench: &Bench, now: f64) {
    let (Some(layout), Some(islands)) = (&table.layout, &bench.islands) else {
        return;
    };
    table.scenes.clear();
    table.told.retain(|_, &mut since| now - since < SEEN);
    for stand in &layout.stands {
        let world = &islands.worlds()[stand.island];
        let (Some(campaign), Some(plots)) = (world.campaign(), table.plots.get_mut(stand.island))
        else {
            continue;
        };
        // A hamlet that became a town needs ground of its own.
        if campaign.terrain().towns.len() != plots.towns.len() {
            *plots = Plots::of(campaign.terrain(), &Climate::of(world));
        }
        let mut happening = Happening::of(world);
        for &(island, town, sign) in table.told.keys() {
            if island == stand.island {
                happening.note(town, sign);
            }
        }
        let held = |at: Vec3| layout.frame.holds(at);
        let mut pieces = pieces::pieces(world, plots, &happening, !layout.close);
        pieces.retain(|piece| held(piece.at));
        let season = Climate::of(world).season;
        let smoke = pieces
            .iter()
            .enumerate()
            .filter(|(n, piece)| {
                piece.scale == pieces::HOUSES
                    && piece.beat.is_none()
                    && piece.model.contains("house")
                    && life::lit(*n, season)
            })
            .map(|(_, piece)| piece.at + Vec3::Y * 2.0)
            .collect();
        let mut people = folk::people(world, plots, &happening);
        if !layout.close {
            let mut n = 0;
            people.retain(|_| {
                n += 1;
                n % 3 != 0
            });
        }
        people.retain(|person| held(person.at(0.0).at) || held(person.at(30.0).at));
        table.scenes.insert(
            stand.island,
            Scene {
                pieces,
                smoke,
                people,
                troubles: happening.worst(),
            },
        );
    }
}

/// Notes what the news tell, so it is seen for a while even if its days went by.
pub(super) fn hear(table: &mut Table, news: &[strata_panels::lab::news::News], now: f64) {
    for item in news {
        if let Some(town) = item.town {
            table.told.insert((item.island, town, item.sign), now);
        }
    }
}

/// Draws what stands and what moves, in held drawings.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw(
    mut commands: Commands,
    bench: Res<Bench>,
    mut table: ResMut<Table>,
    mut library: ResMut<Library>,
    paints: Res<Paints>,
    time: Res<Time<Real>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut drawn: Local<Option<(u32, Option<Layout>)>>,
) {
    let seconds = time.elapsed_secs();
    let tick = (seconds * motion::PER_SECOND) as u32;
    let table = &mut *table;
    let key = Some((tick, table.layout.clone()));
    if *drawn == key {
        return;
    }
    *drawn = key;
    let (Some(layout), Some(paint)) = (table.layout.clone(), table.paint.clone()) else {
        return;
    };
    let Some(islands) = bench.islands.as_ref().filter(|_| bench.on()) else {
        return;
    };
    let palette = &paints.0;
    let (across, size) = if layout.close {
        (NEAR, 1.0)
    } else {
        (FAR, BIG)
    };
    let mut made_now = 0;
    let mut shape = |model: &'static str, step: Option<u32>| {
        let name = format!("lab/{model}/{step:?}/{across}");
        if !library.has(&name) {
            // A whole town at once would hold the frame: the rest come with the next drawings.
            if made_now == AT_ONCE {
                let still = format!("lab/{model}/{:?}/{across}", Some(0));
                return library
                    .has(&still)
                    .then(|| library.shape(&mut meshes, &still, default))
                    .flatten();
            }
            made_now += 1;
        }
        library.shape(&mut meshes, &name, || {
            coarse(&made(model, step, palette), across)
        })
    };
    let turned = |shape: Handle<Mesh>, middle: Vec3, figure: &Figure| Copy {
        shape,
        place: Transform::from_translation(layout.frame.on_table(middle, figure.at))
            .with_rotation(Quat::from_rotation_y(figure.yaw))
            .with_scale(Vec3::splat(figure.scale * size * table::SCALE)),
    };
    let (mut standing, mut moving) = (Vec::new(), Vec::new());
    for stand in &layout.stands {
        let Some(scene) = table.scenes.get(&stand.island) else {
            continue;
        };
        let world = &islands.worlds()[stand.island];
        let Some(terrain) = world.campaign().map(|c| c.terrain()) else {
            continue;
        };
        let mut show = |out: &mut Vec<Copy>, figure: Figure, step: Option<u32>| {
            if !layout.frame.holds(figure.at) {
                return;
            }
            if let Some(shape) = shape(figure.model, step) {
                out.push(turned(shape, stand.middle, &figure));
            }
        };
        for piece in &scene.pieces {
            let figure = Figure {
                model: piece.model,
                step: 0,
                at: piece.at,
                yaw: piece.yaw,
                scale: piece.scale,
            };
            match piece.beat {
                Some(beat) => show(&mut moving, figure, Some((tick + beat) % motion::STEPS)),
                None => show(&mut standing, figure, None),
            }
        }
        for (n, &at) in scene.smoke.iter().enumerate() {
            let figure = Figure {
                model: WISP,
                step: 0,
                at,
                yaw: n as f32 * 0.7,
                scale: SMOKE,
            };
            show(
                &mut moving,
                figure,
                Some((tick + n as u32 * 5) % motion::STEPS),
            );
        }
        for person in &scene.people {
            let mut figure = person.at(seconds);
            figure.at.y = table::ground(terrain, figure.at.x, figure.at.z);
            show(&mut moving, figure, Some(figure.step));
        }
        let plots = &table.plots[stand.island];
        let ships = sea::ships(plots, islands.traffic(stand.island), seconds);
        for figure in ships
            .into_iter()
            .chain(sea::shore_life(world, plots, seconds))
        {
            show(&mut moving, figure, Some(figure.step));
        }
    }
    table
        .standing
        .show(&mut commands, &table::Piece, &paint, standing);
    table
        .moving
        .show(&mut commands, &table::Piece, &paint, moving);
}
