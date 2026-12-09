use macroquad::prelude::*;
use strata_sim::{
    campaign::island_of,
    demo_world::TOWN_COUNT,
    terrain::{Freshwater, Terrain},
};

use crate::{
    hex_view::HexView,
    illustrated_map::MapArt,
    island::{Island, Walker},
    sea_routes, Demo, MAP,
};

pub struct SeededMap {
    pub grid: HexView,
    pub towns: [Vec2; TOWN_COUNT],
    fields: [Vec<usize>; TOWN_COUNT],
    lanes: sea_routes::SeaLanes,
    art: Option<MapArt>,
}

impl SeededMap {
    pub fn new(terrain: &Terrain) -> Self {
        let grid = HexView::fit(terrain, MAP);
        let towns = std::array::from_fn(|town| grid.center(terrain.towns[town].tile));
        let mut fields = std::array::from_fn(|_| Vec::new());
        for (index, cell) in terrain.tiles.iter().enumerate() {
            if let Some(town) = cell.town.checked_sub(1) {
                if cell.freshwater == Freshwater::None {
                    fields[usize::from(town)].push(index);
                }
            }
        }
        let mut lanes = sea_routes::generated_paths(terrain);
        for point in lanes.iter_mut().flatten().flatten() {
            *point = grid.center(point.y as usize * terrain.width + point.x as usize);
        }
        Self {
            grid,
            towns,
            fields,
            lanes,
            art: None,
        }
    }

    pub fn prepare(&mut self, island: &Island, terrain: &Terrain, seed: u32, show_puerto: bool) {
        self.art
            .get_or_insert_with(|| MapArt::new(island, terrain, &self.grid, seed, show_puerto));
    }

    pub fn landmark(&self, place: usize) -> Option<Vec2> {
        self.art.as_ref()?.landmarks[place]
    }

    pub fn resident_pins(&self) -> [(f32, f32); TOWN_COUNT] {
        self.towns.map(|point| {
            let fraction = (point - MAP.point()) / MAP.size();
            (fraction.x, fraction.y)
        })
    }

    pub fn position_walkers(
        &self,
        walkers: &mut Vec<Walker>,
        terrain: &Terrain,
        followed: Option<usize>,
    ) {
        let followed_town = walkers
            .iter()
            .find(|actor| Some(actor.id) == followed)
            .map(|actor| actor.town);
        let mut slots: [usize; TOWN_COUNT] = std::array::from_fn(|town| {
            (self.fields[town].len() / 4).clamp(2, 16) - usize::from(followed_town == Some(town))
        });
        walkers.retain(|actor| {
            if Some(actor.id) == followed {
                return true;
            }
            let slot = &mut slots[actor.town];
            if *slot == 0 {
                return false;
            }
            *slot -= 1;
            true
        });
        let mut occupied: [Vec<usize>; TOWN_COUNT] = std::array::from_fn(|_| Vec::new());
        for actor in &mut *walkers {
            let near = self.towns[actor.town].lerp(actor.pos, 0.72);
            let used = &mut occupied[actor.town];
            actor.pos = self.walkable_position(actor.town, near, terrain, used);
            if let Some(index) = self.grid.at(actor.pos) {
                used.push(index);
            }
        }
        walkers.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y));
    }

    fn walkable_position(
        &self,
        town: usize,
        near: Vec2,
        terrain: &Terrain,
        used: &[usize],
    ) -> Vec2 {
        if self.grid.at(near).is_some_and(|index| {
            let cell = &terrain.tiles[index];
            usize::from(cell.town) == town + 1
                && cell.freshwater == Freshwater::None
                && !used.contains(&index)
        }) {
            return near;
        }
        self.fields[town]
            .iter()
            .filter(|index| !used.contains(index))
            .map(|&index| self.grid.center(index))
            .min_by(|a, b| {
                a.distance_squared(near)
                    .total_cmp(&b.distance_squared(near))
            })
            .unwrap_or(self.towns[town])
    }

    pub fn paint(&self, world: &strata_sim::demo_world::World, time: f32) {
        self.art
            .as_ref()
            .expect("prepared map art")
            .draw(&self.grid, world, time, &self.towns);
    }

    pub fn draw_routes(&self, demo: &Demo, island: &Island) {
        if demo.show_routes {
            for (from, row) in self.lanes.iter().enumerate() {
                for lane in row.iter().skip(from + 1) {
                    for point in lane.iter().step_by(2) {
                        draw_circle(
                            point.x,
                            point.y,
                            1.6 / demo.view.zoom().sqrt(),
                            sea_routes::INK,
                        );
                    }
                }
            }
        }
        let campaign = demo.world.campaign().expect("generated campaign");
        for cargo in campaign.sea_cargo() {
            let lane = &self.lanes[island_of(cargo.from)][island_of(cargo.to)];
            if let Some((point, west)) =
                sea_routes::voyage_position(lane, cargo, campaign.day(), demo.remainder)
            {
                island.draw_cargo_boat(point, 23.0 / demo.view.zoom().max(1.0), west);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_and_play_use_identical_tiles_and_real_town_positions() {
        for seed in [0, 1, 3, 42] {
            let terrain = Terrain::watersheds(seed);
            let map = SeededMap::new(&terrain);
            let preview = HexView::fit(&terrain, Rect::new(635.0, 154.0, 540.0, 492.0));
            for (town, site) in terrain.towns.iter().enumerate() {
                assert_eq!(map.grid.at(map.towns[town]), Some(site.tile));
                assert_eq!(preview.at(preview.center(site.tile)), Some(site.tile));
                let near = map.towns[town] + vec2(180.0, 180.0);
                let settled = map.walkable_position(town, near, &terrain, &[]);
                let tile = map.grid.at(settled).unwrap();
                assert_eq!(usize::from(terrain.tiles[tile].town), town + 1);
                assert!(terrain.tiles[tile].biome > 0);
            }
            for lane in map.lanes.iter().flatten() {
                for &point in lane {
                    assert!(terrain.tiles[map.grid.at(point).unwrap()].is_sea());
                }
            }
        }
    }
}
