//! The set dressing and the wild on screen: one mesh for each square of the island with pieces
//! in it, so that a square is built again only when its pieces change, and drawn in motion only
//! while the camera is near enough to see it move.
use std::collections::BTreeMap;

use bevy::prelude::*;
use strata_sim::terrain::Terrain;

use crate::camera::Orbit;
use crate::dressing::{mesh_with, Piece};
use crate::kit::motion;
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::parcels::{coarse, stir, Parcel, SIDE, THINGS};
use crate::scenery::Stock;

/// A square's pieces and its two meshes: as built, and from afar.
struct Square {
    pieces: Vec<Piece>,
    near: Handle<Mesh>,
    parts: [Entity; 2],
}

/// The pieces of one kind on screen, by square.
#[derive(Default)]
pub struct Set {
    squares: BTreeMap<(i32, i32), Square>,
    material: Option<Handle<ToonMaterial>>,
    step: Option<u32>,
}

/// The moment being drawn, and on what land the animals walk (none: where they were set down).
pub struct Moment<'a> {
    pub seconds: f32,
    pub land: Option<&'a Terrain>,
}

/// The pieces sorted by the square they stand in, in the order they came.
pub fn by_square(pieces: &[Piece]) -> BTreeMap<(i32, i32), Vec<Piece>> {
    let mut squares: BTreeMap<_, Vec<Piece>> = BTreeMap::new();
    for piece in pieces {
        let at = |v: f32| (v / SIDE).floor() as i32;
        squares
            .entry((at(piece.at[0]), at(piece.at[2])))
            .or_default()
            .push(*piece);
    }
    squares
}

/// Whether a square is near enough to the camera's focus for its pieces to be seen to move.
fn in_reach(square: (i32, i32), orbit: &Orbit) -> bool {
    let reach = stir(orbit.distance);
    let away = |square: i32, focus: f32| {
        let low = square as f32 * SIDE;
        (low - focus).max(focus - low - SIDE).max(0.0)
    };
    let (dx, dz) = (away(square.0, orbit.focus.x), away(square.1, orbit.focus.z));
    reach > 0.0 && dx * dx + dz * dz < reach * reach
}

impl Set {
    /// Puts these pieces on screen in place of the last ones; a square whose pieces are the same
    /// is left as it is.
    pub fn place(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<ToonMaterial>,
        palette: &Palette,
        pieces: &[Piece],
        moment: &Moment,
    ) {
        let material = self
            .material
            .get_or_insert_with(|| {
                let cool = palette.get("muted_blue").unwrap_or(palette.ink);
                let snow = palette.get("water_foam").unwrap_or(palette.ink);
                materials.add(ToonMaterial::new(Vec4::ONE, palette.ink, cool).with_snow(snow))
            })
            .clone();
        let wanted = by_square(pieces);
        self.squares.retain(|key, square| {
            let same = wanted.get(key) == Some(&square.pieces);
            if !same {
                for part in square.parts {
                    commands.entity(part).despawn();
                }
            }
            same
        });
        let mut stock = Stock::new(palette);
        let step = motion::step_at(moment.seconds);
        for (key, pieces) in wanted {
            if self.squares.contains_key(&key) {
                continue;
            }
            let built = mesh_with(&mut stock, &pieces, Some(step), moment.seconds, moment.land);
            let far = meshes.add(crate::relief_mesh(coarse(&built, THINGS)));
            let near = meshes.add(crate::relief_mesh(built));
            let parts = [(near.clone(), false), (far, true)].map(|(mesh, coarse)| {
                commands
                    .spawn((
                        Parcel { coarse },
                        Mesh3d(mesh),
                        MeshMaterial3d(material.clone()),
                        Transform::default(),
                        Visibility::Hidden,
                    ))
                    .id()
            });
            self.squares.insert(
                key,
                Square {
                    pieces,
                    near,
                    parts,
                },
            );
        }
    }

    /// Draws the squares round the camera's focus at this step of their loops, once a step.
    pub fn stir(
        &mut self,
        meshes: &mut Assets<Mesh>,
        palette: &Palette,
        orbit: Option<&Orbit>,
        moment: &Moment,
    ) {
        let step = motion::step_at(moment.seconds);
        let Some(orbit) = orbit.filter(|_| self.step != Some(step)) else {
            return;
        };
        self.step = Some(step);
        let mut stock = Stock::new(palette);
        for (key, square) in &self.squares {
            if !in_reach(*key, orbit) {
                continue;
            }
            if let Some(mut mesh) = meshes.get_mut(&square.near) {
                *mesh = crate::relief_mesh(mesh_with(
                    &mut stock,
                    &square.pieces,
                    Some(step),
                    moment.seconds,
                    moment.land,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seasons::Climate;
    use crate::sim::Sim;

    #[test]
    fn every_piece_is_in_one_square_and_only_squares_near_the_focus_stir() {
        let sim = Sim::new(42);
        let world = sim.world();
        let pieces = crate::wild::pieces(world.campaign().unwrap().terrain(), &Climate::of(world));
        let squares = by_square(&pieces);
        assert_eq!(squares.values().map(Vec::len).sum::<usize>(), pieces.len());
        for ((x, z), pieces) in &squares {
            for piece in pieces {
                let within =
                    |v: f32, square: i32| (0.0..=SIDE).contains(&(v - square as f32 * SIDE));
                assert!(within(piece.at[0], *x) && within(piece.at[2], *z));
            }
        }
        let mut orbit = Orbit::new(Vec2::splat(60.0));
        orbit.focus = Vec3::new(8.0, 0.0, 8.0);
        orbit.distance = 14.0;
        assert!(in_reach((0, 0), &orbit) && in_reach((1, 0), &orbit));
        assert!(!in_reach((3, 0), &orbit));
        orbit.distance = 105.0;
        assert!(
            !in_reach((0, 0), &orbit),
            "from on high nothing is seen to move"
        );
    }
}
