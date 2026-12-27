//! From a model as it was drawn in code to the mesh the graphics card keeps. Everything the
//! library hands out goes through here, so what a vertex costs is decided in one place.
use bevy::asset::RenderAssetUsages;
use bevy::mesh::Mesh;

use crate::relief::ReliefMesh;
use crate::relief_mesh;

/// The mesh of a shape that does not change once made: it goes to the card and leaves main memory.
pub fn pack(shape: ReliefMesh) -> Mesh {
    let mut mesh = relief_mesh(shape);
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}
