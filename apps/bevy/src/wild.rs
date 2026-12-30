//! The wild: what the land itself shows, tile by tile, from the terrain the simulation made.
//! A lake has lily pads and a heron; a river has stones at its spring and in it, falls where it
//! drops a terrace and a bridge wherever a road crosses it (`roads`); a shore has a gull's rock, driftwood, or
//! the nets of a town that fishes; a wood has fallen trunks, a plain butterflies in the warm
//! months, a desert bones, a mountain crags and a cairn on every summit. Nothing here is
//! rolled at run time: the same island always carries the same things in the same places, and
//! the season decides which of them are there.
use bevy::prelude::*;
use strata_sim::terrain::{hex_distance, Freshwater, Terrain};

use crate::dressing::troupe::Stage;
use crate::dressing::{Coat, Company, Moment, Piece};
use crate::kit::wild::DROP;
use crate::kit::{forms, motion};
use crate::relief::{self, scatter};
use crate::roads::{Paths, Roads};
use crate::scenery::{self, Point};
use crate::seasons::{Climate, Season};
use crate::sim::Sim;

/// A town's nets dry on beaches no farther from its hall than this.
pub const NET_REACH: i32 = 3;

fn neighbours(terrain: &Terrain, index: usize) -> impl Iterator<Item = usize> + '_ {
    let (x, y) = (index % terrain.width, index / terrain.width);
    (0..6).filter_map(move |edge| relief::neighbour(terrain, x, y, edge))
}

fn is_sea(terrain: &Terrain, index: usize) -> bool {
    terrain.tiles[index].elevation <= terrain.sea_level
}

fn is_water(terrain: &Terrain, index: usize) -> bool {
    is_sea(terrain, index) || terrain.tiles[index].freshwater != Freshwater::None
}

/// The turn that points a model's front (+z) from one point of the ground toward another.
pub fn facing(from: Point, to: Point) -> f32 {
    (-(to[0] - from[0])).atan2(to[2] - from[2])
}

fn piece(model: &'static str, at: Point, yaw: f32, hash: u32) -> Piece {
    Piece {
        model,
        at,
        yaw,
        beat: hash % motion::STEPS,
        scale: 1.0,
        coat: Coat::Grown,
    }
}

/// A point of a tile away from its middle, where the trees do not stand.
fn aside(centre: Point, hash: u32, reach: f32) -> Point {
    let angle = (hash % 360) as f32 * std::f32::consts::TAU / 360.0;
    [
        centre[0] + reach * angle.cos(),
        centre[1],
        centre[2] + reach * angle.sin(),
    ]
}

/// Where a river falls: for a river tile with lower water next to it, the lowest such
/// neighbour and how many terraces down it lies.
pub fn fall(terrain: &Terrain, index: usize) -> Option<(usize, u32)> {
    if terrain.tiles[index].freshwater != Freshwater::River {
        return None;
    }
    let top = relief::height(terrain, index);
    neighbours(terrain, index)
        .filter(|&next| is_water(terrain, next))
        .map(|next| (next, relief::height(terrain, next)))
        .filter(|&(_, low)| top - low > DROP * 0.5)
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)))
        .map(|(next, low)| (next, ((top - low) / DROP).round() as u32))
}

/// Everything the wild shows on the island this season.
pub fn pieces(terrain: &Terrain, climate: &Climate, roads: &Roads) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    // Nothing wild lies in the way: only what a road goes over, or beside.
    let clear = |piece: &Piece| {
        matches!(
            piece.model,
            "wild_waterfall" | "wild_sea_rock" | "wild_lilies" | "wild_heron"
        ) || roads.is_clear(terrain, piece.at[0], piece.at[2])
    };
    out.extend(roads.spans.iter().map(|span| {
        let hash = scatter((span.at[0] * 64.0) as i32 as usize);
        let mut bridge = piece(
            forms::in_look("wild_bridge", span.look),
            span.at,
            span.yaw,
            hash,
        );
        bridge.scale = span.scale;
        bridge
    }));
    let bridges = out.len();
    let winter = climate.season == Season::Winter;
    let warm = matches!(climate.season, Season::Spring | Season::Summer);
    let settled: Vec<usize> = terrain
        .towns
        .iter()
        .enumerate()
        .filter(|(town, _)| climate.settled.get(*town) == Some(&true))
        .map(|(_, site)| site.tile)
        .collect();
    for index in 0..terrain.tiles.len() {
        let tile = &terrain.tiles[index];
        let centre = scenery::tile_point(terrain, index);
        let hash = scatter(index * 29 + 3);
        let lot = hash as usize;
        if is_sea(terrain, index) {
            // A rock off the shore, never out in the open sea.
            let coastal = neighbours(terrain, index).any(|next| !is_sea(terrain, next));
            if coastal && lot.is_multiple_of(9) {
                out.push(piece(
                    "wild_sea_rock",
                    aside(centre, hash, 0.18),
                    hash as f32,
                    hash,
                ));
            }
            continue;
        }
        match tile.freshwater {
            Freshwater::Lake => {
                if !winter && lot.is_multiple_of(2) {
                    out.push(piece(
                        "wild_lilies",
                        aside(centre, hash, 0.2),
                        hash as f32,
                        hash,
                    ));
                }
                if !winter && lot % 5 == 1 {
                    out.push(piece(
                        "wild_heron",
                        aside(centre, hash / 7, 0.3),
                        hash as f32,
                        hash,
                    ));
                }
                continue;
            }
            Freshwater::River => {
                if let Some((next, drops)) = fall(terrain, index) {
                    // The river comes down in ledges, one for each terrace it drops, spaced
                    // along its run from this tile to the water below and facing downstream.
                    let below = scenery::tile_point(terrain, next);
                    for step in 0..drops {
                        let t = (step + 1) as f32 / (drops + 1) as f32;
                        let (x, z) = (
                            centre[0] + (below[0] - centre[0]) * t,
                            centre[2] + (below[2] - centre[2]) * t,
                        );
                        // Only where the stream is drawn: a town paves over its own tile, and
                        // a ledge of white water on a dry plaza would be a lie.
                        if crate::ground::water(terrain, x, z) <= 0.5 {
                            continue;
                        }
                        let at = [x, relief::ground_at(terrain, x, z), z];
                        out.push(piece(
                            "wild_waterfall",
                            at,
                            facing(centre, below),
                            hash + step,
                        ));
                    }
                } else if crate::ground::is_spring(terrain, index) {
                    // It comes out from among stones.
                    let away = neighbours(terrain, index)
                        .find(|&next| terrain.tiles[next].freshwater != Freshwater::None)
                        .map_or(0.0, |next| {
                            facing(scenery::tile_point(terrain, next), centre)
                        });
                    let (s, c) = away.sin_cos();
                    let at = [centre[0] - 0.1 * s, centre[1], centre[2] + 0.1 * c];
                    let mut stones = piece("nature_boulders", at, hash as f32, hash);
                    stones.scale = 0.55;
                    out.push(stones);
                } else if lot.is_multiple_of(3) {
                    out.push(piece("wild_stones", centre, hash as f32, hash));
                }
                continue;
            }
            Freshwater::None => {}
        }
        // Dry land: nothing wild on a town's own ground or in its fields.
        let near_town = settled
            .iter()
            .any(|&site| hex_distance(index, site, terrain.width) <= 1);
        if near_town
            || climate.is_cleared(index)
            || relief::is_field(terrain, index, climate).is_some()
        {
            continue;
        }
        let sea_side = neighbours(terrain, index).find(|&next| is_sea(terrain, next));
        if let Some(sea) = sea_side.filter(|_| centre[1] <= relief::SHORE + 1e-4) {
            // A beach: the nets of a town that is near, or what the tide left.
            let town_near = settled
                .iter()
                .any(|&site| hex_distance(index, site, terrain.width) <= NET_REACH);
            let toward = facing(centre, scenery::tile_point(terrain, sea));
            if town_near && lot.is_multiple_of(3) {
                out.push(piece("wild_nets", centre, toward, hash));
            } else if lot.is_multiple_of(4) {
                out.push(piece(
                    "wild_driftwood",
                    aside(centre, hash, 0.15),
                    hash as f32,
                    hash,
                ));
            }
            continue;
        }
        // A summit: higher than everything around it, and well above the plain.
        let summit = centre[1] >= relief::SHORE + 2.0 * relief::TERRACE
            && neighbours(terrain, index).all(|next| relief::height(terrain, next) < centre[1]);
        if summit {
            out.push(piece(
                "wild_cairn",
                aside(centre, hash, 0.32),
                hash as f32,
                hash,
            ));
        }
        match climate.biome(terrain, index) {
            1 if lot.is_multiple_of(3) => {
                let mut crag = piece("wild_crag", aside(centre, hash, 0.08), hash as f32, hash);
                crag.scale = 0.8 + (lot % 4) as f32 * 0.1;
                out.push(crag);
            }
            2 if lot.is_multiple_of(3) => {
                out.push(piece(
                    "wild_ice",
                    aside(centre, hash, 0.1),
                    hash as f32,
                    hash,
                ));
            }
            4 if lot % 20 == 1 => {
                out.push(piece(
                    "wild_bones",
                    aside(centre, hash, 0.3),
                    hash as f32,
                    hash,
                ));
            }
            5 | 9 if warm && lot % 16 == 2 => {
                out.push(piece(
                    "wild_butterflies",
                    aside(centre, hash, 0.34),
                    hash as f32,
                    hash,
                ));
            }
            6 if lot % 5 == 1 => {
                out.push(piece(
                    "wild_log",
                    aside(centre, hash, 0.36),
                    hash as f32,
                    hash,
                ));
            }
            7 if !winter && lot.is_multiple_of(6) => {
                out.push(piece(
                    "wild_heron",
                    aside(centre, hash, 0.34),
                    hash as f32,
                    hash,
                ));
            }
            8 if lot % 4 == 1 => {
                out.push(piece(
                    "wild_log",
                    aside(centre, hash, 0.36),
                    hash as f32,
                    hash,
                ));
            }
            _ => {}
        }
    }
    let mut n = 0;
    out.retain(|piece| {
        n += 1;
        n <= bridges || clear(piece)
    });
    out
}

/// Marks each thing of the wild.
#[derive(Component, Clone)]
pub struct Wild;

pub struct WildPlugin;

impl Plugin for WildPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show);
    }
}

#[derive(Default)]
struct Kept {
    moment: Option<Moment>,
    key: Option<(u32, Climate)>,
    company: Company,
}

fn show(mut stage: Stage, sim: Res<Sim>, mut paths: ResMut<Paths>, mut kept: Local<Kept>) {
    let world = sim.world();
    let (Some(campaign), true) = (world.campaign(), stage.paints.is_some()) else {
        return;
    };
    let kept = &mut *kept;
    kept.company.work(&mut stage);
    let seconds = crate::people::stepped(stage.time.elapsed_secs());
    let moment = (sim.generation(), campaign.day(), motion::step_at(seconds));
    if kept.moment.replace(moment) == Some(moment) {
        return;
    }
    let terrain = campaign.terrain();
    let key = (sim.generation(), Climate::of(world));
    if kept.key.as_ref() != Some(&key) {
        let roads = paths.of(key.0, terrain, &key.1);
        let pieces = pieces(terrain, &key.1, &roads);
        kept.company.set(&mut stage, terrain, key.1.season, &pieces);
        kept.key = Some(key);
    }
    kept.company.draw(&mut stage, &Wild, terrain, seconds);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dressing;
    use crate::kit::find;
    use crate::palette::Palette;
    use std::collections::BTreeMap;

    fn island(seed: u32) -> (Sim, Palette) {
        (Sim::new(seed), Palette::load().unwrap())
    }

    fn tally(pieces: &[Piece]) -> BTreeMap<&'static str, usize> {
        let mut out = BTreeMap::new();
        for piece in pieces {
            *out.entry(piece.model).or_insert(0) += 1;
        }
        out
    }

    #[test]
    fn every_wild_thing_stands_where_the_terrain_says() {
        let mut seen = BTreeMap::new();
        for seed in [42, 7, 1234] {
            let (sim, palette) = island(seed);
            let world = sim.world();
            let terrain = world.campaign().unwrap().terrain();
            let mut climate = Climate::of(world);
            climate.season = Season::Summer;
            let roads = Roads::of(terrain, &climate);
            let summer = pieces(terrain, &climate, &roads);
            assert_eq!(
                summer,
                pieces(terrain, &climate, &roads),
                "the wild is the same every time"
            );
            for (model, count) in tally(&summer) {
                *seen.entry(model).or_insert(0) += count;
            }
            for piece in &summer {
                assert!(
                    find(piece.model).is_some(),
                    "{} is not in the kit",
                    piece.model
                );
                assert!(piece.at.iter().all(|v| v.is_finite()) && piece.yaw.is_finite());
                let index = relief::tile_at(terrain, piece.at[0], piece.at[2]);
                let Some(index) = index else {
                    panic!("{} is off the map", piece.model);
                };
                let tile = &terrain.tiles[index];
                match piece.model {
                    "wild_sea_rock" => assert!(is_sea(terrain, index)),
                    "wild_lilies" => assert_eq!(tile.freshwater, Freshwater::Lake),
                    "wild_stones" | "nature_boulders" => {
                        assert_eq!(tile.freshwater, Freshwater::River)
                    }
                    // It is laid over the water itself.
                    "wild_bridge" => {
                        assert!(crate::ground::water(terrain, piece.at[0], piece.at[2]) > 0.5)
                    }
                    "wild_waterfall" => assert!(is_water(terrain, index)),
                    "wild_heron" => assert!(tile.freshwater == Freshwater::Lake || tile.biome == 7),
                    "wild_crag" => assert_eq!(tile.biome, 1),
                    "wild_ice" => assert_eq!(tile.biome, 2),
                    "wild_bones" => assert_eq!(tile.biome, 4),
                    "wild_butterflies" => assert!(matches!(tile.biome, 5 | 9)),
                    "wild_log" => assert!(matches!(tile.biome, 6 | 8)),
                    _ => assert!(!is_water(terrain, index), "{} in the water", piece.model),
                }
                if !matches!(piece.model, "wild_waterfall") {
                    // It stands on its tile's own surface.
                    assert!((piece.at[1] - relief::height(terrain, index)).abs() < 1e-4);
                }
            }
            let mut whole = 0;
            // A fall has a ledge for each terrace it drops, spaced along the river's run from
            // the upper tile to the lower, each set on the ground under it. (The land slopes
            // now: the ledges used to be sheets stacked on the tile's edge.)
            for index in 0..terrain.tiles.len() {
                let Some((next, drops)) = fall(terrain, index) else {
                    continue;
                };
                let (top, low) = (
                    relief::height(terrain, index),
                    relief::height(terrain, next),
                );
                assert!(drops >= 1 && ((top - low) - drops as f32 * DROP).abs() < DROP * 0.51);
                let below = scenery::tile_point(terrain, next);
                let here = scenery::tile_point(terrain, index);
                let (dx, dz) = (below[0] - here[0], below[2] - here[2]);
                let sheets: Vec<&Piece> = summer
                    .iter()
                    .filter(|piece| {
                        let (px, pz) = (piece.at[0] - here[0], piece.at[2] - here[2]);
                        let along = (px * dx + pz * dz) / (dx * dx + dz * dz);
                        piece.model == "wild_waterfall"
                            && (px * dz - pz * dx).abs() < 1e-4
                            && along > 0.0
                            && along < 1.0
                    })
                    .collect();
                // No more ledges than terraces, and each one in water that is really drawn.
                assert!(sheets.len() <= drops as usize);
                whole += usize::from(sheets.len() == drops as usize);
                for sheet in &sheets {
                    let ground = relief::ground_at(terrain, sheet.at[0], sheet.at[2]);
                    assert!((sheet.at[1] - ground).abs() < 1e-4);
                    assert!(crate::ground::water(terrain, sheet.at[0], sheet.at[2]) > 0.5);
                }
            }
            assert!(whole > 0, "some river comes down all its ledges");
            // A bridge wherever a road crosses water, and nowhere else: one that no road comes to
            // led nowhere. (Each town used to have one on the river nearest its hall.)
            assert_eq!(
                tally(&summer).get("wild_bridge").copied().unwrap_or(0),
                roads.spans.len()
            );
            // Nothing lies in the road.
            for piece in summer.iter().filter(|piece| piece.model == "wild_log") {
                assert!(roads.is_clear(terrain, piece.at[0], piece.at[2]));
            }
            // Winter empties the water and the meadows of what lives there.
            climate.season = Season::Winter;
            let winter = tally(&pieces(terrain, &climate, &roads));
            for model in ["wild_heron", "wild_lilies", "wild_butterflies"] {
                assert_eq!(winter.get(model), None, "{model} in winter");
            }
            assert_eq!(winter.get("wild_crag"), tally(&summer).get("wild_crag"));
            // An empty island keeps its wild, less what its towns put there.
            let mut empty = climate;
            empty.settled = [false; strata_sim::demo_world::MAX_TOWNS];
            let alone = tally(&pieces(terrain, &empty, &Roads::of(terrain, &empty)));
            assert_eq!(alone.get("wild_bridge"), None);
            assert_eq!(alone.get("wild_nets"), None);
            // It draws, moves and closes its loop.
            let still = dressing::mesh(&palette, &summer, None);
            assert!(!still.positions.is_empty());
            assert!(still.positions.iter().flatten().all(|v| v.is_finite()));
            assert_eq!(
                dressing::mesh(&palette, &summer, Some(0)),
                dressing::mesh(&palette, &summer, Some(motion::STEPS))
            );
        }
        // Across three islands the common things of the wild all appear.
        for model in ["wild_sea_rock", "wild_driftwood", "wild_log", "wild_crag"] {
            assert!(
                seen.get(model).copied().unwrap_or(0) > 0,
                "no {model} on any island"
            );
        }
        println!("the wild of three islands: {seen:?}");
    }

    #[test]
    fn a_model_faces_where_it_is_turned() {
        // Turned to face a point, a model's front (+z) points at it.
        for to in [
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [-1.0, 0.0, 0.5],
            [0.3, 0.0, -2.0],
        ] {
            let yaw = facing([0.0; 3], to);
            let front = [-yaw.sin(), yaw.cos()];
            let length = (to[0] * to[0] + to[2] * to[2]).sqrt();
            assert!((front[0] - to[0] / length).abs() < 1e-5);
            assert!((front[1] - to[2] / length).abs() < 1e-5);
        }
    }
}
