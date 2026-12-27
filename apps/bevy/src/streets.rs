//! The towns' halls and houses. Every home in the same state (the model, the town's paint, how
//! far up it is, how weathered or how long empty) shows one shared drawing; only the footings and
//! the yards, which are cut to the ground of each spot, are a small mesh of their own for each
//! town. When a town changes, only what changed in that town is touched.
use bevy::prelude::*;
use strata_sim::demo_world::MAX_TOWNS;

use crate::library::{Cast, Copy, Library};
use crate::relief::ReliefMesh;
use crate::scenery::{self, Building, Stock};
use crate::sim::Sim;
use crate::{Matte, Paints, Shown, Towns};

/// One town as it is shown.
#[derive(Default)]
struct Street {
    buildings: Vec<Building>,
    cast: Cast,
    /// Its footings and yards.
    ground: Cast,
}

/// What is shown of every town, and what it was last worked out from.
#[derive(Default)]
pub(crate) struct Kept {
    island: Option<u32>,
    shown: Option<Shown>,
    streets: [Street; MAX_TOWNS],
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn show_towns(
    mut commands: Commands,
    sim: Res<Sim>,
    shown: Res<Shown>,
    paints: Res<Paints>,
    matte: Res<Matte>,
    mut library: ResMut<Library>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut kept: Local<Kept>,
) {
    let Some(campaign) = sim.world().campaign() else {
        return;
    };
    let (terrain, palette) = (campaign.terrain(), &paints.0);
    let kept = &mut *kept;
    if kept.island != Some(sim.generation()) {
        kept.island = Some(sim.generation());
        kept.shown = None;
        for street in &mut kept.streets {
            street.cast.clear(&mut commands);
            street.ground.clear(&mut commands);
            street.buildings.clear();
        }
    }
    if kept.shown.as_ref() == Some(&*shown) {
        return;
    }
    kept.shown = Some(*shown);
    let mut stock = Stock::new(palette);
    for (town, street) in kept.streets.iter_mut().enumerate() {
        let tiles = scenery::building_tiles(terrain, &shown.climate, town);
        let now = scenery::buildings(terrain, &shown.climate, &shown.houses, town, &tiles);
        if now == street.buildings {
            continue;
        }
        let mut ground = ReliefMesh::default();
        let earth = palette.town.side.linear();
        let mut copies = Vec::with_capacity(now.len());
        for building in &now {
            let at = building.lay(&mut ground, terrain, &mut stock, earth);
            let name = building.name();
            let drawn = library.shape(&mut meshes, &name, || building.drawn(&mut stock).clone());
            copies.extend(drawn.map(|shape| Copy::at(shape, at, building.yaw, building.size)));
        }
        street.cast.show(&mut commands, &Towns, &matte.0, copies);
        // Measured from the hall and not from the middle of the island, like any other shape.
        let ground = now.first().map(|hall| {
            for p in &mut ground.positions {
                *p = scenery::sub(*p, hall.at);
            }
            Copy::at(meshes.add(crate::pack::pack(ground)), hall.at, 0.0, 1.0)
        });
        street.ground.show(&mut commands, &Towns, &matte.0, ground);
        street.buildings = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;
    use crate::scenery::Lot;
    use std::collections::{BTreeMap, BTreeSet};

    #[test]
    fn homes_in_the_same_state_share_a_drawing_and_a_change_touches_one_town() {
        let sim = Sim::new(42);
        let world = sim.world();
        let shown = Shown {
            climate: crate::seasons::Climate::of(world),
            houses: scenery::Houses::of(world),
        };
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Mesh>()
            .init_asset::<crate::look::ToonMaterial>()
            .init_resource::<Library>()
            .insert_resource(sim)
            .insert_resource(shown)
            .insert_resource(Paints(Palette::load().unwrap()))
            .insert_resource(Matte(Handle::default()))
            .add_systems(Update, show_towns);
        type Seen = BTreeMap<Entity, (AssetId<Mesh>, Vec3)>;
        let see = |app: &mut App| -> Seen {
            app.update();
            let world = app.world_mut();
            let mut found = world.query_filtered::<(Entity, &Mesh3d, &Transform), With<Towns>>();
            found
                .iter(world)
                .map(|(entity, mesh, place)| (entity, (mesh.0.id(), place.translation)))
                .collect()
        };
        let before = see(&mut app);
        let settled = shown.climate.settled.iter().filter(|&&on| on).count();
        let homes: usize = shown.houses.standing.iter().sum();
        assert_eq!(
            before.len(),
            homes + 2 * settled,
            "a hall and a ground each"
        );
        let shapes: BTreeSet<_> = before.values().map(|(mesh, _)| *mesh).collect();
        assert!(shapes.len() * 2 < before.len(), "{} shapes", shapes.len());
        assert_eq!(before, see(&mut app));
        // A house of one town burns down: that house and the ground of that town change.
        let town = (0..MAX_TOWNS)
            .find(|&town| shown.houses.standing[town] > 3)
            .unwrap();
        app.world_mut().resource_mut::<Shown>().houses.lots[town][1] = Lot::Ruin;
        let after = see(&mut app);
        assert!(before.keys().eq(after.keys()));
        let changed = before
            .iter()
            .filter(|(entity, was)| after[*entity] != **was);
        assert_eq!(changed.count(), 2);
        // A town that is left goes, and only it.
        app.world_mut().resource_mut::<Shown>().climate.settled[town] = false;
        let left = see(&mut app);
        assert_eq!(left.len(), after.len() - shown.houses.standing[town] - 2);
        assert!(left.iter().all(|(entity, now)| after[entity] == *now));
    }
}
