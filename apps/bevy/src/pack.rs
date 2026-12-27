//! From a model as it was drawn in code to the mesh the graphics card keeps. Everything the
//! library hands out goes through here, so what a vertex costs is decided in one place.
//!
//! A vertex goes from 40 bytes to 24 (from 56 to 32 with ground detail), and vertices that are the
//! same are kept once. The shaders need no change: Bevy decodes what they read.
//!
//! - Normals: two 16-bit numbers. Ground detail (`uvs`, `ground`): 16 bits each.
//! - Colors: 16 bits a channel. They are linear, so in 8 bits the dark ones of the palette would
//!   shift by several steps, and their alpha carries the finish (`surface::Finish`).
//! - Positions stay whole. Bevy 0.20.1 can pack them too, but it measures them again when a mesh
//!   leaves main memory and cannot read the packed ones: the mesh is left without the bounds it is
//!   decoded and culled with. Packing them would save 4 bytes on the card and need 20 more in memory
//!   (`a_mesh_with_packed_positions_would_lose_its_bounds` says when that changes).
//!
//! What is packed is not read or changed again: whatever moves its own vertices (`life`) wants
//! `relief_mesh`.
use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{AttributeQuantization, Mesh, MeshAttributeCompressionFlags, MeshCompressionArgs};

use crate::relief::ReliefMesh;
use crate::relief_mesh;

/// The mesh of a shape that does not change once made: it goes to the card and leaves main memory.
pub fn pack(shape: ReliefMesh) -> Mesh {
    compact(weld(&shape))
}

/// `pack`, for a shape that has no vertex twice.
pub fn compact(shape: ReliefMesh) -> Mesh {
    let mut mesh = relief_mesh(shape);
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let args = MeshCompressionArgs {
        compress_indices: true,
        quantize_attributes: vec![(Mesh::ATTRIBUTE_COLOR.id, AttributeQuantization::Unorm16)]
            .into(),
        compress_attributes: MeshAttributeCompressionFlags::COMPRESS_NORMAL
            | MeshAttributeCompressionFlags::COMPRESS_UV0
            | MeshAttributeCompressionFlags::COMPRESS_UV1,
    };
    // Whatever cannot be packed (an empty shape) stays as it was, and draws the same.
    match mesh.compressed_mesh(&args) {
        Ok(mesh) | Err((mesh, _)) => mesh,
    }
}

/// The same shape with each vertex once. The triangles and their order do not change.
pub fn weld(shape: &ReliefMesh) -> ReliefMesh {
    let detailed = !shape.uvs.is_empty();
    let mut out = ReliefMesh::default();
    let mut kept: HashMap<[u32; 14], u32> = HashMap::with_capacity(shape.positions.len());
    let place: Vec<u32> = (0..shape.positions.len())
        .map(|n| {
            let (uv, ground) = if detailed {
                (shape.uvs[n], shape.ground[n])
            } else {
                ([0.0; 2], [0.0; 2])
            };
            let mut key = [0; 14];
            let all = shape.positions[n]
                .iter()
                .chain(&shape.normals[n])
                .chain(&shape.colors[n])
                .chain(&uv)
                .chain(&ground);
            for (slot, value) in key.iter_mut().zip(all) {
                *slot = value.to_bits();
            }
            *kept.entry(key).or_insert_with(|| {
                out.positions.push(shape.positions[n]);
                out.normals.push(shape.normals[n]);
                out.colors.push(shape.colors[n]);
                if detailed {
                    out.uvs.push(uv);
                    out.ground.push(ground);
                }
                out.positions.len() as u32 - 1
            })
        })
        .collect();
    out.indices = shape.indices.iter().map(|&i| place[i as usize]).collect();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit;
    use crate::palette::Palette;
    use crate::surface::{finished, Finish, AIRY};
    use bevy::camera::primitives::MeshAabb;
    use bevy::mesh::{Indices, VertexAttributeValues as Values};
    use bevy::prelude::*;

    /// An sRGB channel, 0 to 255, of a linear one.
    fn shown(linear: f32) -> f32 {
        255.0
            * if linear <= 0.003_130_8 {
                linear * 12.92
            } else {
                1.055 * linear.powf(1.0 / 2.4) - 0.055
            }
    }

    /// A flat sheet with a corner in each of these colors.
    fn sheet(colors: &[[f32; 4]]) -> ReliefMesh {
        let mut out = ReliefMesh::default();
        for (n, &color) in colors.iter().enumerate() {
            out.positions.push([n as f32, 0.0, (n * n) as f32]);
            out.normals.push([0.0, 1.0, 0.0]);
            out.colors.push(color);
        }
        out.indices = (0..colors.len() as u32 / 3 * 3).collect();
        out
    }

    fn colors_of(mesh: &Mesh) -> Vec<[f32; 4]> {
        let Some(Values::Unorm16x4(colors)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("colors take 16 bits a channel");
        };
        colors
            .iter()
            .map(|color| color.map(|c| f32::from(c) / 65_535.0))
            .collect()
    }

    #[test]
    fn a_packed_model_draws_the_same_triangles_with_half_the_bytes() {
        let palette = Palette::load().unwrap();
        for name in ["animal_sheep", "building_house"] {
            let part = kit::build(kit::find(name).unwrap(), &palette).0;
            let plain = relief_mesh(part.clone());
            let packed = pack(part.clone());
            assert!(packed.count_vertices() < part.positions.len(), "{name}");
            assert!(packed.get_vertex_size() == 24 && plain.get_vertex_size() == 40);
            assert!(matches!(packed.indices(), Some(Indices::U16(_))));
            let Some(Values::Float32x3(points)) = packed.attribute(Mesh::ATTRIBUTE_POSITION) else {
                panic!("positions stay whole");
            };
            let Some(Values::Snorm16x2(normals)) = packed.attribute(Mesh::ATTRIBUTE_NORMAL) else {
                panic!("normals are packed");
            };
            let colors = colors_of(&packed);
            let indices: Vec<usize> = packed.indices().unwrap().iter().collect();
            assert_eq!(indices.len(), part.indices.len());
            for (new, &old) in indices.into_iter().zip(&part.indices) {
                let old = old as usize;
                assert_eq!(points[new], part.positions[old]);
                let was = Vec3::from_array(part.normals[old]).normalize();
                assert!(decoded(normals[new]).dot(was) > 0.999_99, "{name}: {was}");
                let color = finished(part.colors[old]);
                for (a, b) in colors[new].iter().zip(color) {
                    assert!((a - b).abs() < 1e-5);
                }
            }
        }
    }

    /// As the vertex shader reads a packed normal (`octahedral_decode_signed`).
    fn decoded([x, y]: [i16; 2]) -> Vec3 {
        let v = Vec2::new(f32::from(x), f32::from(y)) / 32_767.0;
        let z = 1.0 - v.x.abs() - v.y.abs();
        let t = (-z).clamp(0.0, 1.0);
        let fold = |c: f32| if c >= 0.0 { c - t } else { c + t };
        Vec3::new(fold(v.x), fold(v.y), z).normalize()
    }

    #[test]
    fn no_color_of_the_palette_shifts_and_every_finish_survives() {
        let palette = Palette::load().unwrap();
        let colors: Vec<[f32; 4]> = palette
            .names()
            .filter_map(|name| palette.get(name))
            .map(|swatch| swatch.linear())
            .collect();
        let packed = colors_of(&pack(sheet(&colors)));
        let worst = |bits: f32| {
            colors
                .iter()
                .flat_map(|color| &color[..3])
                .map(|&c| (shown((c * bits).round() / bits) - shown(c)).abs())
                .fold(0.0_f32, f32::max)
        };
        // In 8 bits a dark color would be seen to change; in 16 none does.
        assert!(worst(255.0) > 1.0, "{}", worst(255.0));
        for (now, was) in packed.iter().zip(&colors) {
            for (a, b) in now[..3].iter().zip(&was[..3]) {
                assert!((shown(*a) - shown(*b)).abs() < 0.05, "{was:?} is {now:?}");
            }
        }
        // `toon.wesl` rounds (1 - alpha) · 16 to the finish.
        let alphas: Vec<f32> = Finish::ALL
            .iter()
            .map(|finish| finish.alpha())
            .chain([AIRY])
            .collect();
        let sheet = sheet(
            &alphas
                .iter()
                .map(|&a| [0.3, 0.2, 0.1, a])
                .collect::<Vec<_>>(),
        );
        for (id, color) in colors_of(&pack(sheet)).iter().enumerate() {
            assert_eq!(((1.0 - color[3]) * 16.0).round() as usize, id);
        }
    }

    #[test]
    fn a_packed_mesh_keeps_its_bounds_when_it_leaves_main_memory() {
        // Flat, which leaves one side of its box at nothing.
        let shape = sheet(&[[0.5, 0.5, 0.5, 1.0]; 9]);
        let mut mesh = pack(shape.clone());
        assert_eq!(mesh.asset_usage, RenderAssetUsages::RENDER_WORLD);
        let before = mesh.get_aabb().expect("bounds to cull with");
        assert_eq!(before.half_extents.y, 0.0);
        let sent = mesh.take_gpu_data().unwrap();
        assert_eq!(mesh.get_aabb(), Some(before));
        assert!(sent.final_aabb.is_some());
        assert!(mesh.try_attribute(Mesh::ATTRIBUTE_POSITION).is_err());
        // The ground's detail is decoded with its own range, which goes along.
        let detailed = ReliefMesh {
            uvs: vec![[0.25, 0.5]; 9],
            ground: (0..9).map(|n| [1.7, (n % 4) as f32]).collect(),
            ..shape
        };
        let sent = pack(detailed).take_gpu_data().unwrap();
        assert_eq!(sent.get_vertex_size(), 32);
        let Some(Values::Unorm16x2(kinds)) = sent.attribute(Mesh::ATTRIBUTE_UV_1) else {
            panic!("the ground's detail is packed");
        };
        let range = sent.final_uv_ranges[1].expect("a range to decode it with");
        for (n, kind) in kinds.iter().enumerate() {
            let at = Vec2::new(f32::from(kind[0]), f32::from(kind[1])) / 65_535.0;
            let at = range.min + (range.max - range.min) * at;
            assert!(at.distance(Vec2::new(1.7, (n % 4) as f32)) < 1e-3, "{at}");
        }
    }

    /// Why positions are not packed. If a new Bevy keeps the bounds this fails, and they can be.
    #[test]
    fn a_mesh_with_packed_positions_would_lose_its_bounds() {
        let mut mesh = pack(sheet(&[[0.5, 0.5, 0.5, 1.0]; 9]));
        mesh.compress_positions().unwrap();
        assert!(mesh.get_aabb().is_some());
        let sent = mesh.take_gpu_data().unwrap();
        assert!(sent.final_aabb.is_none() && mesh.get_aabb().is_none());
    }

    #[test]
    fn nothing_to_draw_packs_to_nothing() {
        assert_eq!(pack(ReliefMesh::default()).count_vertices(), 0);
    }
}
