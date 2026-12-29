//! The crises of a town, shown on the island with models of the kit. The view reads what the
//! simulation already knows of each town (an urgent fire or eruption warning, a flood that is
//! certain, a quarantine, a rebellion, a war) and stands the matching model at the edge of the
//! town, on the building ground its houses have not taken. Nothing here writes to the world
//! (rule 9), and nothing is shown that the simulation does not say (ART_BIBLE: every visible
//! state comes from real simulation state).
use bevy::prelude::*;
use strata_sim::demo_world::{World, MAX_TOWNS};
use strata_sim::terrain::Terrain;

use crate::dressing::troupe::{Form, Pose, Stage, Stand, Troupe};
use crate::dressing::{Coat, Moment};
use crate::kit::ailments::Ailment;
use crate::kit::{self, motion, stages};
use crate::look::ToonMaterial;
use crate::palette::Palette;
use crate::relief::ReliefMesh;
use crate::scenery::{self, Houses, Point, HOUSES_PER_TILE};
use crate::seasons::Climate;
use crate::sim::Sim;

/// What a town shows of its troubles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Signs {
    /// Smoke on the edge of town: a wildfire or an eruption is certain and close.
    pub smoke: bool,
    /// The water is coming: a flood warning has become urgent.
    pub flood: bool,
    /// An outbreak has begun and the town keeps its sick apart: of what.
    pub quarantine: Option<Ailment>,
    /// A rebellion holds the streets.
    pub barricade: bool,
    /// The town is at war with another: its levy camps outside.
    pub camp: bool,
}

impl Signs {
    pub const EVERY: Signs = Signs {
        smoke: true,
        flood: true,
        quarantine: Some(Ailment::Plague),
        barricade: true,
        camp: true,
    };

    /// The kit models that show these signs, in a fixed order.
    pub fn models(self) -> Vec<&'static str> {
        let tent = self.quarantine.map_or("", Ailment::quarantine);
        [
            (self.smoke, "disaster_smoke"),
            (self.flood, "disaster_flood_house"),
            (self.quarantine.is_some(), tent),
            (self.barricade, "disaster_barricade"),
            (self.camp, "disaster_war_camp"),
        ]
        .into_iter()
        .filter_map(|(on, id)| on.then_some(id))
        .collect()
    }
}

/// The signs of every town.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Crises(pub [Signs; MAX_TOWNS]);

impl Crises {
    pub fn of(world: &World) -> Self {
        let mut crises = Self::default();
        let Some(campaign) = world.campaign() else {
            return crises;
        };
        for (town, signs) in crises.0.iter_mut().enumerate() {
            if world
                .towns()
                .get(town)
                .is_none_or(|state| state.population == 0)
            {
                continue;
            }
            let fire = campaign.fire_watch(town).is_some_and(|watch| watch.urgent);
            let eruption = campaign
                .volcano_watch(town)
                .is_some_and(|watch| watch.urgent);
            *signs = Signs {
                smoke: fire || eruption,
                flood: campaign.flood_watch(town).is_some_and(|watch| watch.urgent),
                quarantine: campaign
                    .epidemic_watch(town)
                    .filter(|watch| watch.started && watch.quarantine)
                    .map(|_| Ailment::of_town(campaign, town)),
                barricade: campaign.rebellion(town).is_some(),
                camp: campaign
                    .wars()
                    .iter()
                    .any(|war| war.attacker == town || war.defender == town),
            };
        }
        crises
    }

    /// The same signs in every town: for previews of the models in place, never for play.
    pub fn everywhere(signs: Signs) -> Self {
        Self([signs; MAX_TOWNS])
    }

    pub fn any(&self) -> bool {
        self.0.iter().any(|signs| *signs != Signs::default())
    }
}

/// Where the signs of a town stand: the house spots its houses and ruins have not taken, nearest
/// the centre first, and a ring around the hall if the town has no free ground left.
pub fn spots(
    terrain: &Terrain,
    climate: &Climate,
    houses: &Houses,
    town: usize,
    count: usize,
) -> Vec<(Point, f32)> {
    let taken = houses.standing[town] + houses.ruined[town];
    let mut free: Vec<(Point, f32)> = scenery::building_tiles(terrain, climate, town)
        .into_iter()
        .flat_map(|index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)))
        .skip(taken)
        .take(count)
        .map(|(index, slot)| scenery::house_spot(terrain, index, slot))
        .collect();
    let site = scenery::tile_point(terrain, terrain.towns[town].tile);
    while free.len() < count {
        let angle = free.len() as f32 * 1.3 + 0.4;
        free.push((
            [
                site[0] + 0.4 * angle.cos(),
                site[1],
                site[2] + 0.4 * angle.sin(),
            ],
            angle,
        ));
    }
    free
}

/// Where a town's barricade stands, if these are its signs.
pub fn barricade(
    terrain: &Terrain,
    climate: &Climate,
    houses: &Houses,
    signs: Signs,
    town: usize,
) -> Option<Point> {
    let ids = signs.models();
    let nth = ids.iter().position(|id| *id == "disaster_barricade")?;
    let places = spots(terrain, climate, houses, town, ids.len());
    Some(crate::ground::settle(terrain, places[nth].0))
}

/// Every sign of every town: which model, where on the land, and turned how.
pub fn signs(
    terrain: &Terrain,
    climate: &Climate,
    houses: &Houses,
    crises: &Crises,
) -> Vec<(&'static str, Point, f32)> {
    let mut out = Vec::new();
    for town in 0..MAX_TOWNS.min(terrain.towns.len()) {
        if !climate.settled[town] {
            continue;
        }
        let ids = crises.0[town].models();
        let places = spots(terrain, climate, houses, town, ids.len());
        for (id, (at, yaw)) in ids.into_iter().zip(places) {
            let model = kit::forms::in_look(id, houses.land[town]);
            out.push((model, crate::ground::settle(terrain, at), yaw));
        }
    }
    out
}

/// Every sign of every town as one mesh, at one drawing of the models' loops.
pub fn mesh(
    terrain: &Terrain,
    palette: &Palette,
    climate: &Climate,
    houses: &Houses,
    crises: &Crises,
    step: Option<u32>,
) -> ReliefMesh {
    let mut out = ReliefMesh::default();
    for (id, at, yaw) in signs(terrain, climate, houses, crises) {
        let Some(model) = kit::find(id) else {
            continue;
        };
        let part = match step {
            Some(step) => motion::build_at(model, palette, step),
            None => kit::build(model, palette).0,
        };
        kit::place(&mut out, &part, at, yaw);
    }
    out
}

/// Signs to show in every town whatever the simulation says: a capture's preview of the models
/// in place (`--crisis si`). Empty in play.
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct Preview(pub Option<Signs>);

/// Marks each of the signs.
#[derive(Component, Clone)]
pub struct CrisisSigns;

pub struct CrisisPlugin;

impl Plugin for CrisisPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Preview>()
            .add_systems(Update, show_signs);
    }
}

#[derive(Default)]
struct Kept {
    moment: Option<Moment>,
    /// What the signs on show were set down from.
    key: Option<(Crises, u32, Houses)>,
    troupe: Troupe,
}

fn show_signs(mut stage: Stage, sim: Res<Sim>, preview: Res<Preview>, mut kept: Local<Kept>) {
    let world = sim.world();
    let (Some(campaign), true) = (world.campaign(), stage.paints.is_some()) else {
        return;
    };
    let kept = &mut *kept;
    kept.troupe.work(&mut stage);
    let step = motion::step_at(stage.time.elapsed_secs());
    let moment = (sim.generation(), campaign.day(), step);
    if kept.moment.replace(moment) == Some(moment) {
        return;
    }
    let crises = match preview.0 {
        Some(signs) => Crises::everywhere(signs),
        None => Crises::of(world),
    };
    // A calm island has nothing to set down or to animate.
    if !crises.any() && kept.troupe.is_empty() {
        return;
    }
    let key = (crises, sim.generation(), Houses::of(world));
    if kept.key.as_ref() != Some(&key) {
        let climate = Climate::of(world);
        let stands = signs(campaign.terrain(), &climate, &key.2, &crises)
            .into_iter()
            .map(|(model, at, yaw)| Stand {
                form: Form {
                    model,
                    coat: Coat::Grown,
                    life: (stages::PARTS, 0),
                    moves: true,
                    // The kit draws a sign round the spot it marks, not round its own middle.
                    centred: false,
                },
                at,
                yaw,
                scale: 1.0,
                beat: 0,
            })
            .collect();
        kept.troupe.dye(&mut stage, climate.season, |palette| {
            let cool = palette.get("muted_blue").unwrap_or(palette.ink);
            ToonMaterial::new(Vec4::ONE, palette.ink, cool).without_snow()
        });
        kept.troupe.set(&mut stage, stands);
        kept.key = Some(key);
    }
    kept.troupe.draw(&mut stage, &CrisisSigns, |_, stand| Pose {
        step,
        at: stand.at,
        yaw: stand.yaw,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::bounds;
    use crate::sim::FOUNDERS;

    fn island() -> (Sim, Palette) {
        (Sim::new(42), Palette::load().unwrap())
    }

    #[test]
    fn a_calm_island_shows_no_signs() {
        let (sim, palette) = island();
        let world = sim.world();
        assert!(
            world
                .towns()
                .iter()
                .map(|town| town.population)
                .sum::<u32>()
                >= FOUNDERS
        );
        let crises = Crises::of(world);
        assert!(!crises.any(), "{crises:?}");
        let campaign = world.campaign().unwrap();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let mesh = mesh(
            campaign.terrain(),
            &palette,
            &climate,
            &houses,
            &crises,
            None,
        );
        assert!(mesh.positions.is_empty());
    }

    #[test]
    fn signs_name_models_that_exist() {
        assert!(Signs::default().models().is_empty());
        let ids = Signs::EVERY.models();
        assert_eq!(ids.len(), 5);
        for id in ids {
            assert!(kit::find(id).is_some(), "{id} is not in the kit");
        }
        let one = Signs {
            flood: true,
            ..default()
        };
        assert_eq!(one.models(), ["disaster_flood_house"]);
    }

    #[test]
    fn signs_stand_on_free_ground_near_their_town_and_move() {
        let (sim, palette) = island();
        let world = sim.world();
        let campaign = world.campaign().unwrap();
        let terrain = campaign.terrain();
        let (climate, houses) = (Climate::of(world), Houses::of(world));
        let settled: Vec<usize> = (0..MAX_TOWNS)
            .filter(|&town| climate.settled[town])
            .collect();
        assert!(!settled.is_empty());
        for &town in &settled {
            let places = spots(terrain, &climate, &houses, town, 5);
            assert_eq!(places.len(), 5);
            let site = scenery::tile_point(terrain, terrain.towns[town].tile);
            let taken = houses.standing[town] + houses.ruined[town];
            let homes: Vec<Point> = scenery::building_tiles(terrain, &climate, town)
                .into_iter()
                .flat_map(|index| (0..HOUSES_PER_TILE).map(move |slot| (index, slot)))
                .take(taken)
                .map(|(index, slot)| scenery::house_spot(terrain, index, slot).0)
                .collect();
            for (at, _) in &places {
                let away = ((at[0] - site[0]).powi(2) + (at[2] - site[2]).powi(2)).sqrt();
                assert!(away < 12.0, "town {town}: a sign {away} from its hall");
                // A sign never stands where a house does.
                assert!(homes.iter().all(|home| home != at));
            }
        }
        let crises = Crises::everywhere(Signs::EVERY);
        let rest = mesh(terrain, &palette, &climate, &houses, &crises, None);
        assert!(!rest.positions.is_empty());
        assert_eq!(
            rest,
            mesh(terrain, &palette, &climate, &houses, &crises, None)
        );
        assert!(rest.positions.iter().flatten().all(|v| v.is_finite()));
        let (low, _) = bounds(&rest);
        assert!(low[1] >= 0.0, "a sign under the sea: {}", low[1]);
        // Smoke, flags and flood water move between drawings.
        let later = mesh(terrain, &palette, &climate, &houses, &crises, Some(5));
        assert_ne!(rest, later);
        // One town's trouble does not show in another.
        let mut lone = Crises::default();
        lone.0[settled[0]].smoke = true;
        let single = mesh(terrain, &palette, &climate, &houses, &lone, None);
        let smoke = kit::build(kit::find("disaster_smoke").unwrap(), &palette).0;
        assert_eq!(single.positions.len(), smoke.positions.len());
    }

    #[test]
    fn placing_turns_and_moves_a_model_without_changing_it() {
        let palette = Palette::load().unwrap();
        let part = kit::build(kit::find("disaster_barricade").unwrap(), &palette).0;
        let mut out = ReliefMesh::default();
        kit::place(
            &mut out,
            &part,
            [3.0, 0.5, -2.0],
            std::f32::consts::FRAC_PI_2,
        );
        assert_eq!(out.positions.len(), part.positions.len());
        assert_eq!(out.indices, part.indices);
        for ((moved, normal), still) in out.positions.iter().zip(&out.normals).zip(&part.positions)
        {
            assert!((moved[1] - still[1] - 0.5).abs() < 1e-6);
            // A quarter turn sends x to z.
            assert!(
                (moved[0] - 3.0 + still[2]).abs() < 1e-5
                    && (moved[2] + 2.0 - still[0]).abs() < 1e-5
            );
            let length = normal.iter().map(|v| v * v).sum::<f32>().sqrt();
            assert!((length - 1.0).abs() < 1e-4);
        }
    }
}
