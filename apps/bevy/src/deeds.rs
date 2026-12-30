//! Whose everything is, on the island itself: a click on a house or on a town's land opens its page,
//! and N colors the land by owner. The colors are paint on the ground there is (`chunks`), never
//! new shapes. Only with the property rules.
use std::sync::Arc;

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use strata_panels::holding::Deed;
use strata_panels::{Kind, View};
use strata_sim::campaign::{Campaign, HoldingKind, Owner};
use strata_sim::demo_world::World;

use crate::chunks::Island;
use crate::game::TourRoot;
use crate::look::Aim;
use crate::palette::Swatch;
use crate::panels::{Panels, Paper, Press};
use crate::scenery::{self, HOUSES_PER_TILE};
use crate::sim::Sim;
use crate::{plan, Shown};

/// How the land is colored.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MapBy {
    #[default]
    Nothing,
    Owner,
}

impl MapBy {
    /// What the legend says of it: which color is whose.
    pub fn legend(self) -> &'static str {
        match self {
            Self::Nothing => "",
            Self::Owner => {
                "N dueños: oro, tuyo · azul, del pueblo · verde, de todos · rojo, de otros"
            }
        }
    }
}

/// Whose a piece of ground is, for the eyes of the followed household.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Whose {
    Common,
    Town,
    Others,
    Yours,
}

impl Whose {
    fn hue(self) -> [u8; 3] {
        match self {
            Self::Yours => [240, 188, 48],
            Self::Town => [70, 112, 190],
            Self::Common => [96, 160, 84],
            Self::Others => [186, 84, 62],
        }
    }

    /// A color of the ground with its owner's over it: its lights and darks still show.
    pub fn over(self, ground: Swatch) -> Swatch {
        let hue = self.hue();
        Swatch(std::array::from_fn(|n| {
            ((u16::from(ground.0[n]) * 2 + u16::from(hue[n]) * 3) / 5) as u8
        }))
    }
}

/// Whose each tile is; empty without the property rules. A tile has several plots: one of the
/// followed household's shows before any other, and a private one before the town's.
pub fn owners(world: &World) -> Vec<Option<Whose>> {
    let Some(campaign) = world.campaign().filter(|c| c.holdings_enabled()) else {
        return Vec::new();
    };
    let mut out = vec![None; campaign.terrain().tiles.len()];
    let followed = campaign.followed();
    let fields = campaign.holdings().iter().enumerate();
    for (id, field) in fields.filter(|(_, h)| h.kind == HoldingKind::Field && !h.gone) {
        let whose = match field.parts[0].owner {
            _ if followed.is_some_and(|me| campaign.household_part(me, id) > 0) => Whose::Yours,
            Owner::Person(_) => Whose::Others,
            Owner::Town(_) => Whose::Town,
            Owner::Common => Whose::Common,
        };
        out[field.tile] = out[field.tile].max(Some(whose));
    }
    out
}

/// N goes to the next way of coloring the land.
pub fn map_key(keys: Res<ButtonInput<KeyCode>>, sim: Res<Sim>, mut map: ResMut<MapBy>) {
    let owned = |c: &Campaign| c.holdings_enabled();
    if keys.just_pressed(KeyCode::KeyN) && sim.world().campaign().is_some_and(owned) {
        *map = match *map {
            MapBy::Nothing => MapBy::Owner,
            MapBy::Owner => MapBy::Nothing,
        };
    }
}

/// Has the land painted by owner while the map asks for it, and as it was when it does not. A new
/// island comes out unpainted, so it is asked again by itself.
pub fn color_land(
    sim: Res<Sim>,
    map: Res<MapBy>,
    shown: Res<Shown>,
    mut island: ResMut<Island>,
    mut read: Local<Option<(u32, u32, Option<usize>)>>,
) {
    let followed = sim.world().campaign().and_then(Campaign::followed);
    let now = match *map {
        MapBy::Nothing => None,
        MapBy::Owner => Some((sim.generation(), sim.calendar().day_index, followed)),
    };
    if *read == now {
        return;
    }
    *read = now;
    let owners = now.map_or_else(Vec::new, |_| owners(sim.world()));
    if island.owners()[..] != owners[..] {
        island.color(Arc::from(owners), shown.climate);
    }
}

/// How near a ray has to pass by the middle of a house to be on it.
const HOUSE: f32 = 0.17;
/// How high the middle of a house is over its floor.
const MIDDLE: f32 = 0.12;

/// The house a ray meets first, if any: of those its drawing stands for, one of the followed
/// household's or else the one seen.
fn house_under(world: &World, shown: &Shown, ray: Ray3d) -> Option<(f32, usize)> {
    let campaign = world.campaign()?;
    let terrain = campaign.terrain();
    let mut best: Option<(f32, usize)> = None;
    let mut look = |town: usize, place: u8, spots: &[(usize, usize)]| {
        let houses: Vec<Option<u32>> = (campaign.dwellings(town).iter())
            .filter(|house| house.place == place)
            .map(|house| house.holding)
            .collect();
        for (n, &(tile, slot)) in spots.iter().enumerate() {
            let (at, _) = scenery::house_spot(terrain, tile, slot);
            let middle = Vec3::new(at[0], at[1] + MIDDLE, at[2]);
            let along = (middle - ray.origin).dot(*ray.direction);
            let off = (ray.origin + *ray.direction * along).distance(middle);
            if along <= 0.0 || off > HOUSE || best.is_some_and(|(nearest, _)| nearest <= along) {
                continue;
            }
            let last = |n: usize| (n * houses.len()).div_ceil(spots.len());
            let these = houses[last(n)..last(n + 1)].iter().rev();
            let these: Vec<usize> = these.flatten().map(|&id| id as usize).collect();
            let mine = |&&id: &&usize| {
                let mut me = campaign.followed().into_iter();
                me.any(|me| campaign.household_part(me, id) > 0)
            };
            if let Some(&id) = these.iter().find(mine).or(these.first()) {
                best = Some((along, id));
            }
        }
    };
    let mut nth = vec![0u8; world.town_count()];
    for town in 0..world.town_count() {
        let tiles = scenery::building_tiles(terrain, &shown.climate, town);
        let spots = tiles
            .iter()
            .flat_map(|&tile| (0..HOUSES_PER_TILE).map(move |slot| (tile, slot)))
            .take(shown.houses.standing[town]);
        look(town, 0, &spots.collect::<Vec<_>>());
    }
    for aldea in shown.houses.hamlets.iter().flatten() {
        nth[aldea.town] += 1;
        let spots: Vec<_> = (0..aldea.shown).map(|slot| (aldea.tile, slot)).collect();
        look(aldea.town, nth[aldea.town], &spots);
    }
    best
}

/// What a click on the island opens: the house there, or the plots of the ground.
pub fn deed_under(world: &World, shown: &Shown, ray: Ray3d) -> Option<Deed> {
    let campaign = world.campaign().filter(|c| c.holdings_enabled())?;
    if let Some((_, house)) = house_under(world, shown, ray) {
        return Some(Deed::One(house));
    }
    let tile = plan::ground_hit(campaign.terrain(), ray)?;
    match campaign.plots_at(tile)[..] {
        [] => None,
        [plot] => Some(Deed::One(plot)),
        _ => Some(Deed::Ground(tile)),
    }
}

/// The ground a page of property is about.
pub fn tile_of(world: &World, deed: Deed) -> Option<usize> {
    match deed {
        Deed::Estate => None,
        Deed::Ground(tile) => Some(tile),
        Deed::One(id) | Deed::Sell(id) => {
            let thing = world.campaign()?.holdings().get(id)?;
            // Every house of a town is written down on the town's own tile.
            (thing.kind == HoldingKind::Field).then_some(thing.tile)
        }
    }
}

/// How far the pointer may move between press and release for it to be a click and not a turn of
/// the camera, in pixels.
const STILL: f32 = 5.0;

/// A press on the island that may turn out to be a click.
#[derive(Default)]
pub struct Click {
    /// Where it began and where it was last seen: a finger is nowhere once it is lifted.
    pressed: Option<(Vec2, Vec2)>,
}

impl Click {
    /// One frame of the pointer, `at` where it is over the island. Returns where a click ended.
    pub(crate) fn follow(
        &mut self,
        buttons: &ButtonInput<MouseButton>,
        fingers: usize,
        at: Option<Vec2>,
    ) -> Option<Vec2> {
        if buttons.just_pressed(MouseButton::Left) {
            self.pressed = at.map(|at| (at, at));
        }
        // Two fingers move the island: whatever the first one began is no click.
        if fingers > 1 {
            self.pressed = None;
        }
        if let (Some((_, last)), Some(at)) = (&mut self.pressed, at) {
            *last = at;
        }
        if !buttons.just_released(MouseButton::Left) {
            return None;
        }
        let (from, to) = self.pressed.take()?;
        (from.distance(to) <= STILL).then_some(to)
    }
}

/// A click on the island, with nothing over it but this panel, opens what is there.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn open_deed(
    buttons: Res<ButtonInput<MouseButton>>,
    aim: Aim,
    touches: Option<Res<Touches>>,
    papers: Query<
        (&ComputedNode, &UiGlobalTransform),
        Or<(With<Paper>, With<Press>, With<TourRoot>)>,
    >,
    sim: Res<Sim>,
    shown: Res<Shown>,
    mut panels: ResMut<Panels>,
    mut click: Local<Click>,
) {
    let covered = |at: &Vec2| {
        let mut nodes = papers.iter();
        nodes.any(|(node, transform)| node.contains_point(*transform, *at))
    };
    let mut at = aim.on_paper();
    if buttons.just_pressed(MouseButton::Left) {
        at = at.filter(|at| !covered(at));
    }
    let fingers = touches.map_or(0, |touches| touches.iter().count());
    let Some(to) = click.follow(&buttons, fingers, at) else {
        return;
    };
    let other = |view: &View| view.kind != Kind::Holding;
    if panels.view.as_ref().is_some_and(other) {
        return;
    }
    let Some(deed) = aim
        .ray_through(to)
        .and_then(|ray| deed_under(sim.world(), &shown, ray))
    else {
        return;
    };
    let mut view = View::new(Kind::Holding, 0);
    view.deed = deed;
    panels.view = Some(view);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::Houses;
    use crate::seasons::Climate;
    use crate::sim::Extras;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn island(property: bool) -> (Sim, Shown) {
        let mut sim = Sim::with(3, Extras::default());
        if !property {
            // As a save of before the rules.
            let rules = CampaignOptions {
                holdings: false,
                ..CampaignOptions::GAME
            };
            *sim.world_mut() = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, rules);
        }
        let shown = Shown {
            climate: Climate::of(sim.world()),
            houses: Houses::of(sim.world()),
        };
        (sim, shown)
    }

    fn down_on(at: [f32; 3]) -> Ray3d {
        Ray3d::new(Vec3::new(at[0], 40.0, at[2]), Dir3::NEG_Y)
    }

    #[test]
    fn a_click_on_a_house_opens_it_and_one_on_the_land_opens_its_plots() {
        let (mut sim, shown) = island(true);
        let campaign = sim.world().campaign().unwrap();
        let terrain = campaign.terrain().clone();
        let first = scenery::building_tiles(&terrain, &shown.climate, 0)[0];
        let ray = down_on(scenery::house_spot(&terrain, first, 0).0);
        let Some(Deed::One(house)) = deed_under(sim.world(), &shown, ray) else {
            panic!("a house stands there");
        };
        let thing = &campaign.holdings()[house];
        assert_eq!((thing.kind, thing.town), (HoldingKind::House, 0));
        // Of the neighbours a drawing stands for, the followed household's own is opened.
        let Owner::Person(owner) = thing.parts[0].owner else {
            panic!("a founder's house");
        };
        sim.world_mut().follow(owner).unwrap();
        let again = deed_under(sim.world(), &shown, ray);
        assert_eq!(again, Some(Deed::One(house)));
        let campaign = sim.world().campaign().unwrap();
        let all = campaign.holdings().iter();
        let far = all.filter(|h| h.kind == HoldingKind::Field && h.town == 0);
        let tile = far.map(|h| h.tile).next_back().unwrap();
        let ray = down_on(scenery::tile_point(&terrain, tile));
        assert_eq!(
            deed_under(sim.world(), &shown, ray),
            Some(Deed::Ground(tile))
        );
        let sea = (0..terrain.tiles.len()).find(|&t| terrain.tiles[t].is_sea());
        let ray = down_on(scenery::tile_point(&terrain, sea.unwrap()));
        assert_eq!(deed_under(sim.world(), &shown, ray), None);
    }

    /// Where clicks ended, with fingers on the glass.
    #[derive(Resource, Default)]
    struct Clicked(Vec<Vec2>);

    #[test]
    fn a_tap_is_a_click_and_a_pinch_or_a_drag_is_not() {
        use bevy::input::touch::{TouchInput, TouchPhase};
        use bevy::window::PrimaryWindow;
        let mut app = App::new();
        app.add_plugins((bevy::input::InputPlugin, crate::touch::Pointing))
            .init_resource::<Clicked>()
            .add_systems(
                Update,
                |buttons: Res<ButtonInput<MouseButton>>,
                 touches: Res<Touches>,
                 windows: Query<&Window>,
                 mut click: Local<Click>,
                 mut clicked: ResMut<Clicked>| {
                    let at = windows.single().unwrap().physical_cursor_position();
                    let end = click.follow(&buttons, touches.iter().count(), at);
                    clicked.0.extend(end);
                },
            );
        app.world_mut().spawn((Window::default(), PrimaryWindow));
        let mut send = |id, phase, x: f32| {
            app.world_mut().write_message(TouchInput {
                phase,
                position: Vec2::new(x, 200.0),
                window: Entity::PLACEHOLDER,
                force: None,
                id,
            });
            app.update();
            app.world().resource::<Clicked>().0.len()
        };
        send(1, TouchPhase::Started, 300.0);
        assert_eq!(send(1, TouchPhase::Ended, 300.0), 1, "a tap");
        send(2, TouchPhase::Started, 300.0);
        send(3, TouchPhase::Started, 400.0);
        send(3, TouchPhase::Ended, 400.0);
        assert_eq!(send(2, TouchPhase::Ended, 300.0), 1, "two fingers");
        send(4, TouchPhase::Started, 300.0);
        send(4, TouchPhase::Moved, 360.0);
        assert_eq!(send(4, TouchPhase::Ended, 360.0), 1, "a drag");
    }

    #[test]
    fn the_map_tells_yours_from_the_rest() {
        let (mut sim, _) = island(true);
        let campaign = sim.world().campaign().unwrap();
        let all = campaign.holdings().iter();
        let (tile, owner) = all
            .filter(|h| h.kind == HoldingKind::Field)
            .find_map(|h| match h.parts[0].owner {
                Owner::Person(owner) => Some((h.tile, owner)),
                _ => None,
            })
            .unwrap();
        let before = owners(sim.world());
        assert_eq!(before[tile], Some(Whose::Others));
        assert!(before.contains(&Some(Whose::Common)) && before.contains(&None));
        sim.world_mut().follow(owner).unwrap();
        assert_eq!(owners(sim.world())[tile], Some(Whose::Yours));
    }

    #[test]
    fn without_the_rules_nothing_opens_and_nothing_is_colored() {
        let (sim, shown) = island(false);
        let terrain = sim.world().campaign().unwrap().terrain();
        let first = scenery::building_tiles(terrain, &shown.climate, 0)[0];
        let ray = down_on(scenery::house_spot(terrain, first, 0).0);
        assert_eq!(deed_under(sim.world(), &shown, ray), None);
        assert!(owners(sim.world()).is_empty());
    }
}
