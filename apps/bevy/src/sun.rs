//! The one light of the world, and what it costs. The scene is drawn again for every step of its
//! shadows and for every eye that sees them, so there are as few steps as the view needs, and
//! the mirror of the sea (`mirror`) has a sun of its own that throws none.
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::light::{CascadeShadowConfig, CascadeShadowConfigBuilder, NotShadowCaster};
use bevy::prelude::*;

use crate::camera::Orbit;
use crate::WorldPart;

/// The layer of the sun and of all that throws a shadow in it. The main camera is on it.
pub const SUN_LAYER: usize = 2;
/// The layer of the mirror's sun, which only the mirror is on.
pub const MIRROR_SUN_LAYER: usize = 3;

/// Steps of the shadows: each is a map of its own, for which the scene is drawn once more.
const STEPS: usize = 3;

pub struct SunPlugin;

impl Plugin for SunPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, reach_of_shadows).add_systems(
            PostUpdate,
            layer_the_casters.before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// One dominant light for the whole world, from the top left (palette notes, Biblia v2 §6), and
/// the same one for the mirror. `sky` moves and colors both.
pub fn raise(commands: &mut Commands) {
    let from = Transform::from_xyz(-30.0, 40.0, -18.0).looking_at(Vec3::ZERO, Vec3::Y);
    for (shadows, layer) in [(true, SUN_LAYER), (false, MIRROR_SUN_LAYER)] {
        commands.spawn((
            WorldPart,
            DirectionalLight {
                illuminance: 9_000.0,
                shadow_maps_enabled: shadows,
                ..default()
            },
            steps(reach(105.0)),
            RenderLayers::layer(layer),
            from,
        ));
    }
}

/// How far from the eye shadows are drawn, and where their first and finest step ends, for a
/// camera this far from its focus. It moves in jumps, so that the shadows hold still in a zoom.
fn reach(distance: f32) -> (f32, f32) {
    let mut held = 10.0;
    while held < distance {
        held *= 1.25;
    }
    ((held * 1.2_f32).max(24.0), (held * 2.4 + 60.0).min(320.0))
}

fn steps((first, last): (f32, f32)) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        num_cascades: STEPS,
        first_cascade_far_bound: first,
        maximum_distance: last,
        ..default()
    }
    .build()
}

fn reach_of_shadows(
    cameras: Query<&Orbit>,
    mut lights: Query<(&DirectionalLight, &mut CascadeShadowConfig)>,
    mut last: Local<(f32, f32)>,
) {
    let Some(orbit) = cameras.iter().next() else {
        return;
    };
    let now = reach(orbit.distance);
    for (light, mut config) in &mut lights {
        if light.shadow_maps_enabled && (*last != now || config.is_added()) {
            *config = steps(now);
        }
    }
    *last = now;
}

type NewCaster = (
    Added<Mesh3d>,
    Without<RenderLayers>,
    Without<NotShadowCaster>,
);

/// Puts everything solid in the sun, so that it throws its shadow there.
fn layer_the_casters(mut commands: Commands, casters: Query<Entity, NewCaster>) {
    for caster in &casters {
        commands
            .entity(caster)
            .insert(RenderLayers::from_layers(&[0, SUN_LAYER]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shadows_reach_as_far_as_the_view_and_hold_still_between_jumps() {
        for distance in [6.0, 14.0, 34.0, 60.0, 105.0, 160.0] {
            let (first, last) = reach(distance);
            assert!(
                first < last && last <= 320.0,
                "{distance}: {first} to {last}"
            );
            assert!(last >= (distance * 2.0).min(320.0));
            assert_eq!(steps((first, last)).bounds.len(), STEPS);
        }
        assert_eq!(reach(14.0), reach(15.0));
        assert_eq!(reach(105.0).1, 320.0);
    }

    #[test]
    fn only_the_sun_the_mirror_does_not_see_throws_shadows() {
        let mut app = App::new();
        app.add_systems(Startup, |mut commands: Commands| raise(&mut commands));
        app.update();
        let world = app.world_mut();
        let mirror = RenderLayers::from_layers(&[0, MIRROR_SUN_LAYER]);
        let mut seen = Vec::new();
        for (light, layers) in world
            .query::<(&DirectionalLight, &RenderLayers)>()
            .iter(world)
        {
            seen.push((light.shadow_maps_enabled, layers.intersects(&mirror)));
        }
        seen.sort();
        assert_eq!(seen, [(false, true), (true, false)]);
    }
}
