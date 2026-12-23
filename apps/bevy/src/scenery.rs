//! What stands on the island: the towns' houses and civic hall, and the trees.
//!
//! Houses are counted from each town's population and the homes the simulation says are still in
//! ruins, so a town visibly grows, burns and rebuilds. They are small 3D models (walls, gable roof,
//! door) painted from the palette; the toon material draws their ink and light like the ground.
//! Trees grow where the biome is wooded and turn with the season. Everything is a pure function of
//! the terrain and the world, tested without a window (Biblia de arte v2: 3D is the only view).
use strata_sim::demo_world::{World, TOWN_COUNT};
use strata_sim::terrain::{hex_distance, Freshwater, Terrain};

use crate::palette::Palette;
use crate::relief::{self, is_field, scatter, ReliefMesh};
use crate::seasons::{Climate, Season};

/// People one house stands for. The founders' towns start with a few dozen houses each.
pub const PEOPLE_PER_HOUSE: u32 = 10;
/// Houses one tile can hold, around its centre.
pub const HOUSES_PER_TILE: usize = 3;
/// A town never draws more houses than this (the rest of its people live in the same blocks).
pub const MAX_HOUSES: usize = 48;

pub(crate) type Point = [f32; 3];

/// How many houses each town shows: standing and in ruins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Houses {
    pub standing: [usize; TOWN_COUNT],
    pub ruined: [usize; TOWN_COUNT],
}

impl Houses {
    pub fn of(world: &World) -> Self {
        let mut houses = Self::default();
        let campaign = world.campaign();
        for (town, state) in world.towns().iter().enumerate() {
            if state.population == 0 {
                continue;
            }
            let total = (state.population.div_ceil(PEOPLE_PER_HOUSE) as usize).clamp(1, MAX_HOUSES);
            let missing = campaign.map_or(0, |game| game.town_damage(town).homes_missing);
            let ruined = (missing.div_ceil(PEOPLE_PER_HOUSE) as usize)
                .min(MAX_HOUSES - total.min(MAX_HOUSES));
            houses.standing[town] = total;
            houses.ruined[town] = ruined;
        }
        houses
    }
}

/// Land a town can build houses on: its own dry, open ground, nearest to its centre first.
/// Woods, marsh, peaks and fields are left to trees and farming.
pub fn building_tiles(terrain: &Terrain, climate: &Climate, town: usize) -> Vec<usize> {
    let Some(site) = terrain.towns.get(town).map(|site| site.tile) else {
        return Vec::new();
    };
    let mut tiles: Vec<usize> = (0..terrain.tiles.len())
        .filter(|&index| {
            let tile = &terrain.tiles[index];
            usize::from(tile.town) == town + 1
                && index != site
                && tile.elevation > terrain.sea_level
                && tile.freshwater == Freshwater::None
                && !matches!(tile.biome, 1 | 2 | 6 | 7 | 8)
                && is_field(terrain, index, climate).is_none()
        })
        .collect();
    tiles.sort_by_key(|&index| (hex_distance(index, site, terrain.width), index));
    tiles
}

pub(crate) fn tile_point(terrain: &Terrain, index: usize) -> Point {
    let [x, z] = relief::center(terrain, index % terrain.width, index / terrain.width);
    [x, relief::height(terrain, index), z]
}

/// Where house `slot` of a tile stands, and which way it faces.
pub fn house_spot(terrain: &Terrain, index: usize, slot: usize) -> (Point, f32) {
    let [x, y, z] = tile_point(terrain, index);
    let turn = (scatter(index) % 6) as f32 * 60.0;
    let angle = (turn + 120.0 * slot as f32 + 90.0).to_radians();
    let yaw = ((scatter(index + slot * 7919) % 6) as f32 * 60.0).to_radians();
    ([x + 0.22 * angle.cos(), y, z + 0.22 * angle.sin()], yaw)
}

pub(crate) struct Builder<'a> {
    pub(crate) mesh: ReliefMesh,
    palette: &'a Palette,
    /// Color names that were asked for and are not in the palette (they fall back to ink). The
    /// model kit's tests keep this empty, so a typo never ships as a black face.
    pub(crate) missing: std::cell::RefCell<Vec<String>>,
    /// Which drawing of its loop a model of the kit is asked for (`kit::motion::STEPS` to a
    /// loop), or `None` for the model at rest. Models that move read it; the rest ignore it.
    pub(crate) step: Option<u32>,
}

pub(crate) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn normalize(a: Point) -> Point {
    let length = dot(a, a).sqrt().max(1e-20);
    [a[0] / length, a[1] / length, a[2] / length]
}

impl<'a> Builder<'a> {
    pub(crate) fn new(palette: &'a Palette) -> Self {
        Self {
            mesh: ReliefMesh::default(),
            palette,
            missing: Default::default(),
            step: None,
        }
    }

    /// How far into its loop the model is, 0 to 1 (0 at rest).
    pub(crate) fn phase(&self) -> f32 {
        self.step.map_or(0.0, |step| {
            (step % crate::kit::motion::STEPS) as f32 / crate::kit::motion::STEPS as f32
        })
    }

    /// A wave that goes round once a loop: -1 to 1, 0 at rest. `offset` (in loops) keeps parts
    /// of one model, or neighbours, from moving in lock step.
    pub(crate) fn wave(&self, offset: f32) -> f32 {
        if self.step.is_none() {
            return 0.0;
        }
        ((self.phase() + offset) * std::f32::consts::TAU).sin()
    }

    pub(crate) fn color(&self, name: &str) -> [f32; 4] {
        match self.palette.get(name) {
            Some(swatch) => swatch.linear(),
            None => {
                self.missing.borrow_mut().push(name.to_string());
                self.palette.ink.linear()
            }
        }
    }

    /// A box between two points, `thick` wide, at any angle: handles, poles, beams, limbs.
    pub(crate) fn beam(&mut self, a: Point, b: Point, thick: f32, color: [f32; 4]) {
        let along = normalize(sub(b, a));
        let up = if along[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = normalize(cross(along, up)).map(|v| v * thick / 2.0);
        let v = normalize(cross(along, u)).map(|v| v * thick / 2.0);
        let corner = |p: Point, su: f32, sv: f32| -> Point {
            [
                p[0] + su * u[0] + sv * v[0],
                p[1] + su * u[1] + sv * v[1],
                p[2] + su * u[2] + sv * v[2],
            ]
        };
        let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let inside = [
            (a[0] + b[0]) / 2.0,
            (a[1] + b[1]) / 2.0,
            (a[2] + b[2]) / 2.0,
        ];
        for k in 0..4 {
            let (au, av) = signs[k];
            let (bu, bv) = signs[(k + 1) % 4];
            self.face(
                &[
                    corner(a, au, av),
                    corner(a, bu, bv),
                    corner(b, bu, bv),
                    corner(b, au, av),
                ],
                color,
                inside,
            );
        }
        for end in [a, b] {
            let cap: Vec<Point> = signs.iter().map(|&(su, sv)| corner(end, su, sv)).collect();
            self.face(&cap, color, inside);
        }
    }

    /// An upright prism with `sides` faces (a barrel, a well, a tower, a trunk) and a lid.
    pub(crate) fn prism(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        sides: usize,
        walls: [f32; 4],
        lid: [f32; 4],
        twist: f32,
    ) {
        let ring = |y: f32| -> Vec<Point> {
            (0..sides)
                .map(|k| {
                    let a = twist + k as f32 * std::f32::consts::TAU / sides as f32;
                    [
                        at[0] + radius * a.cos(),
                        at[1] + y,
                        at[2] + radius * a.sin(),
                    ]
                })
                .collect()
        };
        let (low, high) = (ring(0.0), ring(height));
        let inside = [at[0], at[1] + height / 2.0, at[2]];
        for k in 0..sides {
            let n = (k + 1) % sides;
            self.face(&[low[k], low[n], high[n], high[k]], walls, inside);
        }
        self.face(&high, lid, inside);
    }

    /// A hip roof over a `size` block: four slopes that meet in one point.
    pub(crate) fn pyramid(&mut self, at: Point, yaw: f32, size: Point, rise: f32, roof: [f32; 4]) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let (w, h, d) = (size[0] / 2.0 + 0.02, size[1], size[2] / 2.0 + 0.02);
        let apex = local(0.0, h + rise, 0.0);
        let inside = local(0.0, h + rise / 3.0, 0.0);
        let corners = [(-w, -d), (w, -d), (w, d), (-w, d)];
        for k in 0..4 {
            let (ax, az) = corners[k];
            let (bx, bz) = corners[(k + 1) % 4];
            self.face(&[local(ax, h, az), local(bx, h, bz), apex], roof, inside);
        }
    }

    /// One flat-shaded convex polygon, wound to face away from `inside`.
    pub(crate) fn face(&mut self, points: &[Point], color: [f32; 4], inside: Point) {
        let mut points = points.to_vec();
        let mut normal = normalize(cross(sub(points[1], points[0]), sub(points[2], points[0])));
        let centre = points.iter().fold([0.0; 3], |acc, p| {
            [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
        });
        let centre = centre.map(|c| c / points.len() as f32);
        if dot(normal, sub(centre, inside)) < 0.0 {
            points.reverse();
            normal = normal.map(|c| -c);
        }
        let base = self.mesh.positions.len() as u32;
        for &p in &points {
            self.mesh.positions.push(p);
            self.mesh.normals.push(normal);
            self.mesh.colors.push(color);
        }
        for k in 1..points.len() as u32 - 1 {
            self.mesh.indices.extend([base, base + k, base + k + 1]);
        }
    }

    /// A box on the ground: four walls and a lid (no floor, it is never seen).
    pub(crate) fn block(
        &mut self,
        at: Point,
        yaw: f32,
        size: Point,
        walls: [f32; 4],
        lid: Option<[f32; 4]>,
    ) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let [w, h, d] = size.map(|v| v / 2.0);
        let h = h * 2.0;
        let inside = local(0.0, h / 2.0, 0.0);
        let corners = [(-w, -d), (w, -d), (w, d), (-w, d)];
        for k in 0..4 {
            let (ax, az) = corners[k];
            let (bx, bz) = corners[(k + 1) % 4];
            self.face(
                &[
                    local(ax, 0.0, az),
                    local(bx, 0.0, bz),
                    local(bx, h, bz),
                    local(ax, h, az),
                ],
                walls,
                inside,
            );
        }
        if let Some(lid) = lid {
            let top: Vec<Point> = corners.iter().map(|&(x, z)| local(x, h, z)).collect();
            self.face(&top, lid, inside);
        }
    }

    /// A gable roof over a `size` block: two slopes and two triangular ends.
    pub(crate) fn gable(
        &mut self,
        at: Point,
        yaw: f32,
        size: Point,
        rise: f32,
        roof: [f32; 4],
        ends: [f32; 4],
    ) {
        let (s, c) = yaw.sin_cos();
        let local = |x: f32, y: f32, z: f32| -> Point {
            [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
        };
        let (w, h, d) = (size[0] / 2.0 + 0.02, size[1], size[2] / 2.0 + 0.02);
        let inside = local(0.0, h + rise / 3.0, 0.0);
        let ridge = |z: f32| local(0.0, h + rise, z);
        for side in [-1.0, 1.0] {
            self.face(
                &[
                    local(side * w, h, -d),
                    local(side * w, h, d),
                    ridge(d),
                    ridge(-d),
                ],
                roof,
                inside,
            );
        }
        for end in [-1.0, 1.0] {
            let z = end * (d - 0.02);
            self.face(
                &[local(-w + 0.02, h, z), local(w - 0.02, h, z), ridge(z)],
                ends,
                inside,
            );
        }
    }

    /// A pyramid or cone with `sides` faces around a vertical axis, plus its base.
    pub(crate) fn cone(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        sides: usize,
        color: [f32; 4],
        twist: f32,
    ) {
        let apex = [at[0], at[1] + height, at[2]];
        let inside = [at[0], at[1] + height / 3.0, at[2]];
        let ring: Vec<Point> = (0..sides)
            .map(|k| {
                let a = twist + k as f32 * std::f32::consts::TAU / sides as f32;
                [at[0] + radius * a.cos(), at[1], at[2] + radius * a.sin()]
            })
            .collect();
        for k in 0..sides {
            self.face(&[ring[k], ring[(k + 1) % sides], apex], color, inside);
        }
        self.face(&ring, color, inside);
    }

    /// A canopy of leaves: two cones base to base.
    pub(crate) fn crown(
        &mut self,
        at: Point,
        radius: f32,
        height: f32,
        color: [f32; 4],
        twist: f32,
    ) {
        let middle = [at[0], at[1] + height * 0.4, at[2]];
        let inside = middle;
        let ring: Vec<Point> = (0..6)
            .map(|k| {
                let a = twist + k as f32 * std::f32::consts::TAU / 6.0;
                [
                    middle[0] + radius * a.cos(),
                    middle[1],
                    middle[2] + radius * a.sin(),
                ]
            })
            .collect();
        let top = [at[0], at[1] + height, at[2]];
        for k in 0..6 {
            self.face(&[ring[k], ring[(k + 1) % 6], top], color, inside);
            self.face(&[ring[(k + 1) % 6], ring[k], at], color, inside);
        }
    }

    pub(crate) fn trunk(&mut self, at: Point, height: f32) {
        let color = self.color("wood_dark");
        self.block(at, 0.0, [0.04, height, 0.04], color, None);
    }
}

/// Wall, roof and roof-end colors of each town's way of building (coastal, highland, riverine,
/// ashland, as the four house sprites of the atlas).
const STYLES: [(&str, &str, &str); 4] = [
    ("bone", "terracotta", "wood_mid"),
    ("rock_light", "roof_dark", "rock_mid"),
    ("wood_light", "thatch_mid", "thatch_dark"),
    ("parchment", "roof_light", "plaster_shadow"),
];

/// Every house, ruin and civic hall of the settled towns, as one mesh.
pub fn towns(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
) -> ReliefMesh {
    let mut b = Builder::new(palette);
    for town in 0..TOWN_COUNT.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let (wall, roof, ends) = STYLES[town % STYLES.len()];
        let (wall, roof, ends) = (b.color(wall), b.color(roof), b.color(ends));
        let door = b.color("wood_dark");
        // The hall on the town's own tile: a long house and a bell tower.
        let site = tile_point(terrain, terrain.towns[town].tile);
        let hall = [0.42, 0.2, 0.3];
        b.block(site, 0.0, hall, b.color("parchment"), None);
        b.gable(
            site,
            0.0,
            hall,
            0.13,
            b.color("terracotta"),
            b.color("parchment"),
        );
        let tower = [site[0] + 0.17, site[1], site[2] + 0.12];
        b.block(tower, 0.0, [0.11, 0.36, 0.11], b.color("rock_light"), None);
        b.cone(
            [tower[0], tower[1] + 0.36, tower[2]],
            0.1,
            0.16,
            4,
            b.color("brass"),
            std::f32::consts::FRAC_PI_4,
        );
        let tiles = building_tiles(terrain, climate, town);
        let spots = tiles
            .iter()
            .flat_map(|&index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)));
        let wanted = houses.standing[town] + houses.ruined[town];
        for (n, (index, slot)) in spots.take(wanted).enumerate() {
            let (at, yaw) = house_spot(terrain, index, slot);
            // Ruins stand at the edge of town, where the newest houses were.
            let ruin = n >= houses.standing[town];
            let size = [0.24, 0.13, 0.18];
            if ruin {
                let rubble = b.color("rock_mid");
                b.block(
                    at,
                    yaw,
                    [0.24, 0.06, 0.18],
                    b.color("plaster_shadow"),
                    Some(rubble),
                );
                continue;
            }
            b.block(at, yaw, size, wall, None);
            b.gable(at, yaw, size, 0.1, roof, ends);
            // A door on the long side, a hair in front of the wall.
            let (s, c) = yaw.sin_cos();
            let front = |x: f32, y: f32| -> Point {
                let z = size[2] / 2.0 + 0.004;
                [at[0] + x * c - z * s, at[1] + y, at[2] + x * s + z * c]
            };
            b.face(
                &[
                    front(-0.025, 0.0),
                    front(0.025, 0.0),
                    front(0.025, 0.08),
                    front(-0.025, 0.08),
                ],
                door,
                at,
            );
        }
    }
    b.mesh
}

/// Leaf color of broadleaf trees through the year; pines stay dark green.
pub fn leaves(season: Season) -> &'static str {
    match season {
        Season::Spring => "leaf_light",
        Season::Summer => "leaf_mid",
        Season::Harvest => "terracotta",
        Season::Winter => "wood_mid",
    }
}

/// Trees of the wooded biomes (pines in forest, broadleaf in jungle and marsh) and a few lone
/// trees on open land, away from settled towns.
pub fn trees(terrain: &Terrain, palette: &Palette, climate: &Climate) -> ReliefMesh {
    let mut b = Builder::new(palette);
    let pine = [b.color("leaf_dark"), b.color("forest")];
    let leaf = b.color(leaves(climate.season));
    let bare = climate.season == Season::Winter;
    for (index, tile) in terrain.tiles.iter().enumerate() {
        if tile.elevation <= terrain.sea_level || tile.freshwater != Freshwater::None {
            continue;
        }
        let near_town = terrain.towns.iter().enumerate().any(|(town, site)| {
            climate.settled.get(town) == Some(&true)
                && hex_distance(index, site.tile, terrain.width) <= 1
        });
        if near_town || is_field(terrain, index, climate).is_some() {
            continue;
        }
        let hash = scatter(index);
        let count = match tile.biome {
            6 | 8 => 1 + usize::from(hash.is_multiple_of(2)),
            7 => usize::from(hash.is_multiple_of(3)),
            5 | 9 if relief::height(terrain, index) > relief::SHORE => {
                usize::from(hash.is_multiple_of(8))
            }
            _ => 0,
        };
        let [x, y, z] = tile_point(terrain, index);
        for k in 0..count {
            let h = scatter(index * 31 + k + 1);
            let angle = (h % 360) as f32 * std::f32::consts::TAU / 360.0;
            let reach = 0.12 + (h % 17) as f32 * 0.01;
            let at = [x + reach * angle.cos(), y, z + reach * angle.sin()];
            let size = 0.8 + (h % 9) as f32 * 0.05;
            let twist = (h % 60) as f32 * 0.0174;
            if tile.biome == 8 {
                b.trunk(at, 0.06 * size);
                b.cone(
                    [at[0], at[1] + 0.05 * size, at[2]],
                    0.12 * size,
                    0.2 * size,
                    6,
                    pine[0],
                    twist,
                );
                b.cone(
                    [at[0], at[1] + 0.15 * size, at[2]],
                    0.085 * size,
                    0.17 * size,
                    6,
                    pine[1],
                    twist + 0.5,
                );
            } else {
                b.trunk(at, 0.1 * size);
                let crown = if bare { 0.6 } else { 1.0 };
                b.crown(
                    [at[0], at[1] + 0.07 * size, at[2]],
                    0.13 * size * crown,
                    0.2 * size * crown,
                    leaf,
                    twist,
                );
            }
        }
    }
    b.mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn island() -> (Terrain, Palette) {
        (Terrain::generate(42), Palette::load().unwrap())
    }

    fn faces_out(mesh: &ReliefMesh) {
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert_eq!(mesh.positions.len(), mesh.colors.len());
        for tri in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|i| mesh.positions[tri[i] as usize]);
            let facing = cross(sub(b, a), sub(c, a));
            assert!(dot(facing, mesh.normals[tri[0] as usize]) > 0.0);
        }
        assert!(mesh.positions.iter().flatten().all(|v| v.is_finite()));
    }

    #[test]
    fn houses_follow_population_and_ruins_follow_lost_homes() {
        let world =
            World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        let houses = Houses::of(&world);
        for (town, state) in world.towns().iter().enumerate() {
            if state.population == 0 {
                assert_eq!(houses.standing[town], 0);
            } else {
                let expected =
                    (state.population.div_ceil(PEOPLE_PER_HOUSE) as usize).min(MAX_HOUSES);
                assert_eq!(houses.standing[town], expected);
            }
            assert_eq!(houses.ruined[town], 0, "a new world has no ruins");
        }
        assert!(houses.standing.iter().sum::<usize>() > 20);
    }

    #[test]
    fn houses_stand_on_their_own_town_at_ground_height() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        for town in 0..TOWN_COUNT {
            let tiles = building_tiles(&terrain, &climate, town);
            assert!(
                tiles.len() * HOUSES_PER_TILE >= 12,
                "town {town} has room for a dozen houses"
            );
            for &index in &tiles {
                assert_eq!(usize::from(terrain.tiles[index].town), town + 1);
                let (at, _) = house_spot(&terrain, index, 0);
                assert_eq!(at[1], relief::height(&terrain, index));
            }
        }
        let houses = Houses {
            standing: [10; TOWN_COUNT],
            ..Houses::default()
        };
        let mesh = towns(&terrain, &palette, &climate, &houses);
        faces_out(&mesh);
        assert!(mesh.triangles() > 0);
    }

    #[test]
    fn more_people_more_houses_and_ruins_lose_their_roofs() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        let mut few = Houses::default();
        few.standing[1] = 4;
        let mut many = few;
        many.standing[1] = 20;
        let small = towns(&terrain, &palette, &climate, &few).triangles();
        let large = towns(&terrain, &palette, &climate, &many).triangles();
        assert!(large > small);
        let mut burnt = few;
        burnt.standing[1] = 2;
        burnt.ruined[1] = 2;
        // A ruin is a low block with no roof: fewer triangles than the house it was.
        assert!(towns(&terrain, &palette, &climate, &burnt).triangles() < small);
    }

    #[test]
    fn trees_grow_in_the_woods_and_keep_clear_of_towns() {
        let (terrain, palette) = island();
        let climate = Climate::calm();
        let mesh = trees(&terrain, &palette, &climate);
        faces_out(&mesh);
        assert!(mesh.triangles() > 1_000, "the woods are dense");
        assert_eq!(mesh, trees(&terrain, &palette, &climate));
        let mut autumn = climate;
        autumn.season = Season::Harvest;
        let turned = trees(&terrain, &palette, &autumn);
        assert_eq!(turned.positions, mesh.positions);
        assert_ne!(turned.colors, mesh.colors);
        for (town, site) in terrain.towns.iter().enumerate() {
            let [cx, _, cz] = tile_point(&terrain, site.tile);
            let close = mesh
                .positions
                .iter()
                .any(|p| (p[0] - cx).hypot(p[2] - cz) < 0.5);
            assert!(!close, "no tree on the plaza of town {town}");
        }
    }
}
