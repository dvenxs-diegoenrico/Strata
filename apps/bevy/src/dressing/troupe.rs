//! The things of the island on show, each a copy of a shape of the library. What a thing is (its
//! model, its coat, its years) is its `Form`; a form has a shape for each drawing of its loop,
//! made the first time a drawing needs it, and only one if nothing in it moves.
use std::collections::{BTreeMap, BTreeSet};

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::Coat;
use crate::camera::Orbit;
use crate::kit::{self, motion, stages};
use crate::library::{Cast, Copy, Gaze, Library};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::{Point, Stock};
use crate::seasons::Season;
use crate::Paints;

/// The most drawings made ahead of need in one frame: what is missing when a town comes into
/// view is made over the next few frames, and until then a thing keeps the drawing it shows.
pub const A_FRAME: usize = 6;

const DRAWINGS: usize = motion::STEPS as usize;

/// Everything the shape of a thing depends on but for the drawing of its loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Form {
    pub model: &'static str,
    pub coat: Coat,
    /// How far up it is and how weathered (`stages`).
    pub life: (u8, u8),
    /// Whether it is drawn moving; what is not is the model at rest.
    pub moves: bool,
    /// Whether its footprint is moved to the middle of its spot, or it stands as the kit has it.
    pub centred: bool,
}

impl Form {
    pub fn new(model: &'static str, coat: Coat, life: (u8, u8), moves: bool) -> Self {
        // A worn coat is a time of life: the same shape whichever way it was asked for.
        let (coat, life) = match coat {
            Coat::Worn(wear) => (Coat::Grown, (stages::PARTS, wear)),
            _ => (coat, life),
        };
        let life = stages::shown(life);
        Self {
            model,
            coat,
            life,
            // What is going up does not turn its sails yet.
            moves: moves && life.0 >= stages::PARTS,
            centred: true,
        }
    }

    fn name(&self, step: Option<u32>) -> String {
        let (key, (part, wear)) = (self.coat.key(), self.life);
        let spot = if self.centred { "" } else { "/as the kit" };
        format!("{}/{key}/{step:?}/life{part}.{wear}{spot}", self.model)
    }

    /// The shape at one drawing of its loop, or at rest.
    pub(crate) fn shape(
        &self,
        stock: &mut Stock,
        palette: &Palette,
        step: Option<u32>,
    ) -> ReliefMesh {
        if self.centred {
            return stock
                .get_life(
                    self.model,
                    self.coat.key(),
                    self.coat.paints(),
                    step,
                    self.life,
                )
                .clone();
        }
        match (kit::find(self.model), step) {
            (Some(model), Some(step)) => motion::build_at(model, palette, step),
            (Some(model), None) => kit::build(model, palette).0,
            (None, _) => ReliefMesh::default(),
        }
    }
}

/// Whether a model is the same in every drawing of its loop. One that moves is told by its first
/// drawings, so only what stands still is looked at whole, and once.
fn still(model: &str, palette: &Palette) -> bool {
    let Some(model) = kit::find(model) else {
        return true;
    };
    let first = motion::build_at(model, palette, 0);
    (1..motion::STEPS).all(|step| motion::build_at(model, palette, step) == first)
}

/// One thing set down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stand {
    pub form: Form,
    pub at: Point,
    pub yaw: f32,
    pub scale: f32,
    /// Where in its loop it starts.
    pub beat: u32,
}

/// Where a thing is at one moment, and which drawing of its loop (`motion::WALKING` included).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub step: u32,
    pub at: Point,
    pub yaw: f32,
}

/// The shapes of a form made so far: standing, and walking for what walks.
#[derive(Default)]
struct Drawn {
    standing: [Option<Handle<Mesh>>; DRAWINGS],
    walking: [Option<Handle<Mesh>>; DRAWINGS],
}

impl Drawn {
    fn slot(&mut self, step: u32) -> &mut Option<Handle<Mesh>> {
        let n = ((step & !motion::WALKING) % motion::STEPS) as usize;
        if step & motion::WALKING != 0 {
            &mut self.walking[n]
        } else {
            &mut self.standing[n]
        }
    }

    fn any(&self) -> Option<&Handle<Mesh>> {
        self.standing.iter().chain(&self.walking).flatten().next()
    }
}

/// The paint of what stands on the ground: snow lies on it in winter.
pub fn matte(palette: &Palette) -> ToonMaterial {
    let cool = palette.get("muted_blue").unwrap_or(palette.ink);
    let snow = palette.get("water_foam").unwrap_or(palette.ink);
    ToonMaterial::new(Vec4::ONE, palette.ink, cool).with_snow(snow)
}

/// Whether a model is something that lives and moves: it shakes the snow off.
pub fn alive(model: &str) -> bool {
    model.starts_with("animal_") || matches!(model, "wild_heron" | "wild_butterflies")
}

/// What a system that shows things works with.
#[derive(SystemParam)]
pub struct Stage<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub paints: Option<Res<'w, Paints>>,
    pub time: Res<'w, Time>,
    library: ResMut<'w, Library>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<ToonMaterial>>,
    orbits: Query<'w, 's, &'static Orbit>,
}

/// The things of one kind on the island.
#[derive(Default)]
pub struct Troupe {
    forms: Vec<(Form, Drawn)>,
    stands: Vec<Stand>,
    /// For each thing, its form and whether it is shown yet as it stands.
    acts: Vec<(usize, bool)>,
    cast: Cast,
    /// Whether each model stands still, for those looked at so far.
    still: BTreeMap<&'static str, bool>,
    /// The drawings somebody in view is waiting for.
    behind: BTreeSet<(usize, u32)>,
    material: Option<Handle<ToonMaterial>>,
    /// The same paint for what is alive: snow does not settle on it.
    dry: Option<Handle<ToonMaterial>>,
    season: Option<Season>,
    /// Some shapes are no longer in use: let go of them once their things are gone.
    dropped: bool,
}

impl Troupe {
    /// Gives the troupe its one material, made by `make` the first time, in the light of the
    /// season: an island begun or loaded in winter has snow on its things too.
    pub fn dye(
        &mut self,
        stage: &mut Stage,
        season: Season,
        make: impl FnOnce(&Palette) -> ToonMaterial,
    ) {
        let Some(paints) = stage.paints.as_ref() else {
            return;
        };
        let material = self
            .material
            .get_or_insert_with(|| stage.materials.add(make(&paints.0)));
        let dry = self.dry.get_or_insert_with(|| {
            let same = stage.materials.get(&*material).cloned();
            let same = same.unwrap_or_else(|| matte(&paints.0));
            stage.materials.add(same.without_snow())
        });
        if self.season != Some(season) {
            for paint in [&*material, &*dry] {
                if let Some(mut material) = stage.materials.get_mut(paint) {
                    material.set_season(season);
                }
            }
            self.season = Some(season);
        }
    }

    /// Sets down exactly these things. The ones that are where they were keep what they show.
    pub fn set(&mut self, stage: &mut Stage, stands: Vec<Stand>) {
        let mut before: BTreeMap<Form, Drawn> =
            std::mem::take(&mut self.forms).into_iter().collect();
        let mut index = BTreeMap::new();
        for stand in &stands {
            index.entry(stand.form).or_insert_with(|| {
                let drawn = before.remove(&stand.form).unwrap_or_default();
                self.forms.push((stand.form, drawn));
                self.forms.len() - 1
            });
        }
        self.dropped |= !before.is_empty();
        self.behind.clear();
        self.acts = stands
            .iter()
            .enumerate()
            .map(|(n, stand)| {
                let same = self.stands.get(n) == Some(stand) && self.acts[n].1;
                (index[&stand.form], same)
            })
            .collect();
        self.cast.cut(&mut stage.commands, stands.len());
        self.stands = stands;
    }

    /// Shows everything in view as it is now. What lies out of view keeps the drawing and the
    /// place it has, and what never moves is not touched again once it stands.
    pub fn draw<K: Component + Clone>(
        &mut self,
        stage: &mut Stage,
        kind: &K,
        pose: impl Fn(usize, &Stand) -> Pose,
    ) {
        let (Some(material), Some(paints)) = (self.material.clone(), stage.paints.as_ref()) else {
            return;
        };
        let palette = &paints.0;
        let gaze = stage.orbits.iter().next().map(Gaze::of);
        let mut stock = Stock::new(palette);
        for (n, stand) in self.stands.iter().enumerate() {
            let (index, shown) = self.acts[n];
            let (form, drawn) = &mut self.forms[index];
            let still = !form.moves || self.still.get(form.model) == Some(&true);
            let seen = gaze.is_none_or(|gaze| gaze.holds(stand.at));
            if shown && (still || !seen) {
                continue;
            }
            let now = pose(n, stand);
            let step = if still { 0 } else { now.step };
            let wanted = drawn.slot(step).clone();
            if wanted.is_none() {
                self.behind.insert((index, step));
            }
            let shape = wanted
                // Its drawing is not made yet: the one it shows, or any other of the same thing.
                .or_else(|| shown.then(|| self.cast.shown(n).map(|copy| copy.shape.clone()))?)
                .or_else(|| drawn.any().cloned())
                .unwrap_or_else(|| {
                    let (library, meshes) = (&mut stage.library, &mut stage.meshes);
                    let made = make(form, 0, library, meshes, &mut stock, palette);
                    *drawn.slot(0) = Some(made.clone());
                    made
                });
            let copy = Copy::at(shape, now.at, now.yaw, stand.scale);
            let paint = match &self.dry {
                Some(dry) if alive(form.model) => dry,
                _ => &material,
            };
            self.cast.put(&mut stage.commands, kind, paint, n, copy);
            self.acts[n].1 = true;
        }
    }

    /// Makes some of the drawings that are missing, a few a frame, and lets go of what nobody
    /// shows. To be called every frame.
    pub fn work(&mut self, stage: &mut Stage) {
        if std::mem::take(&mut self.dropped) {
            stage.library.tidy();
        }
        let Some(paints) = stage.paints.as_ref() else {
            return;
        };
        let palette = &paints.0;
        let mut stock = Stock::new(palette);
        for _ in 0..A_FRAME {
            let Some((index, step)) = self.behind.pop_first() else {
                break;
            };
            let (form, drawn) = &mut self.forms[index];
            let still = *self
                .still
                .entry(form.model)
                .or_insert_with(|| still(form.model, palette));
            if still {
                // The one it was first shown in does for all.
                self.behind.retain(|(other, _)| *other != index);
                continue;
            }
            let (library, meshes) = (&mut stage.library, &mut stage.meshes);
            let made = make(form, step, library, meshes, &mut stock, palette);
            *drawn.slot(step) = Some(made);
        }
    }

    pub fn material(&self) -> Option<&Handle<ToonMaterial>> {
        self.material.as_ref()
    }

    pub fn is_empty(&self) -> bool {
        self.stands.is_empty()
    }
}

/// The shape of a form at a drawing, from the library.
fn make(
    form: &Form,
    step: u32,
    library: &mut Library,
    meshes: &mut Assets<Mesh>,
    stock: &mut Stock,
    palette: &Palette,
) -> Handle<Mesh> {
    let step = form.moves.then_some(step);
    library
        .shape(meshes, &form.name(step), || {
            form.shape(stock, palette, step)
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::super::{drawing, whereabouts, Dressing, DressingPlugin, Piece, Scene};
    use super::*;
    use crate::ground::Shape;
    use crate::library::A_DRAWING;
    use crate::scenery::Houses;
    use crate::seasons::Climate;
    use crate::sim::{Sim, SimClock};
    use crate::wild::{Wild, WildPlugin};
    use bevy::ecs::message::MessageCursor;
    use bevy::time::TimeUpdateStrategy;
    use std::time::{Duration, Instant};

    /// The game without a window, five drawings of the screen for each of the comic layer.
    fn app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::input::InputPlugin,
        ))
        .init_asset::<Mesh>()
        .init_asset::<Image>()
        .init_asset::<ToonMaterial>()
        .init_asset::<Font>()
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
            1.0 / 60.0,
        )))
        .add_plugins(crate::StrataPlugin::default())
        .add_plugins((DressingPlugin, WildPlugin));
        app.world_mut().resource_mut::<SimClock>().set_speed(0);
        app
    }

    fn look(app: &mut App, distance: f32, focus: Vec3) {
        let mut orbits = app.world_mut().query::<&mut Orbit>();
        for mut orbit in orbits.iter_mut(app.world_mut()) {
            (orbit.distance, orbit.focus) = (distance, focus);
        }
    }

    fn run(app: &mut App, frames: u32) {
        for _ in 0..frames {
            app.update();
        }
    }

    type Things = Vec<(Vec3, AssetId<Mesh>, Transform)>;

    fn shown<K: Component>(app: &mut App) -> Things {
        let world = app.world_mut();
        let mut found = world.query_filtered::<(&Mesh3d, &Transform), With<K>>();
        let mut all: Things = found
            .iter(world)
            .map(|(mesh, place)| (place.translation, mesh.0.id(), *place))
            .collect();
        sort(&mut all);
        all
    }

    fn sort(all: &mut Things) {
        all.sort_by(|a, b| {
            let key = |t: &Things, n: usize| t[n].0.to_array();
            let (a, b) = (vec![*a], vec![*b]);
            key(&a, 0)
                .partial_cmp(&key(&b, 0))
                .unwrap()
                .then(a[0].1.cmp(&b[0].1))
        });
    }

    fn dressed(app: &App) -> Vec<Piece> {
        let world = app.world().resource::<Sim>().world();
        let terrain = world.campaign().unwrap().terrain();
        let (houses, climate) = (Houses::of(world), Climate::of(world));
        let pieces = super::super::pieces(terrain, &climate, &houses, &Scene::of(world));
        super::super::settled(terrain, &pieces)
    }

    #[test]
    fn snow_settles_on_things_and_not_on_animals() {
        let animals = kit::Group::ALL
            .iter()
            .flat_map(|group| group.models())
            .filter(|model| model.id.starts_with("animal_"));
        assert!(animals.clone().count() > 5);
        assert!(animals.into_iter().all(|model| alive(model.id)));
        for id in ["prop_well", "wild_sea_rock", "nature_oak_bare"] {
            assert!(!alive(id), "{id}");
        }
    }

    #[test]
    fn a_shape_is_what_the_whole_mesh_draws_of_one_piece() {
        let palette = Palette::load().unwrap();
        let mut stock = Stock::new(&palette);
        for (model, coat) in [
            ("animal_hen", Coat::Chick),
            ("animal_dog", Coat::Grey),
            ("prop_well", Coat::Worn(2)),
            ("animal_sheep", Coat::Grown),
        ] {
            let piece = Piece {
                model,
                at: [0.0; 3],
                yaw: 0.0,
                beat: 0,
                scale: 1.0,
                coat,
            };
            let form = Form::new(model, coat, (stages::PARTS, 0), true);
            for step in [0, 5] {
                let whole = super::super::mesh(&palette, &[piece], Some(step));
                assert_eq!(
                    form.shape(&mut stock, &palette, Some(step)),
                    whole,
                    "{model}"
                );
            }
        }
        // A name for everything the shape depends on.
        let form = |coat, life, moves| Form::new("building_mill", coat, life, moves);
        let mut names = BTreeSet::new();
        for form in [
            form(Coat::Grown, (stages::PARTS, 0), true),
            form(Coat::Grey, (stages::PARTS, 0), true),
            form(Coat::Worn(1), (stages::PARTS, 0), true),
            form(Coat::Grown, (3, 0), true),
            Form {
                centred: false,
                ..form(Coat::Grown, (stages::PARTS, 0), true)
            },
        ] {
            for step in [None, Some(0), Some(1), Some(1 | motion::WALKING)] {
                assert!(names.insert(form.name(step)), "{}", form.name(step));
            }
        }
        assert!(
            !form(Coat::Grown, (3, 0), true).moves,
            "half a mill does not turn"
        );
        assert!(still("prop_barrel", &palette));
        assert!(!still("animal_hen", &palette) && !still("building_mill", &palette));
    }

    #[test]
    fn in_view_every_piece_shows_its_own_drawing_in_its_own_place() {
        let mut app = app();
        app.update();
        // From as high as anything is seen to move, for long enough to have made every drawing.
        let town = app.world().resource::<Sim>().town_point(0).unwrap();
        look(&mut app, 34.0, town);
        let mut orbits = app.world_mut().query::<&Orbit>();
        let gaze = Gaze::of(orbits.iter(app.world()).next().unwrap());
        run(&mut app, 60 * 40);
        let mut walkers = 0;
        for _ in 0..4 {
            run(&mut app, 47);
            let seconds = crate::people::stepped(app.world().resource::<Time>().elapsed_secs());
            let step = motion::step_at(seconds);
            let palette = Palette::load().unwrap();
            let pieces = dressed(&app);
            let want: Vec<_> = {
                let world = app.world().resource::<Sim>().world();
                let terrain = world.campaign().unwrap().terrain();
                let shape = Shape::of(terrain);
                pieces
                    .iter()
                    .filter(|piece| gaze.holds(piece.at))
                    .map(|piece| {
                        let (at, yaw) = whereabouts(piece, seconds, Some((terrain, &shape)));
                        let form = Form::new(piece.model, piece.coat, (stages::PARTS, 0), true);
                        let step = drawing(piece, step, seconds);
                        walkers += usize::from(step & motion::WALKING != 0);
                        let still = still(piece.model, &palette);
                        let place = Copy::at(Handle::default(), at, yaw, piece.scale).place;
                        (form.name(Some(if still { 0 } else { step })), place)
                    })
                    .collect()
            };
            let mut all: Things = Vec::new();
            app.world_mut()
                .resource_scope(|world, mut library: Mut<Library>| {
                    let mut meshes = world.resource_mut::<Assets<Mesh>>();
                    for (name, place) in &want {
                        let shape = library
                            .shape(&mut meshes, name, || panic!("{name} was not made"))
                            .unwrap();
                        all.push((place.translation, shape.id(), *place));
                    }
                });
            let shown = shown::<Dressing>(&mut app);
            assert_eq!(shown.len(), pieces.len(), "each piece once");
            assert!(all.len() > 100, "{} in view", all.len());
            for thing in &all {
                assert!(shown.contains(thing), "{thing:?}");
            }
        }
        assert!(walkers > 0, "some animal was seen to walk");
    }

    #[test]
    fn nothing_moves_out_of_view_and_no_shape_is_sent_twice() {
        let mut app = app();
        app.update();
        let town = app.world().resource::<Sim>().town_point(0).unwrap();
        look(&mut app, 3.0, town);
        // The camera arrives: whatever is missing is made while everything stays on show.
        let count = dressed(&app).len();
        for _ in 0..120 {
            app.update();
            assert_eq!(shown::<Dressing>(&mut app).len(), count);
        }
        // Every piece of the wild is there once too, near or far.
        let wild = {
            let world = app.world().resource::<Sim>().world();
            let terrain = world.campaign().unwrap().terrain();
            {
                let climate = Climate::of(world);
                let roads = crate::roads::Roads::of(terrain, &climate);
                crate::wild::pieces(terrain, &climate, &roads).len()
            }
        };
        assert_eq!(shown::<Wild>(&mut app).len(), wild);
        let mut orbits = app.world_mut().query::<&Orbit>();
        let gaze = Gaze::of(orbits.iter(app.world()).next().unwrap());
        let (before, wild) = (shown::<Dressing>(&mut app), shown::<Wild>(&mut app));
        run(&mut app, 60 * 20);
        let far = |things: Things| -> Things {
            let out = |at: &Vec3| !gaze.holds(at.to_array());
            things.into_iter().filter(|(at, _, _)| out(at)).collect()
        };
        assert!(before != shown::<Dressing>(&mut app), "the town is alive");
        let after = far(shown::<Dressing>(&mut app));
        assert!(!after.is_empty());
        // An animal may graze across the rim of the view: what was well outside stays.
        let kept = after.iter().filter(|thing| before.contains(thing)).count();
        assert!(kept + 2 >= after.len(), "{kept} of {}", after.len());
        assert_eq!(far(wild), far(shown::<Wild>(&mut app)));
        // With every drawing made, a loop sends nothing to the card.
        let mut seen = MessageCursor::<AssetEvent<Mesh>>::default();
        seen.clear(app.world().resource::<Messages<AssetEvent<Mesh>>>());
        let ours: BTreeSet<_> = shown::<Dressing>(&mut app).iter().map(|t| t.1).collect();
        run(&mut app, 60);
        let events = app.world().resource::<Messages<AssetEvent<Mesh>>>();
        for event in seen.read(events) {
            if let AssetEvent::Modified { id } | AssetEvent::Added { id } = event {
                assert!(!ours.contains(id), "a shape was sent again");
            }
        }
    }

    #[test]
    fn another_island_takes_the_old_ones_things_away() {
        let mut app = app();
        run(&mut app, 30);
        for seed in [7, 42] {
            app.world_mut()
                .resource_mut::<Sim>()
                .start(seed, strata_sim::campaign::Difficulty::Gentle);
            run(&mut app, 30);
            let pieces = dressed(&app);
            let things = shown::<Dressing>(&mut app);
            assert_eq!(things.len(), pieces.len());
            // Each thing is near a piece of this island, and none is left of the other.
            for (at, _, _) in &things {
                let near = |piece: &Piece| (piece.at[0] - at.x).hypot(piece.at[2] - at.z) < 0.1;
                assert!(pieces.iter().any(near), "a thing of another island at {at}");
            }
        }
        // The shapes that only the other islands had were let go.
        let mut library = app.world_mut().resource_mut::<Library>();
        let shapes = library.len();
        library.tidy();
        assert_eq!(library.len(), shapes);
    }

    #[test]
    fn signs_and_yards_move_by_changing_shape_and_go_when_they_are_over() {
        use crate::crisis::{self, CrisisSigns, Signs};
        use crate::yard::{self, Yard, YardMesh};
        let mut app = app();
        app.add_plugins((crisis::CrisisPlugin, yard::YardPlugin))
            .insert_resource(crisis::Preview(Some(Signs::EVERY)))
            .insert_resource(yard::Preview(Some(Yard::FULL)));
        app.update();
        let town = app.world().resource::<Sim>().town_point(0).unwrap();
        look(&mut app, 34.0, town);
        run(&mut app, 60 * 5);
        let world = app.world().resource::<Sim>().world();
        let settled = Climate::of(world).settled.iter().filter(|on| **on).count();
        assert_eq!(shown::<CrisisSigns>(&mut app).len(), 5 * settled);
        let mut seen = MessageCursor::<AssetEvent<Mesh>>::default();
        seen.clear(app.world().resource::<Messages<AssetEvent<Mesh>>>());
        let (signs, yards) = (shown::<CrisisSigns>(&mut app), shown::<YardMesh>(&mut app));
        run(&mut app, 20);
        let (later, turned) = (shown::<CrisisSigns>(&mut app), shown::<YardMesh>(&mut app));
        // Smoke climbs and sails turn, all of them where they were.
        let places = |things: &Things| things.iter().map(|t| t.2).collect::<Vec<_>>();
        assert!(signs != later && yards != turned);
        assert_eq!(places(&signs), places(&later));
        assert_eq!(places(&yards), places(&turned));
        let ours: BTreeSet<_> = later.iter().chain(&turned).map(|t| t.1).collect();
        let events = app.world().resource::<Messages<AssetEvent<Mesh>>>();
        for event in seen.read(events) {
            if let AssetEvent::Modified { id } | AssetEvent::Added { id } = event {
                assert!(!ours.contains(id), "a shape was sent again");
            }
        }
        // Calm again, and with nothing built but what the simulation says.
        app.insert_resource(crisis::Preview(None))
            .insert_resource(yard::Preview(None));
        run(&mut app, 20);
        assert_eq!(shown::<CrisisSigns>(&mut app).len(), 0);
        assert!(shown::<YardMesh>(&mut app).len() < yards.len());
    }

    #[test]
    fn arriving_at_a_town_is_spread_over_frames() {
        let mut app = app();
        app.update();
        app.world_mut().resource_mut::<Sim>().skip_days(30 * 336);
        let away = Vec3::new(500.0, 0.0, 500.0);
        look(&mut app, 3.0, away);
        run(&mut app, 60);
        let mut quiet = Duration::ZERO;
        for _ in 0..60 {
            let start = Instant::now();
            app.update();
            quiet = quiet.max(start.elapsed());
        }
        for (distance, name) in [(5.0, "calle"), (105.0, "isla")] {
            let town = app.world().resource::<Sim>().town_point(0).unwrap();
            look(&mut app, distance, town);
            let shapes = app.world().resource::<Library>().len();
            let mut last = shapes;
            let (mut worst, mut settled) = (Duration::ZERO, 0);
            for frame in 0..600 {
                let start = Instant::now();
                app.update();
                worst = worst.max(start.elapsed());
                let now = app.world().resource::<Library>().len();
                // Two casts share the frame, and the woods and the towns, each with its few.
                assert!(
                    now - last <= 2 * (A_FRAME + A_DRAWING),
                    "{} at once",
                    now - last
                );
                if now != last {
                    settled = frame;
                }
                last = now;
            }
            println!(
                "{name}: {} formas nuevas, peor cuadro {worst:?} (sin nada {quiet:?}), hasta el cuadro {settled}",
                last - shapes
            );
        }
    }
}
