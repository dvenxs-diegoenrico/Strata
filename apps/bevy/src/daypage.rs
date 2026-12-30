//! A click on somebody living their day opens «El día» (`strata_panels::day`): the one nearest the
//! pointer's ray among those drawn by the hour. While the page is open it follows the clock and the
//! plan the island is drawn from. It only reads.
use std::sync::Arc;

use bevy::input::touch::Touches;
use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};
use strata_panels::{day, Kind, View};

use crate::deeds::Click;
use crate::game::TourRoot;
use crate::look::Aim;
use crate::panels::{Panels, Paper, Press};
use crate::people::{Errand, Folk, Plan};
use crate::scenery::Point;
use crate::sim::{Sim, SimClock};

/// How near a ray has to pass by the middle of somebody to be on them, and how high that is.
const NEAR: f32 = 0.045;
const MIDDLE: f32 = 0.04;
/// The page is read again every so many minutes of the day.
const STEP: u16 = 5;

/// Where a drawn person stands, near enough for a click.
pub fn standing(plan: &Plan) -> Point {
    match plan.errand {
        Errand::Stay { at, .. } | Errand::Goes { at, .. } => at,
        Errand::Rows { centre, .. } | Errand::Circle { centre, .. } => centre,
        _ => [f32::MAX; 3],
    }
}

/// Of those shown, who the ray passes nearest, if it passes near anyone.
pub fn picked(plans: impl Iterator<Item = Plan>, ray: Ray3d) -> Option<usize> {
    plans
        .filter_map(|plan| {
            let at = standing(&plan);
            let middle = Vec3::new(at[0], at[1] + MIDDLE, at[2]);
            let along = (middle - ray.origin).dot(*ray.direction);
            let off = (ray.origin + *ray.direction * along).distance(middle);
            (along > 0.0 && off <= NEAR).then_some((off, plan.id))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
        .map(|(_, id)| id)
}

/// Opens the day of whoever is clicked, before the click reaches the ground under them.
#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn open_day(
    buttons: Res<ButtonInput<MouseButton>>,
    aim: Aim,
    touches: Option<Res<Touches>>,
    papers: Query<
        (&ComputedNode, &UiGlobalTransform),
        Or<(With<Paper>, With<Press>, With<TourRoot>)>,
    >,
    sim: Res<Sim>,
    folk: Option<Res<Folk>>,
    clock: Res<SimClock>,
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
    let other = |view: &View| view.kind != Kind::Day;
    if panels.view.as_ref().is_some_and(other) {
        return;
    }
    let Some(folk) = folk else {
        return;
    };
    let minute = clock.hour * 60.0;
    let shown = folk.lived.values().flat_map(|lived| lived.plans(minute));
    let Some(id) = aim.ray_through(to).and_then(|ray| picked(shown, ray)) else {
        return;
    };
    let Some(person) = sim.world().try_person(id) else {
        return;
    };
    let mut view = View::new(Kind::Day, person.town);
    view.open = Some(id);
    panels.view = Some(view);
}

/// Keeps the open page at the hour and on the plan of the island.
pub fn follow_day(
    sim: Res<Sim>,
    folk: Option<Res<Folk>>,
    clock: Res<SimClock>,
    mut panels: ResMut<Panels>,
    mut kept: Local<Option<(usize, u32, Option<day::Plan>)>>,
) {
    let Some(view) = panels.view.as_ref().filter(|view| view.kind == Kind::Day) else {
        *kept = None;
        return;
    };
    let Some(person) = view.open.and_then(|id| sim.world().try_person(id)) else {
        return;
    };
    let town = person.town;
    let day = sim.world().campaign().map_or(0, |campaign| campaign.day());
    // One copy of a town's plan for each day of it.
    if kept.as_ref().map(|(at, on, _)| (*at, *on)) != Some((town, day)) {
        let plan = folk
            .as_ref()
            .and_then(|folk| folk.lived.get(&town))
            .map(|lived| day::Plan(Arc::new(lived.plan.clone())));
        *kept = Some((town, day, plan));
    }
    let plan = kept.as_ref().and_then(|(_, _, plan)| plan.clone());
    let minute = clock.minute() / STEP * STEP;
    if view.minute != minute || view.plan != plan {
        if let Some(view) = panels.view.as_mut() {
            view.minute = minute;
            view.plan = plan;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::people::{Act, Kit, Pose};
    use crate::sim::Sim;

    fn stands(sim: &Sim, id: usize, x: f32) -> Plan {
        Plan {
            id,
            town: 0,
            kit: Kit::of(sim.world(), id),
            errand: Errand::Stay {
                at: [x, 0.0, 0.0],
                pose: Pose::Idle,
                facing: [0.0; 3],
            },
            act: Act::Plain,
        }
    }

    #[test]
    fn a_click_takes_whoever_is_under_it_and_nobody_from_far_off() {
        let sim = Sim::new(42);
        let two = [stands(&sim, 1, 0.0), stands(&sim, 2, 0.06)];
        let down = |x: f32| Ray3d::new(Vec3::new(x, 5.0, 0.0), Dir3::NEG_Y);
        assert_eq!(picked(two.into_iter(), down(0.005)), Some(1));
        assert_eq!(picked(two.into_iter(), down(0.055)), Some(2));
        assert_eq!(picked(two.into_iter(), down(0.5)), None);
    }
}
