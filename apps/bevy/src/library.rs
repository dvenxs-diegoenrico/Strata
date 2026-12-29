//! Every shape once. A shape (a model of the kit in one coat, at one drawing of its loop) is made
//! the first time something needs it and kept as one mesh; every copy on the island is an entity
//! that points to it, so the card draws the copies together and nothing is sent to it again.
//! What moves changes which drawing it points to, instead of being built and sent anew.
use std::collections::BTreeMap;

use bevy::prelude::*;

use crate::camera::Orbit;
use crate::look::ToonMaterial;
use crate::pack::pack;
use crate::relief::ReliefMesh;
use crate::scenery::Point;
use crate::seasons::Season;
use crate::sim::Sim;
use crate::Shown;

/// The shapes made so far, by name. The name says everything the shape depends on.
#[derive(Resource, Default)]
pub struct Library {
    shapes: BTreeMap<String, Handle<Mesh>>,
}

impl Library {
    /// The shape called `name`, made now if nobody had asked for it. `None` for one with nothing
    /// to draw.
    pub fn shape(
        &mut self,
        meshes: &mut Assets<Mesh>,
        name: &str,
        make: impl FnOnce() -> ReliefMesh,
    ) -> Option<Handle<Mesh>> {
        if let Some(handle) = self.shapes.get(name) {
            return Some(handle.clone()).filter(|handle| *handle != Handle::default());
        }
        let made = make();
        let handle = if made.positions.is_empty() {
            Handle::default()
        } else {
            meshes.add(pack(made))
        };
        self.shapes.insert(name.to_string(), handle.clone());
        Some(handle).filter(|handle| *handle != Handle::default())
    }

    /// Lets go of the shapes that nothing on the island shows any more, such as those of an era
    /// gone by. For when the island changes, not for every drawing: it looks at all of them.
    pub fn tidy(&mut self) {
        self.shapes.retain(|_, handle| match handle {
            Handle::Strong(kept) => std::sync::Arc::strong_count(kept) > 1,
            Handle::Uuid(..) => true,
        });
    }

    /// Whether a shape is already made, for those who make only a few at a time.
    pub fn has(&self, name: &str) -> bool {
        self.shapes.contains_key(name)
    }

    pub fn len(&self) -> usize {
        self.shapes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }
}

/// Lets go of last season's shapes once a season turns or a new island comes. It waits a moment,
/// for everything that is drawn at twelve drawings a second to have changed over.
pub(crate) fn tidy_after_the_turn(
    time: Res<Time>,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut library: ResMut<Library>,
    mut seen: Local<Option<(u32, Season)>>,
    mut due: Local<Option<f32>>,
) {
    let now = (sim.generation(), shown.climate.season);
    if *seen != Some(now) {
        *seen = Some(now);
        *due = Some(time.elapsed_secs() + 0.5);
    }
    if due.is_some_and(|due| time.elapsed_secs() >= due) {
        *due = None;
        library.tidy();
    }
}

/// One copy of a shape on the island.
#[derive(Clone, Debug, PartialEq)]
pub struct Copy {
    pub shape: Handle<Mesh>,
    pub place: Transform,
}

impl Copy {
    /// Set down as `kit::place_scaled` sets a model down, which turns the other way from Bevy.
    pub fn at(shape: Handle<Mesh>, at: Point, yaw: f32, scale: f32) -> Self {
        Self {
            shape,
            place: Transform::from_translation(Vec3::from_array(at))
                .with_rotation(Quat::from_rotation_y(-yaw))
                .with_scale(Vec3::splat(scale)),
        }
    }
}

/// The entities that show one kind of thing. It keeps them from one drawing to the next and
/// touches only those whose shape or place changed.
#[derive(Default)]
pub struct Cast {
    on: Vec<(Entity, Copy)>,
    /// The paint each was last given.
    paint: Vec<AssetId<ToonMaterial>>,
}

impl Cast {
    /// Shows exactly `wanted`, each with the marker `kind`. Copies are matched by their order.
    pub fn show<K: Component + Clone>(
        &mut self,
        commands: &mut Commands,
        kind: &K,
        material: &Handle<ToonMaterial>,
        wanted: impl IntoIterator<Item = Copy>,
    ) {
        let mut count = 0;
        for copy in wanted {
            match self.on.get_mut(count) {
                Some((entity, shown)) => {
                    if shown.shape != copy.shape {
                        commands.entity(*entity).insert(Mesh3d(copy.shape.clone()));
                    }
                    if shown.place != copy.place {
                        commands.entity(*entity).insert(copy.place);
                    }
                    if self.paint[count] != material.id() {
                        commands
                            .entity(*entity)
                            .insert(MeshMaterial3d(material.clone()));
                        self.paint[count] = material.id();
                    }
                    *shown = copy;
                }
                None => {
                    let entity = commands
                        .spawn((
                            kind.clone(),
                            Mesh3d(copy.shape.clone()),
                            MeshMaterial3d(material.clone()),
                            copy.place,
                        ))
                        .id();
                    self.on.push((entity, copy));
                    self.paint.push(material.id());
                }
            }
            count += 1;
        }
        self.cut(commands, count);
    }

    /// Gives copy `n` another drawing and leaves the rest as they are: for casts of thousands
    /// in which a few move.
    pub fn redraw(&mut self, commands: &mut Commands, n: usize, shape: Handle<Mesh>) {
        if let Some((entity, shown)) = self.on.get_mut(n) {
            if shown.shape != shape {
                commands.entity(*entity).insert(Mesh3d(shape.clone()));
                shown.shape = shape;
            }
        }
    }

    /// Shows `copy` as the `n`th, touching no other: a new entity when `n` is one past the last.
    /// For a cast most of which stays as it is from one drawing to the next.
    pub fn put<K: Component + Clone>(
        &mut self,
        commands: &mut Commands,
        kind: &K,
        material: &Handle<ToonMaterial>,
        n: usize,
        copy: Copy,
    ) {
        let Some((entity, shown)) = self.on.get_mut(n) else {
            debug_assert_eq!(n, self.on.len(), "the cast grows one by one");
            let entity = commands
                .spawn((
                    kind.clone(),
                    Mesh3d(copy.shape.clone()),
                    MeshMaterial3d(material.clone()),
                    copy.place,
                ))
                .id();
            self.on.push((entity, copy));
            self.paint.push(material.id());
            return;
        };
        if shown.shape != copy.shape {
            commands.entity(*entity).insert(Mesh3d(copy.shape.clone()));
        }
        if shown.place != copy.place {
            commands.entity(*entity).insert(copy.place);
        }
        if self.paint[n] != material.id() {
            commands
                .entity(*entity)
                .insert(MeshMaterial3d(material.clone()));
            self.paint[n] = material.id();
        }
        *shown = copy;
    }

    /// What the `n`th shows now.
    pub fn shown(&self, n: usize) -> Option<&Copy> {
        self.on.get(n).map(|(_, copy)| copy)
    }

    /// Takes everything away, as when the island it stood on is gone.
    pub fn clear(&mut self, commands: &mut Commands) {
        self.cut(commands, 0);
    }

    /// Keeps the first `count` and takes the rest away.
    pub fn cut(&mut self, commands: &mut Commands, count: usize) {
        self.paint.truncate(count);
        for (entity, _) in self.on.drain(count.min(self.on.len())..) {
            commands.entity(entity).despawn();
        }
    }

    pub fn len(&self) -> usize {
        self.on.len()
    }

    pub fn is_empty(&self) -> bool {
        self.on.is_empty()
    }
}

/// The ground the camera is looking at. What lies outside need not move: nobody would see it.
#[derive(Clone, Copy, Debug)]
pub struct Gaze {
    centre: Vec2,
    reach: f32,
}

/// The most shapes woods and towns each make in one drawing because the camera moved: what is
/// missing when it jumps to a town is made over the next few, and until then it shows as it was.
pub const A_DRAWING: usize = 8;

impl Gaze {
    /// How far round its focus a camera sees things move, for each unit it stands away.
    const SPREAD: f32 = 1.6;
    /// From farther than this nothing is seen to move: a step of it is less than an art pixel.
    const HIGH: f32 = 34.0;

    pub fn of(orbit: &Orbit) -> Self {
        Self {
            centre: orbit.focus.xz(),
            reach: if orbit.distance > Self::HIGH {
                0.0
            } else {
                orbit.distance * Self::SPREAD + 1.0
            },
        }
    }

    pub fn holds(&self, at: Point) -> bool {
        self.centre.distance_squared(Vec2::new(at[0], at[2])) < self.reach * self.reach
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;
    use crate::palette::Palette;
    use bevy::ecs::world::CommandQueue;

    #[derive(Component, Clone)]
    struct Kind;

    fn sheep(palette: &Palette) -> ReliefMesh {
        kit::build(kit::find("animal_sheep").unwrap(), palette).0
    }

    #[test]
    fn a_shape_is_made_once_and_let_go_when_nothing_shows_it() {
        let palette = Palette::load().unwrap();
        let (mut library, mut meshes) = (Library::default(), Assets::<Mesh>::default());
        let first = library.shape(&mut meshes, "sheep", || sheep(&palette));
        let again = library.shape(&mut meshes, "sheep", || panic!("made twice"));
        assert!(first.is_some() && first == again);
        assert_eq!(meshes.len(), 1);
        assert_eq!(library.shape(&mut meshes, "air", ReliefMesh::default), None);
        assert_eq!(
            library.shape(&mut meshes, "air", || panic!("made twice")),
            None
        );
        library.tidy();
        assert!(library.shapes.contains_key("sheep"));
        drop((first, again));
        library.tidy();
        assert!(!library.shapes.contains_key("sheep"));
    }

    #[test]
    fn a_copy_stands_where_the_kit_would_have_built_it() {
        let palette = Palette::load().unwrap();
        let part = sheep(&palette);
        let mut built = ReliefMesh::default();
        kit::place_scaled(&mut built, &part, [3.0, 0.4, -2.0], 0.8, 0.7);
        let copy = Copy::at(Handle::default(), [3.0, 0.4, -2.0], 0.8, 0.7);
        for (p, q) in part.positions.iter().zip(&built.positions) {
            let there = copy.place.transform_point(Vec3::from_array(*p));
            assert!(there.distance(Vec3::from_array(*q)) < 1e-5, "{there} {q:?}");
        }
    }

    #[test]
    fn a_cast_keeps_its_entities_and_drops_the_ones_left_over() {
        let mut world = World::new();
        let mut cast = Cast::default();
        let material = Handle::default();
        let copy = |x: f32| Copy::at(Handle::default(), [x, 0.0, 0.0], 0.0, 1.0);
        let mut show = |world: &mut World, xs: &[f32]| {
            let mut queue = CommandQueue::default();
            let mut commands = Commands::new(&mut queue, world);
            cast.show(&mut commands, &Kind, &material, xs.iter().map(|&x| copy(x)));
            queue.apply(world);
            cast.on
                .iter()
                .map(|(entity, _)| *entity)
                .collect::<Vec<_>>()
        };
        let three = show(&mut world, &[1.0, 2.0, 3.0]);
        let two = show(&mut world, &[1.0, 5.0]);
        assert_eq!(three[..2], two[..]);
        assert!(world.get_entity(three[2]).is_err());
        assert_eq!(world.get::<Transform>(two[1]).unwrap().translation.x, 5.0);
    }

    #[test]
    fn from_on_high_nothing_is_seen_to_move() {
        let mut orbit = Orbit::new(Vec2::splat(50.0));
        let here = [orbit.focus.x, 0.0, orbit.focus.z];
        orbit.distance = 34.0;
        assert!(Gaze::of(&orbit).holds(here));
        orbit.distance = 35.0;
        assert!(!Gaze::of(&orbit).holds(here));
    }
}
