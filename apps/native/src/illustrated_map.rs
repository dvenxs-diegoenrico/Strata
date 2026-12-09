use macroquad::prelude::*;
use strata_sim::{
    demo_world::{World, TOWN_COUNT},
    terrain::{Freshwater, Terrain},
};

use crate::{
    hex_view::HexView,
    island::{
        blank, quad, rain_at,
        settlements::{archipelago_point, LANDMARKS},
        texture_uv, Island, Layout, Season, OPEN_SEA, SCREE,
    },
    places, TOWN_POINTS,
};

const SHALLOW: &str = "water_coastal_origins_shallow-a_base";
const BEACH: &str = "terrain_coastal_origins_beach-a_base";
const MEADOW: &str = "terrain_woodland_origins_meadow-a_base";
const ROAD: &str = "terrain_riverine_village_road-cross_intact";
const FIELD: &str = "terrain_farmland_village_fertile-a_base";
const REEDS: &str = "vegetation_riverine_origins_reeds-a_base";
const ATLAS_ORDER: [usize; 4] = [0, 1, 2, 3];

struct Object<'a> {
    cell: usize,
    sprite: &'a str,
    scale: f32,
}

struct TownArt<'a> {
    landmarks: [Option<usize>; LANDMARKS.len()],
    roads: Vec<Option<&'a str>>,
    objects: Vec<Object<'a>>,
}

impl<'a> TownArt<'a> {
    fn place(terrain: &Terrain, grid: &HexView, layout: &'a Layout, show_puerto: bool) -> Self {
        let mut plan = Self {
            landmarks: [None; LANDMARKS.len()],
            roads: vec![None; terrain.tiles.len()],
            objects: Vec::new(),
        };
        let size = Vec2::new(layout.size[0] as f32, layout.size[1] as f32);
        let source = TOWN_POINTS.map(|pos| Vec2::from(pos) * size);
        for (town, &old) in source.iter().enumerate() {
            if town == 0 && !show_puerto {
                continue;
            }
            let center = grid.center(terrain.towns[town].tile);
            let project = |point: Vec2| center + (point - old) * (grid.radius * 1.6);
            let land = |index: usize| {
                let tile = &terrain.tiles[index];
                usize::from(tile.town) == town + 1 && tile.freshwater == Freshwater::None
            };
            let mut sites: Vec<_> = terrain
                .tiles
                .iter()
                .enumerate()
                .filter_map(|(index, _)| land(index).then_some(index))
                .collect();
            let reserve = |sites: &mut Vec<usize>, point, fits: &dyn Fn(usize) -> bool| {
                let (candidate, _) = sites
                    .iter()
                    .enumerate()
                    .filter(|(_, index)| fits(**index))
                    .min_by(|(_, a), (_, b)| {
                        grid.center(**a)
                            .distance_squared(point)
                            .total_cmp(&grid.center(**b).distance_squared(point))
                    })?;
                Some(sites.swap_remove(candidate))
            };
            for place in places::indices(town) {
                let landmark = &LANDMARKS[place];
                let origin = Vec2::from(archipelago_point(landmark.point).map(|n| n as f32))
                    + Vec2::splat(0.5);
                let near = project(origin);
                let cell = reserve(&mut sites, near, &|cell| match place {
                    3 => grid
                        .neighbors(cell)
                        .any(|other| terrain.tiles[other].freshwater == Freshwater::River),
                    6 => grid
                        .neighbors(cell)
                        .any(|other| terrain.tiles[other].is_sea()),
                    _ => true,
                });
                if let Some(cell) = cell {
                    plan.landmarks[place] = Some(cell);
                    let sprite = landmark
                        .sprite
                        .or((place == 6).then_some("prop_harbor_town_crate-a_intact"));
                    if let Some(sprite) = sprite {
                        plan.objects.push(Object {
                            cell,
                            sprite,
                            scale: 1.45,
                        });
                    }
                }
            }
            for house in &layout.buildings {
                let position = vec2(house.x + 0.5, house.y + 0.5);
                if position.distance_squared(old) > 32.0
                    || source.iter().enumerate().any(|(peer, &near)| {
                        peer != town
                            && position.distance_squared(near) < position.distance_squared(old)
                    })
                {
                    continue;
                }
                if places::indices(town).any(|place| {
                    let point = archipelago_point(LANDMARKS[place].point);
                    vec2(point[0] as f32, point[1] as f32) + Vec2::splat(0.5) == position
                }) {
                    continue;
                }
                let near = project(position);
                if let Some(cell) = reserve(&mut sites, near, &|index| {
                    grid.center(index).distance_squared(near) <= (grid.radius * 2.7).powi(2)
                }) {
                    plan.objects.push(Object {
                        cell,
                        sprite: &house.sprites[&house.state],
                        scale: 1.26,
                    });
                }
            }
            for (index, tuple) in layout.cells.iter().enumerate() {
                let sprite = &layout.tiles[tuple.0];
                if !sprite.contains("_road-") {
                    continue;
                }
                let point = vec2(
                    (index % layout.size[0]) as f32,
                    (index / layout.size[0]) as f32,
                ) + Vec2::splat(0.5);
                if point.distance_squared(old) <= 31.0 {
                    if let Some(cell) = grid.at(project(point)).filter(|&cell| land(cell)) {
                        plan.roads[cell] = Some(sprite);
                    }
                }
            }
            if land(terrain.towns[town].tile) {
                plan.roads[terrain.towns[town].tile].get_or_insert(ROAD);
            }
        }
        plan
    }
}

pub struct MapArt {
    ground: Vec<Mesh>,
    relief: crate::mountain_relief::MountainRelief,
    water: [Vec<Mesh>; 4],
    objects: Vec<Mesh>,
    fields: Vec<(Vec2, usize)>,
    pub landmarks: [Option<Vec2>; LANDMARKS.len()],
}

impl MapArt {
    pub fn new(
        island: &Island,
        terrain: &Terrain,
        grid: &HexView,
        seed: u32,
        show_puerto: bool,
    ) -> Self {
        let atlas = island.atlas();
        let layout = island.layout();
        let mut plan = TownArt::place(terrain, grid, layout, show_puerto);
        let axial_size = vec2(layout.size[0] as f32, layout.size[1] as f32);
        let tile_size = grid.bounds.size() / axial_size;
        let mut ground = Vec::new();
        let mut fields = Vec::new();
        let mut wet = Vec::new();
        for (index, tile) in terrain.tiles.iter().enumerate() {
            let shore = grid
                .neighbors(index)
                .any(|other| terrain.tiles[other].is_sea());
            if tile.freshwater != Freshwater::None
                || (tile.is_sea()
                    && grid
                        .neighbors(index)
                        .any(|other| !terrain.tiles[other].is_sea()))
            {
                wet.push(index);
                continue;
            }
            if tile.is_sea() {
                continue;
            }
            let variant = scatter(seed, index);
            let owned = tile.town > 0 && (show_puerto || tile.town != 1);
            let field = owned && tile.fertility >= 51 && variant % 5 < 2;
            let sprite = plan.roads[index].unwrap_or_else(|| match tile.biome {
                1 => {
                    if variant % 4 == 0 {
                        "terrain_highland_origins_mountain-a_base"
                    } else {
                        SCREE
                    }
                }
                2 | 3 => SCREE,
                4 => BEACH,
                5 if variant % 3 == 0 => "terrain_coastal_origins_grass-sand_base",
                6 | 8 => {
                    if variant % 3 == 0 {
                        "vegetation_woodland_origins_forest-b_base"
                    } else {
                        "vegetation_woodland_origins_forest-a_base"
                    }
                }
                _ if field => {
                    if variant % 2 == 0 {
                        FIELD
                    } else {
                        "terrain_farmland_village_fertile-b_base"
                    }
                }
                _ if shore && tile.elevation.saturating_sub(terrain.sea_level) < 13 => BEACH,
                _ => MEADOW,
            });
            let point = grid.center(index);
            textured_hex(
                batch(&mut ground, atlas),
                atlas,
                point,
                grid.radius,
                island.frame(sprite, 0),
            );
            if sprite.starts_with("terrain_farmland_village_fertile") {
                fields.push((point, usize::from(tile.town - 1)));
            }
            if plan.roads[index].is_none()
                && (tile.town == 0 || !plan.objects.iter().any(|object| object.cell == index))
            {
                let prop = match tile.biome {
                    1 if variant % 15 == 0 => Some("prop_volcanic_origins_rock-a_intact"),
                    6 | 8 if variant % 12 < 2 => Some(if variant % 2 == 0 {
                        "vegetation_woodland_origins_tree-a_base"
                    } else {
                        "vegetation_woodland_origins_tree-b_base"
                    }),
                    7 if variant % 5 == 0 => Some(REEDS),
                    _ if shore && tile.temperature > 150 && variant % 14 == 0 => {
                        Some("vegetation_coastal_origins_palm-a_base")
                    }
                    _ if sprite == MEADOW && !field && variant % 25 == 0 => {
                        Some("vegetation_woodland_origins_shrub-a_base")
                    }
                    _ => None,
                };
                if let Some(sprite) = prop {
                    plan.objects.push(Object {
                        cell: index,
                        sprite,
                        scale: 1.0 + (variant % 3) as f32 * 0.13,
                    });
                }
            }
        }
        let water = std::array::from_fn(|frame| {
            let mut meshes = Vec::new();
            let open_water = island.frame(OPEN_SEA, frame);
            for y in 0..layout.size[1] {
                for x in 0..layout.size[0] {
                    let pos = grid.bounds.point() + vec2(x as f32, y as f32) * tile_size;
                    let rect = Rect::new(pos.x, pos.y, tile_size.x, tile_size.y);
                    quad(
                        batch(&mut meshes, atlas),
                        atlas,
                        rect,
                        open_water,
                        ATLAS_ORDER,
                    );
                }
            }
            let shallows = island.frame(SHALLOW, frame);
            for &index in &wet {
                textured_hex(
                    batch(&mut meshes, atlas),
                    atlas,
                    grid.center(index),
                    grid.radius,
                    shallows,
                );
            }
            meshes
        });
        plan.objects
            .sort_by(|a, b| grid.center(a.cell).y.total_cmp(&grid.center(b.cell).y));
        let mut objects = Vec::new();
        for object in plan.objects {
            let size = tile_size * object.scale;
            let point = grid.center(object.cell) - size * 0.5;
            quad(
                batch(&mut objects, atlas),
                atlas,
                Rect::new(point.x, point.y, size.x, size.y),
                island.frame(object.sprite, 0),
                ATLAS_ORDER,
            );
        }
        Self {
            ground,
            relief: crate::mountain_relief::MountainRelief::new(terrain, grid, island.scree()),
            water,
            objects,
            fields,
            landmarks: plan
                .landmarks
                .map(|cell| cell.map(|index| grid.center(index))),
        }
    }

    pub fn draw(&self, grid: &HexView, world: &World, time: f32, towns: &[Vec2; TOWN_COUNT]) {
        let water = &self.water[(time * 3.0) as usize % self.water.len()];
        for mesh in water.iter().chain(&self.ground) {
            draw_mesh(mesh);
        }
        self.relief.draw();
        for mesh in &self.objects {
            draw_mesh(mesh);
        }
        let (overlay, field) = Season::at(world.calendar().month).colors();
        let bounds = grid.bounds;
        draw_rectangle(bounds.x, bounds.y, bounds.w, bounds.h, overlay);
        for &(point, town) in &self.fields {
            let color = if world.towns()[town].drought() {
                color_u8!(191, 105, 52, 143)
            } else {
                field
            };
            draw_poly(point.x, point.y, 6, grid.radius, 30.0, color);
        }
        for (&center, town) in towns.iter().zip(world.towns()) {
            if !town.drought() && town.weather >= 117 {
                rain_at(center, time);
            }
        }
    }
}

fn scatter(seed: u32, index: usize) -> u32 {
    let mut value = (index as u32).wrapping_mul(0x9e37_79b1) ^ seed;
    value = (value ^ (value >> 16)).wrapping_mul(0x7feb_352d);
    value ^ (value >> 15)
}

fn batch<'a>(meshes: &'a mut Vec<Mesh>, atlas: &Texture2D) -> &'a mut Mesh {
    if meshes
        .last()
        .is_none_or(|mesh| mesh.vertices.len() >= 4_000)
    {
        meshes.push(blank(atlas));
    }
    meshes.last_mut().expect("mesh batch")
}

fn textured_hex(mesh: &mut Mesh, atlas: &Texture2D, center: Vec2, radius: f32, source: Rect) {
    const W: f32 = 0.866_025_4;
    let [tl, tr, _, bl] = texture_uv(source, ATLAS_ORDER, None);
    let lower = (tr - tl) / (2.0 * W);
    let down = (bl - tl) * 0.5;
    let first = mesh.vertices.len() as u16;
    for (x, y) in [
        (0.0, 0.0),
        (W, 0.5),
        (0.0, 1.0),
        (-W, 0.5),
        (-W, -0.5),
        (0.0, -1.0),
        (W, -0.5),
    ] {
        let position = center + vec2(x, y) * radius;
        let uv = (tl + lower * (x + W) + down * (y + 1.0)) / atlas.size();
        mesh.vertices
            .push(Vertex::new(position.x, position.y, 0.0, uv.x, uv.y, WHITE));
    }
    for side in 0..6 {
        mesh.indices
            .extend([first, first + 1 + side, first + 1 + (side + 1) % 6]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::MAP;

    #[test]
    fn original_buildings_stay_inside_generated_town_territory() {
        let layout = Island::authored_layout();
        for seed in [1, 3, 42] {
            let terrain = Terrain::watersheds(seed);
            let grid = HexView::fit(&terrain, MAP);
            let plan = TownArt::place(&terrain, &grid, &layout, true);
            for (town, _) in terrain.towns.iter().enumerate() {
                assert!(places::indices(town).any(|place| plan.landmarks[place].is_some()));
                for index in places::indices(town).filter_map(|place| plan.landmarks[place]) {
                    assert_eq!(usize::from(terrain.tiles[index].town), town + 1);
                    assert_eq!(terrain.tiles[index].freshwater, Freshwater::None);
                }
            }
            for object in plan.objects {
                assert!(
                    layout
                        .buildings
                        .iter()
                        .any(|house| house.sprites[&house.state] == object.sprite)
                        || layout.props.iter().any(|prop| prop.sprite == object.sprite)
                );
                assert!(terrain.tiles[object.cell].biome > 0);
            }
        }
    }
}
