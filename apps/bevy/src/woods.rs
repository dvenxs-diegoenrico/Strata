//! The plants on the island. Each is an entity that points to a drawing it shares with every
//! other plant of its kind in the season's paint (`library`): grown, turned and set down by its
//! own transform. In the wind it changes to another drawing of the same plant, bent a little
//! more or a little less, and from afar to a coarser one, so nothing is built or sent anew.
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

use crate::camera::Orbit;
use crate::coarse::{coarse, tier};
use crate::ground;
use crate::kit::motion;
use crate::library::{Cast, Copy, Gaze, Library, A_DRAWING};
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::roads::Paths;
use crate::scenery::{self, Planted, Stock, SWAY};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;
use crate::wind::{self, GUST};
use crate::{Matte, Paints, Shown, Woods};

/// The details of a plant: one more than other things have, for a wooded island holds over ten
/// thousand of them, and from the height a game opens at each is two or three art pixels.
const TIERS: usize = 4;
/// A plant is drawn finely, in outline, as a few strokes or as a blot. It changes over this many times its
/// own size away from the eye, which is a fixed size on the screen: about twenty-four art pixels
/// from end to end, about ten, and about five.
const LINES: [f32; TIERS - 1] = [24.0, 58.0, 110.0];
/// The cells along the longest side of a plant in each of the coarser drawings.
const CELLS: [f32; TIERS - 1] = [18.0, 12.0, 4.0];
/// From here on a gust would move it by less than an art pixel, and it holds still.
const STILL: usize = 2;

/// The ways a plant can be bent, round half a turn: the wind blows one way over the island, but
/// each plant is turned its own way. The other half is the same bend pushed back.
const HEADINGS: usize = 4;
/// The drawings of a plant pushed one way, from upright to as far as the wind goes.
const PUSHES: i8 = 3;

/// Which of the bends blows along the island for a plant turned by `yaw`, and whether it is
/// that one pushed back.
fn heading(yaw: f32) -> (usize, bool) {
    let step = PI / HEADINGS as f32;
    let turn = (wind::yaw() - yaw).rem_euclid(TAU) / step;
    let n = turn.round() as usize % (2 * HEADINGS);
    (n % HEADINGS, n >= HEADINGS)
}

/// How far the wind pushes a plant, in drawings.
fn push(seconds: f32, gust: f32, back: bool) -> i8 {
    let push = (wind::force(seconds, gust) / GUST * f32::from(PUSHES)).round() as i8;
    if back {
        -push
    } else {
        push
    }
}

/// A plant's drawing as the wind has it: pushed sideways, not at all at the foot and most at the
/// top.
fn bent(upright: &ReliefMesh, heading: usize, push: i8) -> ReliefMesh {
    let top = height(upright);
    let (z, x) = (heading as f32 * PI / HEADINGS as f32).sin_cos();
    let most = SWAY * top * GUST * f32::from(push) / f32::from(PUSHES);
    let mut out = upright.clone();
    for p in &mut out.positions {
        let up = (p[1] / top).clamp(0.0, 1.0);
        p[0] += most * up * up * x;
        p[2] += most * up * up * z;
    }
    out
}

fn height(shape: &ReliefMesh) -> f32 {
    shape.positions.iter().fold(1e-4, |top, p| p[1].max(top))
}

/// A kind of plant on the island this season, with its drawings: made when first wanted, and
/// kept while the season lasts.
struct Kind {
    model: &'static str,
    turns: bool,
    /// Its longest side, full grown.
    size: f32,
    sways: bool,
    still: [Option<Handle<Mesh>>; TIERS],
    bends: Vec<Option<Handle<Mesh>>>,
}

impl Kind {
    fn upright(&self, palette: &Palette, season: Season) -> ReliefMesh {
        let coat = scenery::coat(self.turns, season);
        let model = scenery::drawn_from(self.model, self.turns, season);
        Stock::new(palette).get(model, "", coat).clone()
    }

    fn drawing(
        &mut self,
        pose: Pose,
        heading: usize,
        season: Season,
        palette: &Palette,
        library: &mut Library,
        meshes: &mut Assets<Mesh>,
    ) -> Handle<Mesh> {
        let bent_now = pose.push != 0;
        let nth = (pose.tier * HEADINGS + heading) * (2 * PUSHES as usize + 1)
            + (pose.push + PUSHES) as usize;
        let known = if bent_now {
            &self.bends[nth]
        } else {
            &self.still[pose.tier]
        };
        if let Some(known) = known {
            return known.clone();
        }
        let coat = if self.turns { season.name() } else { "" };
        let name = if bent_now {
            format!(
                "plant/{}/{coat}/{}/{heading}/{}",
                self.model, pose.tier, pose.push
            )
        } else {
            format!("plant/{}/{coat}/{}", self.model, pose.tier)
        };
        let made = library.shape(meshes, &name, || {
            let mut drawn = self.upright(palette, season);
            if pose.tier > 0 {
                drawn = coarse(&drawn, CELLS[pose.tier - 1]);
            }
            if bent_now {
                drawn = bent(&drawn, heading, pose.push);
            }
            drawn
        });
        let made = made.unwrap_or_default();
        if bent_now {
            self.bends[nth] = Some(made.clone());
        } else {
            self.still[pose.tier] = Some(made.clone());
        }
        made
    }
}

/// How a plant is drawn at the moment.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    tier: usize,
    push: i8,
}

struct Stand {
    plant: Planted,
    kind: usize,
    heading: (usize, bool),
    gust: f32,
    pose: Pose,
}

/// What stands on the island and how it is drawn, from one drawing to the next.
#[derive(Default)]
pub(crate) struct Kept {
    /// The island the plants were set down on, and how its land lies.
    island: Option<(u32, ground::Shape)>,
    climate: Option<Climate>,
    kinds: Vec<Kind>,
    stands: Vec<Stand>,
    cast: Cast,
    step: Option<u32>,
}

impl Kept {
    /// Sets the plants down as this climate has them.
    fn plant(&mut self, planted: Vec<Planted>, palette: &Palette, season: Season) {
        self.kinds.clear();
        self.stands.clear();
        for plant in planted {
            let same = |kind: &Kind| (kind.model, kind.turns) == (plant.model, plant.turns);
            let kind = self.kinds.iter().position(same).unwrap_or_else(|| {
                let mut kind = Kind {
                    model: plant.model,
                    turns: plant.turns,
                    size: 1.0,
                    sways: motion::sways(plant.model),
                    still: Default::default(),
                    bends: vec![None; STILL * HEADINGS * (2 * PUSHES as usize + 1)],
                };
                let (low, high) = crate::kit::bounds(&kind.upright(palette, season));
                let sides = scenery::sub(high, low);
                kind.size = sides[0].max(sides[1]).max(sides[2]).max(1e-4);
                self.kinds.push(kind);
                self.kinds.len() - 1
            });
            self.stands.push(Stand {
                plant,
                kind,
                heading: heading(plant.yaw),
                // Where in the gust it stands, so a wood ripples instead of nodding as one.
                gust: wind::along(plant.at),
                pose: Pose { tier: 0, push: 0 },
            });
        }
    }
}

/// Everything about the year that the plants show: they care for no drought and no pavement.
fn key(climate: &Climate) -> Climate {
    Climate {
        dry: Default::default(),
        paved: Default::default(),
        looks: Default::default(),
        scorched: Default::default(),
        ash: Default::default(),
        ..*climate
    }
}

/// Shows the plants of the season and of the year, bends the ones the camera is looking at, and
/// draws each as finely as it can be seen from here.
#[allow(clippy::too_many_arguments)]
pub(crate) fn show_woods(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    paints: Res<Paints>,
    matte: Res<Matte>,
    time: Res<Time>,
    mut paths: ResMut<Paths>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    cameras: Query<&Orbit>,
    mut kept: Local<Kept>,
) {
    let (Some(campaign), Some(orbit)) = (sim.world().campaign(), cameras.iter().next()) else {
        return;
    };
    let (terrain, palette) = (campaign.terrain(), &paints.0);
    let kept = &mut *kept;
    if kept.island.as_ref().map(|island| island.0) != Some(sim.generation()) {
        kept.island = Some((sim.generation(), ground::Shape::of(terrain)));
        kept.climate = None;
        kept.cast.clear(&mut commands);
    }
    let climate = key(&shown.climate);
    let season = climate.season;
    let fresh = kept.climate != Some(climate);
    if fresh {
        kept.climate = Some(climate);
        let planted = match &kept.island {
            Some((_, shape)) => {
                let roads = paths.of(sim.generation(), terrain, &shown.climate);
                scenery::planted(terrain, shape, &climate, &roads)
            }
            None => Vec::new(),
        };
        kept.plant(planted, palette, season);
    }
    let seconds = crate::people::stepped(time.elapsed_secs_wrapped());
    let step = motion::step_at(seconds);
    if !fresh && kept.step == Some(step) {
        return;
    }
    kept.step = Some(step);
    let (eye, gaze) = (orbit.transform().translation, Gaze::of(orbit));
    let mut drawn = Vec::new();
    let had = library.len();
    for (n, stand) in kept.stands.iter_mut().enumerate() {
        if !fresh && library.len() >= had + A_DRAWING {
            break;
        }
        let (at, kind) = (stand.plant.at, &mut kept.kinds[stand.kind]);
        let sizes = eye.distance(Vec3::from_array(at)) / (kind.size * stand.plant.scale);
        let mut pose = stand.pose;
        pose.tier = tier(LINES, sizes, (!fresh).then_some(pose.tier));
        if pose.tier >= STILL {
            pose.push = 0;
        } else if kind.sways && gaze.holds(at) {
            pose.push = push(seconds, stand.gust, stand.heading.1);
        }
        if fresh || pose != stand.pose {
            stand.pose = pose;
            let (library, meshes) = (&mut *library, &mut *meshes);
            let shape = kind.drawing(pose, stand.heading.0, season, palette, library, meshes);
            if fresh {
                drawn.push(place(&stand.plant, shape));
            } else {
                kept.cast.redraw(&mut commands, n, shape);
            }
        }
    }
    if fresh {
        kept.cast.show(&mut commands, &Woods, &matte.0, drawn);
    }
}

fn place(plant: &Planted, shape: Handle<Mesh>) -> Copy {
    Copy::at(shape, plant.at, plant.yaw, plant.scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::bounds;
    use crate::roads::Roads;

    fn upright(id: &str) -> ReliefMesh {
        let palette = Palette::load().unwrap();
        Stock::new(&palette).get(id, "", &[]).clone()
    }

    #[test]
    fn the_wind_bends_the_tops_of_plants_and_never_their_feet() {
        let pine = upright("nature_pine");
        let top = height(&pine);
        for yaw in [0.0, 0.7, 2.0, 3.3, 5.9] {
            let (nth, back) = heading(yaw);
            for k in 0..60 {
                let (seconds, gust) = (k as f32 / 12.0, 1.7);
                let bent = bent(&pine, nth, push(seconds, gust, back));
                let wind = wind::force(seconds, gust);
                for (still, moved) in pine.positions.iter().zip(&bent.positions) {
                    // Turned as it stands on the island: the push is along the wind, no farther
                    // than a twentieth of its height at the hardest, nothing at the foot.
                    let d = scenery::sub(*moved, *still);
                    let (s, c) = (yaw - wind::yaw()).sin_cos();
                    let (along, across) = (d[0] * c - d[2] * s, d[0] * s + d[2] * c);
                    let up = (still[1] / top).clamp(0.0, 1.0);
                    let most = SWAY * top * up * up;
                    assert_eq!(still[1], moved[1]);
                    assert!(d[0].hypot(d[2]) <= most * GUST + 1e-6);
                    // As the wind blows at that moment, but for what a drawing cannot say: half
                    // a push, and a sixteenth of a turn at the most.
                    let slip = most * GUST * (0.5 / f32::from(PUSHES) + 0.08) + 1e-6;
                    assert!(
                        (along - most * wind).abs() <= slip,
                        "{along} {}",
                        most * wind
                    );
                    assert!(across.abs() <= most * GUST * 0.39 + 1e-6);
                }
                assert_eq!(bent.normals, pine.normals);
            }
        }
        assert_eq!(bent(&pine, 2, 0), pine);
        // Over a while it goes as far as there is down the wind and springs back a little between
        // gusts, for the wind blows one way; and not the same all over the island.
        let pushes = |gust| (0..240).map(move |k| push(k as f32 / 12.0, gust, false));
        assert_eq!(pushes(0.0).min(), Some(-1));
        assert_eq!(pushes(0.0).max(), Some(PUSHES));
        assert!(pushes(0.0).ne(pushes(1.0)));
    }

    /// Island 77 is woods from shore to shore: it took over seven million points, three times
    /// what island 42 did, for trees three pixels tall.
    #[test]
    fn a_wooded_island_is_light_to_draw_from_where_a_game_opens() {
        let terrain = strata_sim::terrain::Terrain::watersheds(77);
        let climate = Climate {
            hewn: crate::seasons::hewn(&terrain),
            ..Climate::calm()
        };
        let roads = Roads::of(&terrain, &climate);
        let shape = ground::Shape::of(&terrain);
        let planted = scenery::planted(&terrain, &shape, &climate, &roads);
        assert!(planted.len() > 10_000, "{}", planted.len());
        let eye = crate::opening(&terrain).transform().translation;
        let mut drawings = std::collections::BTreeMap::new();
        let mut points = 0;
        for plant in &planted {
            let (size, counts) = drawings.entry(plant.model).or_insert_with(|| {
                let whole = upright(plant.model);
                let (low, high) = bounds(&whole);
                let size = scenery::sub(high, low).into_iter().fold(0.0, f32::max);
                let far = CELLS.map(|cells| coarse(&whole, cells).positions.len());
                (size, [&[whole.positions.len()], &far[..]].concat())
            });
            let away = eye.distance(Vec3::from_array(plant.at));
            points += counts[tier(LINES, away / (*size * plant.scale), None)];
        }
        assert!(points < 2_500_000, "{points} points");
    }

    #[test]
    fn plants_of_a_kind_share_their_drawings_and_stand_as_they_were_planted() {
        let palette = Palette::load().unwrap();
        let sim = Sim::new(42);
        let terrain = sim.world().campaign().unwrap().terrain();
        let climate = Climate::of(sim.world());
        let planted = scenery::planted(
            terrain,
            &ground::Shape::of(terrain),
            &climate,
            &Roads::of(terrain, &climate),
        );
        println!("{} plants", planted.len());
        let mut kept = Kept::default();
        kept.plant(planted.clone(), &palette, climate.season);
        assert_eq!(kept.stands.len(), planted.len());
        assert!(kept.kinds.len() < 12 && planted.len() > 500);
        let (mut library, mut meshes) = (Library::default(), Assets::<Mesh>::default());
        for stand in &kept.stands {
            for tier in 0..TIERS {
                for push in [-1, 0, 2].into_iter().filter(|&n| n == 0 || tier < STILL) {
                    let pose = Pose { tier, push };
                    let kind = &mut kept.kinds[stand.kind];
                    let (library, meshes) = (&mut library, &mut meshes);
                    let season = climate.season;
                    let shape =
                        kind.drawing(pose, stand.heading.0, season, &palette, library, meshes);
                    assert_ne!(shape, Handle::default());
                    let copy = place(&stand.plant, shape);
                    assert_eq!(copy.place.translation.to_array(), stand.plant.at);
                }
            }
        }
        // Far fewer drawings than plants, each kept once.
        assert_eq!(library.len(), meshes.len());
        assert!(library.len() * 2 < planted.len(), "{}", library.len());
        // Every drawing of a plant has its foot where the plant stands.
        for id in ["nature_pine", "nature_oak", "nature_jungle_tree"] {
            let whole = upright(id);
            for cells in CELLS {
                assert!((bounds(&coarse(&whole, cells)).0[1] - bounds(&whole).0[1]).abs() < 1e-6);
            }
        }
        // Drought and paving are no matter to a plant.
        let mut dry = climate;
        dry.dry = [true; strata_sim::demo_world::MAX_TOWNS];
        assert_eq!(key(&dry), key(&climate));
        dry.year += 1;
        assert_ne!(key(&dry), key(&climate));
    }
}
