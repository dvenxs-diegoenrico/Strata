//! Big meshes in square parcels, so that only what is in view is drawn, and each parcel twice:
//! as it was built, and a coarse one for when the camera is so high that its detail is finer than
//! an art pixel. A parcel also shares the vertices its triangles have in common.
//!
//! The island is some nine million loose vertices, and the scene is drawn once for the eye, once
//! for its depth, once for the mirror and once for each step of the shadows: without this every
//! one of those draws all of it.
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, Hasher};

use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use crate::camera::Orbit;
use crate::look::ToonMaterial;
use crate::mirror::{Sea, WATER_LAYER};
use crate::relief::ReliefMesh;
use crate::repaint::What;

/// Side of a parcel in world units (a tile is one unit across).
pub const SIDE: f32 = 16.0;
/// Beyond this camera distance the coarse parcels show. It lets go a little nearer, so a zoom
/// that stops at the line does not flicker.
pub const FAR: f32 = 40.0;
const NEAR: f32 = 36.0;

/// How close two points may be before the coarse mesh makes them one, by what it is of. An art
/// pixel is 0.065 across at `NEAR` and 0.19 from where the whole island is seen. The land, which
/// rolls gently, is drawn no worse by wider cells; a small tree in wider ones would be lost.
pub const LAND: f32 = 0.12;
pub const TREES: f32 = 0.06;
pub const HOUSES: f32 = 0.035;
pub const THINGS: f32 = 0.03;

/// A quick hash for keys that are already bits; the maps it serves are only looked up, never
/// walked, so it decides no order.
#[derive(Default)]
struct Quick(u64);

impl Hasher for Quick {
    fn finish(&self) -> u64 {
        self.0 ^ (self.0 >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.write_u32(u32::from(byte));
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0.rotate_left(5) ^ u64::from(n)).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
    fn write_i32(&mut self, n: i32) {
        self.write_u32(n as u32);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u32(n as u32);
    }
}

type Map<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;

/// One square of a mesh.
#[derive(Default)]
pub struct Part {
    pub mesh: ReliefMesh,
    /// The vertex of the whole mesh each of its vertices was.
    pub from: Vec<u32>,
}

/// Whether two vertices of a mesh are alike in everything that is drawn, to the bit.
fn alike(mesh: &ReliefMesh, a: usize, b: usize) -> bool {
    fn same<const N: usize>(of: &[[f32; N]], a: usize, b: usize) -> bool {
        of.is_empty() || of[a].map(f32::to_bits) == of[b].map(f32::to_bits)
    }
    same(&mesh.positions, a, b)
        && same(&mesh.normals, a, b)
        && same(&mesh.colors, a, b)
        && same(&mesh.uvs, a, b)
        && same(&mesh.ground, a, b)
}

/// A number that vertices alike share and others mostly do not.
fn mark(mesh: &ReliefMesh, i: usize, part: u32) -> u64 {
    let mut hash = Quick(u64::from(part));
    for v in mesh.positions[i] {
        hash.write_u32(v.to_bits());
    }
    hash.write_u32(mesh.normals[i][0].to_bits());
    hash.write_u32(mesh.colors[i][0].to_bits());
    hash.finish()
}

fn copy(into: &mut ReliefMesh, mesh: &ReliefMesh, i: usize) {
    into.positions.push(mesh.positions[i]);
    into.normals.push(mesh.normals[i]);
    into.colors.push(mesh.colors[i]);
    if !mesh.uvs.is_empty() {
        into.uvs.push(mesh.uvs[i]);
        into.ground.push(mesh.ground[i]);
    }
}

/// Cuts a mesh into parcels, each triangle in the one its middle lies in, sharing vertices that
/// are alike in everything.
pub fn part(mesh: &ReliefMesh) -> Vec<Part> {
    const FREE: u32 = u32::MAX;
    let mut parts: Vec<((i32, i32), Part)> = Vec::new();
    let mut place: BTreeMap<(i32, i32), u32> = BTreeMap::new();
    // The vertices kept so far (of the whole mesh, of which parcel, and which one there), found
    // by their mark: a table with room to spare, where a taken place sends on to the next.
    let mut kept: Vec<[u32; 3]> = Vec::new();
    let room = (mesh.indices.len() * 2).next_power_of_two();
    let mut table = vec![FREE; room];
    for tri in mesh.indices.chunks_exact(3) {
        let corners = [0, 1, 2].map(|k| mesh.positions[tri[k] as usize]);
        let square = |k: usize| {
            ((corners[0][k] + corners[1][k] + corners[2][k]) / (3.0 * SIDE)).floor() as i32
        };
        let square = (square(0), square(2));
        let home = *place.entry(square).or_insert_with(|| {
            parts.push((square, Part::default()));
            parts.len() as u32 - 1
        });
        let part = &mut parts[home as usize].1;
        for &i in tri {
            let mut slot = mark(mesh, i as usize, home) as usize & (room - 1);
            let at = loop {
                let Some(&[like, owner, at]) = kept.get(table[slot] as usize) else {
                    let at = part.from.len() as u32;
                    table[slot] = kept.len() as u32;
                    kept.push([i, home, at]);
                    copy(&mut part.mesh, mesh, i as usize);
                    part.from.push(i);
                    break at;
                };
                if owner == home && alike(mesh, like as usize, i as usize) {
                    break at;
                }
                slot = (slot + 1) & (room - 1);
            };
            part.mesh.indices.push(at);
        }
    }
    parts.sort_by_key(|(square, _)| *square);
    parts.into_iter().map(|(_, part)| part).collect()
}

/// The same mesh with every point within a cell of `cell` units drawn together into one, and the
/// triangles that this leaves with no area taken out.
pub fn coarse(mesh: &ReliefMesh, cell: f32) -> ReliefMesh {
    // Where each cell's points gather, and which way the surface looks there.
    let mut cells: Map<[i32; 3], u32> = Map::default();
    let mut sums: Vec<([f32; 3], f32)> = Vec::new();
    let group: Vec<u32> = mesh
        .positions
        .iter()
        .map(|p| {
            let next = sums.len() as u32;
            let at = *cells
                .entry(p.map(|v| (v / cell).floor() as i32))
                .or_insert(next);
            if at == next {
                sums.push(([0.0; 3], 0.0));
            }
            let (sum, count) = &mut sums[at as usize];
            for k in 0..3 {
                sum[k] += p[k];
            }
            *count += 1.0;
            at
        })
        .collect();
    let mut out = ReliefMesh::default();
    let mut seen: Map<[u32; 3], ()> = Map::default();
    for tri in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [0, 1, 2].map(|k| group[tri[k] as usize]);
        if a == b || b == c || a == c {
            continue;
        }
        // The same triangle twice, whichever corner it starts from, is drawn once.
        let first = a.min(b).min(c);
        let turned = if first == a {
            [a, b, c]
        } else if first == b {
            [b, c, a]
        } else {
            [c, a, b]
        };
        if seen.insert(turned, ()).is_some() {
            continue;
        }
        for (&i, at) in tri.iter().zip([a, b, c]) {
            let next = out.positions.len() as u32;
            copy(&mut out, mesh, i as usize);
            let (sum, count) = sums[at as usize];
            out.positions[next as usize] = sum.map(|v| v / count);
            out.indices.push(next);
        }
    }
    out
}

/// What the parcels under an entity are made with.
#[derive(Component, Clone)]
pub struct Parcelled {
    pub material: Handle<ToonMaterial>,
    /// What they are of, and which sheet of it.
    pub what: What,
    pub sheet: usize,
}

impl Parcelled {
    /// Water, which reflects.
    fn is_sea(&self) -> bool {
        self.what == What::Land && self.sheet == 1
    }
}

/// Which parcels are on screen: the coarse ones or those as built.
#[derive(Resource, Default)]
pub struct InView {
    pub far: bool,
    /// Whether this island's parcels have been cut as built. A new island starts with the coarse
    /// ones, since its camera starts on high, and shows those until the others are ready.
    pub near_is_ready: bool,
}

/// A parcel, and whether it is the coarse one.
#[derive(Component)]
pub struct Parcel {
    pub coarse: bool,
}

/// A parcel whose plants the wind moves: where they stand in still air, how far each vertex
/// bends (`scenery::trees_sway`), and the middle of the parcel.
#[derive(Component)]
pub struct Windswept {
    pub base: Vec<[f32; 3]>,
    pub bends: Vec<[f32; 2]>,
    pub middle: Vec2,
}

/// One parcel ready to be laid.
pub struct Sheet {
    mesh: Mesh,
    sway: Option<Windswept>,
}

/// A mesh cut into parcels ready to be laid. `bends` are the wind's hold on each vertex, for
/// plants.
pub fn sheets(mesh: &ReliefMesh, bends: Option<&Vec<[f32; 2]>>) -> Vec<Sheet> {
    part(mesh)
        .into_iter()
        .map(|part| Sheet {
            sway: bends.map(|bends| Windswept {
                middle: middle(&part.mesh),
                bends: part.from.iter().map(|&i| bends[i as usize]).collect(),
                base: part.mesh.positions.clone(),
            }),
            mesh: crate::relief_mesh(part.mesh),
        })
        .collect()
}

/// Lays parcels of one level of detail under `root`.
pub fn lay(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    root: Entity,
    how: &Parcelled,
    coarse: bool,
    sheets: Vec<Sheet>,
) {
    for Sheet { mesh, sway } in sheets {
        let mut parcel = commands.spawn((
            Parcel { coarse },
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(how.material.clone()),
            Transform::default(),
            // `choose_detail` shows it, if this is the distance for it.
            Visibility::Hidden,
            ChildOf(root),
        ));
        if how.is_sea() {
            // Level water throws no shadow that is seen, only the cost of one.
            parcel.insert((Sea, RenderLayers::layer(WATER_LAYER), NotShadowCaster));
        }
        if let Some(sway) = sway {
            parcel.insert(sway);
        }
    }
}

fn middle(mesh: &ReliefMesh) -> Vec2 {
    let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
    for p in &mesh.positions {
        low = low.min(Vec2::new(p[0], p[2]));
        high = high.max(Vec2::new(p[0], p[2]));
    }
    (low + high) / 2.0
}

pub struct ParcelsPlugin;

impl Plugin for ParcelsPlugin {
    fn build(&self, app: &mut App) {
        // After everything that lays parcels, so a new one is seen in the frame it is made.
        app.init_resource::<InView>().add_systems(
            PostUpdate,
            choose_detail.before(VisibilitySystems::VisibilityPropagate),
        );
    }
}

/// Whether the camera is far enough for the coarse parcels, given which it showed last.
fn is_far(distance: f32, was: bool) -> bool {
    distance > if was { NEAR } else { FAR }
}

/// Shows the parcels made for the distance the camera is at.
pub fn choose_detail(
    cameras: Query<&Orbit>,
    mut parcels: Query<(&Parcel, &mut Visibility)>,
    mut view: ResMut<InView>,
) {
    if let Some(orbit) = cameras.iter().next() {
        view.far = is_far(orbit.distance, view.far);
    }
    let far = view.far || !view.near_is_ready;
    for (parcel, mut visibility) in &mut parcels {
        let want = if parcel.coarse == far {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *visibility != want {
            *visibility = want;
        }
    }
}

/// How far from the camera's focus things are seen to move, in world units; nothing does from
/// so high that a step of it would be smaller than an art pixel.
pub fn stir(distance: f32) -> f32 {
    if distance > 34.0 {
        0.0
    } else {
        distance * 1.2 + 6.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::palette::Palette;
    use crate::seasons::Climate;
    use strata_sim::terrain::Terrain;

    /// The island a new game is played on.
    fn island() -> (Terrain, Palette) {
        let sim = crate::sim::Sim::new(42);
        let terrain = sim.world().campaign().unwrap().terrain().clone();
        (terrain, Palette::load().unwrap())
    }

    fn woods() -> (ReliefMesh, Vec<[f32; 2]>) {
        let (terrain, palette) = island();
        crate::scenery::trees_sway(&terrain, &palette, &Climate::calm())
    }

    /// Area of a mesh seen from above, whichever way its triangles face.
    fn shade(mesh: &ReliefMesh) -> f32 {
        mesh.indices
            .chunks_exact(3)
            .map(|tri| {
                let [a, b, c] = [0, 1, 2].map(|k| mesh.positions[tri[k] as usize]);
                ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs() / 2.0
            })
            .sum()
    }

    #[test]
    fn parcels_are_the_same_mesh_cut_up_with_fewer_vertices() {
        let (whole, _) = woods();
        let parts = part(&whole);
        assert!(parts.len() > 20, "{} parcels", parts.len());
        let triangles: usize = parts.iter().map(|part| part.mesh.triangles()).sum();
        assert_eq!(triangles, whole.triangles());
        let vertices: usize = parts.iter().map(|part| part.mesh.positions.len()).sum();
        println!("{} vertices, {vertices} in parcels", whole.positions.len());
        assert!(vertices * 2 < whole.positions.len());
        for part in &parts {
            let (mut low, mut high) = (Vec2::MAX, Vec2::MIN);
            for (p, &from) in part.mesh.positions.iter().zip(&part.from) {
                assert_eq!(*p, whole.positions[from as usize]);
                low = low.min(Vec2::new(p[0], p[2]));
                high = high.max(Vec2::new(p[0], p[2]));
            }
            assert!((high - low).max_element() < SIDE + 2.0);
        }
    }

    #[test]
    fn the_coarse_mesh_is_lighter_and_covers_the_same_ground() {
        let (terrain, palette) = island();
        let atlas = crate::atlas::Atlas::load().unwrap();
        let land = crate::relief::build(&terrain, &palette, &atlas, &Climate::calm());
        let far = coarse(&land, LAND);
        println!(
            "{} triangles, {} from afar",
            land.triangles(),
            far.triangles()
        );
        assert!(far.triangles() * 2 < land.triangles());
        assert!((shade(&far) / shade(&land) - 1.0).abs() < 0.05);
        assert_eq!(far.uvs.len(), far.positions.len());
        let (trees, _) = woods();
        let few = coarse(&trees, TREES);
        assert!(few.triangles() * 5 < trees.triangles());
        // A wood from afar is as dark as it was: no tree is lost.
        let (all, left) = (shade(&trees), shade(&few));
        println!("shade of the woods {all}, {left} from afar");
        assert!(left > all * 0.5);
    }

    #[test]
    fn from_afar_the_water_still_meets_its_banks() {
        let (terrain, palette) = island();
        let atlas = crate::atlas::Atlas::load().unwrap();
        let relief = crate::relief::build(&terrain, &palette, &atlas, &Climate::calm());
        let points = |mesh: &ReliefMesh| -> std::collections::BTreeSet<[u32; 3]> {
            mesh.positions.iter().map(|p| p.map(f32::to_bits)).collect()
        };
        // Points of streams and lakes, which lie on the land, that the land has too.
        let met = |relief: &ReliefMesh| {
            let (land, sea) = crate::relief::part_sea(relief);
            let (land, sea) = (points(&land), points(&sea));
            sea.iter()
                .filter(|p| f32::from_bits(p[1]) > 0.05 && land.contains(*p))
                .count()
        };
        let (near, far) = (met(&relief), met(&coarse(&relief, LAND)));
        println!("{near} points of shore, {far} from afar");
        assert!(near > 0 && far * 4 > near);
    }

    #[test]
    fn a_zoom_that_rests_on_the_line_does_not_flicker() {
        assert!(!is_far(38.0, false) && is_far(38.0, true));
        assert!(is_far(FAR + 1.0, false) && !is_far(NEAR - 1.0, true));
        assert_eq!(stir(105.0), 0.0);
        assert!(stir(10.0) > 10.0);
    }
}
