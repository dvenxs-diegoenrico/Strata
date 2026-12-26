//! The sea as a mirror. A second camera, the main one flipped through the plane of the water,
//! draws the island into an image of its own; the sea's material reads that image at the very
//! pixel it is drawing, which is where the reflection of the world falls (a point of the plane
//! is its own mirror image). What lies under the water is cut away by the camera's near plane.
//!
//! Only what lies in the plane `y = 0` can use it: the sea and the open sea beyond the map.
//! Streams run downhill and take the color of the sky instead.
use bevy::camera::visibility::RenderLayers;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::view::Msaa;

use crate::camera::Orbit;
use crate::hd2d::HdLook;
use crate::look::{PixelView, ToonMaterial};
use crate::palette::Palette;

/// The layer the water is on: the main camera sees it, the mirror does not, since a mirror that
/// drew itself would be reading the image it writes.
pub const WATER_LAYER: usize = 1;

/// Marks the meshes that lie in the plane of the sea and reflect.
#[derive(Component)]
pub struct Sea;

/// The camera under the water.
#[derive(Component)]
pub struct MirrorCamera;

/// The image the mirrored camera draws into, the size of the art-pixel image.
#[derive(Resource)]
pub struct Reflection(pub Handle<Image>);

pub struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (layer_the_sea, give_reflection))
            // After every system that moves the camera, the pixel grid's included.
            .add_systems(
                PostUpdate,
                follow.before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

/// The camera flipped through the plane `y = 0`.
pub fn mirrored(camera: &Transform) -> Transform {
    let flip = Mat4::from_scale(Vec3::new(1.0, -1.0, 1.0));
    Transform::from_matrix(flip * camera.to_matrix())
}

/// The plane of the sea as the mirrored camera sees it, for its near clip: what is above the
/// water is kept, what is below it is cut.
pub fn water_plane(mirror: &Transform) -> Vec4 {
    let plane = mirror.to_matrix().transpose() * Vec4::new(0.0, 1.0, 0.0, 0.0);
    plane / plane.truncate().length().max(1e-6)
}

/// Makes the mirrored camera for the art-pixel view (`look` calls it once the view exists).
pub fn spawn(commands: &mut Commands, image: Handle<Image>, sky: Color) {
    commands.spawn((
        MirrorCamera,
        Camera3d::default(),
        Camera {
            order: -1,
            // Flipping the world turns every face inside out.
            invert_culling: true,
            clear_color: ClearColorConfig::Custom(sky),
            ..default()
        },
        RenderTarget::Image(image.clone().into()),
        Msaa::Off,
        RenderLayers::layer(0),
    ));
    commands.insert_resource(Reflection(image));
}

/// What the sea reflects where there is no land: the palette's pale sky.
pub fn sky(palette: &Palette) -> Color {
    palette.get("water_foam").map_or(Color::WHITE, crate::color)
}

fn layer_the_sea(mut commands: Commands, seas: Query<Entity, Added<Sea>>) {
    for sea in &seas {
        commands
            .entity(sea)
            .insert(RenderLayers::layer(WATER_LAYER));
    }
}

/// Hands the reflection to the sea's materials, again whenever the image changes size.
fn give_reflection(
    reflection: Option<Res<Reflection>>,
    view: Option<Res<PixelView>>,
    look: Res<HdLook>,
    seas: Query<&MeshMaterial3d<ToonMaterial>, With<Sea>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut size: Local<UVec2>,
) {
    let (Some(reflection), Some(view)) = (reflection, view) else {
        return;
    };
    let resized = *size != view.grid.size;
    *size = view.grid.size;
    let strength = if look.enabled { 1.0 } else { 0.0 };
    for sea in &seas {
        let stale = materials.get(&sea.0).is_some_and(|material| {
            resized || material.reflection.is_none() || material.look.surface.w != strength
        });
        if stale {
            if let Some(mut material) = materials.get_mut(&sea.0) {
                material.reflection = Some(reflection.0.clone());
                material.look.surface.w = strength;
            }
        }
    }
}

type PlayersEye = (With<Orbit>, Without<MirrorCamera>);
type MirrorView<'a> = (&'a mut Transform, &'a mut Projection, &'a mut Camera);

fn follow(
    look: Res<HdLook>,
    main: Query<(&Transform, &Projection), PlayersEye>,
    mut mirrors: Query<MirrorView, With<MirrorCamera>>,
) {
    let Ok((eye, lens)) = main.single() else {
        return;
    };
    for (mut transform, mut projection, mut camera) in &mut mirrors {
        if camera.is_active != look.enabled {
            camera.is_active = look.enabled;
        }
        *transform = mirrored(eye);
        if let Projection::Perspective(lens) = lens {
            *projection = Projection::Perspective(PerspectiveProjection {
                near_clip_plane: water_plane(&transform),
                ..lens.clone()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::CameraProjection;

    fn eye() -> Transform {
        Transform::from_xyz(4.0, 6.0, 9.0).looking_at(Vec3::new(1.0, 0.0, -2.0), Vec3::Y)
    }

    #[test]
    fn a_point_of_the_water_falls_on_the_same_pixel_in_both_views() {
        let (eye, lens) = (eye(), PerspectiveProjection::default());
        let mirror = mirrored(&eye);
        let clip = PerspectiveProjection {
            aspect_ratio: 1.5,
            ..lens
        }
        .get_clip_from_view();
        let on_screen = |camera: &Transform, p: Vec3| {
            clip.project_point3(camera.to_matrix().inverse().transform_point3(p))
                .truncate()
        };
        for p in [
            Vec3::ZERO,
            Vec3::new(3.0, 0.0, -5.0),
            Vec3::new(-2.0, 0.0, 1.0),
        ] {
            let (a, b) = (on_screen(&eye, p), on_screen(&mirror, p));
            assert!(a.distance(b) < 1e-4, "{p}: {a} and {b}");
        }
        // A tower's top in the mirror is where its image under the water is in the main view.
        let (top, image) = (Vec3::new(1.0, 2.0, -3.0), Vec3::new(1.0, -2.0, -3.0));
        assert!(on_screen(&mirror, top).distance(on_screen(&eye, image)) < 1e-4);
        assert!((mirror.translation - Vec3::new(4.0, -6.0, 9.0)).length() < 1e-4);
    }

    #[test]
    fn the_mirror_sees_what_is_above_the_water_and_nothing_under_it() {
        let mirror = mirrored(&eye());
        let plane = water_plane(&mirror);
        let side =
            |p: Vec3| plane.dot(mirror.to_matrix().inverse().transform_point3(p).extend(1.0));
        for (x, z) in [(0.0, 0.0), (5.0, -7.0), (-3.0, 2.0)] {
            assert!((side(Vec3::new(x, 1.0, z)) - 1.0).abs() < 1e-3);
            assert!(side(Vec3::new(x, -0.5, z)) < 0.0);
            assert!(side(Vec3::new(x, 0.0, z)).abs() < 1e-3);
        }
    }
}
