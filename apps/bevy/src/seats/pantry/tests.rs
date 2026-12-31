use std::collections::BTreeSet;

use strata_sim::campaign::{BreadWay, WorkshopKind};
use strata_sim::demo_world::World as Island;

use super::super::furniture::{Thing, RISING};
use super::super::set::{self, What};
use super::super::tests::{all_drawn, all_in_sight, island};
use super::super::{life, rule};
use super::*;
use crate::kit::motion;
use crate::palette::Palette;
use crate::seasons::Season;

/// The island as it grows: before any oven, with some, and with workshops.
fn moments() -> Vec<Island> {
    let years = [2, 14, 32, 60];
    years.map(|year| island(336 * year + 40)).into()
}

/// Everyone alive, a few at a time.
fn some(world: &Island) -> impl Iterator<Item = Seen<'_>> {
    let ids = (0..world.people().len()).step_by(11);
    ids.filter_map(|id| Seen::of(world, id))
        .filter(|seen| seen.life.death.is_none())
}

fn has(set: &Set, thing: Thing) -> bool {
    let is = |what: &What| matches!(what, What::Thing(other, _) if *other == thing);
    set.props.iter().any(|prop| is(&prop.what))
}

#[test]
fn a_home_is_seen_with_the_oven_it_has() {
    let palette = Palette::load().unwrap();
    let mut ways = BTreeSet::new();
    for world in moments() {
        for seen in some(&world) {
            let campaign = seen.campaign;
            let home = seen.life.household;
            let way = campaign.bread_way(home);
            ways.insert(way);
            let set = bread(&seen);
            let what = format!("{way:?} of {}", seen.id);
            all_in_sight(&set, &what);
            if ways.len() < 6 {
                all_drawn(&set, &what, &palette);
            }
            let bakes = matches!(way, BreadWay::OwnOven | BreadWay::LentOven);
            if bakes {
                assert!(has(&set, Thing::Oven(true)), "{what}");
            }
            if way == BreadWay::Boiled {
                assert!(has(&set, Thing::Gruel(seen.food())), "{what}");
                assert!(!has(&set, Thing::Oven(true)) && !has(&set, Thing::Oven(false)));
            }
            // At home the oven is there on the other days too, and cold.
            let own = campaign.bakes_in(home) == Some(home);
            let at_home = life::set(&seen, life::Scene::Home);
            assert_eq!(has(&at_home, Thing::Oven(false)), own, "{what}");
            assert!(!bread_caption(&seen).is_empty());
        }
    }
    assert!(ways.len() >= 4, "only {ways:?} in sixty years");
}

#[test]
fn a_workshop_is_seen_as_it_is() {
    let palette = Palette::load().unwrap();
    let mut states = BTreeSet::new();
    let mut world = island(336 * 20);
    for month in 0..12 * 45 {
        world.advance();
        for town in 0..world.town_count() {
            let Some(id) = world.residents(town).next() else {
                continue;
            };
            let seen = Seen::of(&world, id).unwrap();
            for kind in WorkshopKind::ALL {
                let now = state(&seen, kind);
                let named = match now {
                    State::Open => 0,
                    State::Burnt => 1,
                    State::Empty => 2,
                    State::Rising(_) => 3,
                    State::Missing => 4,
                };
                // Now and then, and whenever it is something not seen before.
                if !states.insert((named, kind)) && month % 60 != 0 {
                    continue;
                }
                let set = shop(&seen, kind, None, None);
                let what = format!("{kind:?} {now:?}");
                all_in_sight(&set, &what);
                all_drawn(&set, &what, &palette);
                assert!(!shop_caption(&seen, kind).is_empty());
                assert_eq!(now == State::Open, seen.campaign.shop_works(town, kind));
                let here: Vec<usize> = set.actors.iter().map(|actor| actor.id).collect();
                let staff = workers(&seen, kind, None);
                if now == State::Open {
                    assert!(staff.iter().take(3).all(|id| here.contains(id)), "{what}");
                }
                if matches!(now, State::Empty | State::Missing) {
                    assert!(here.is_empty(), "{what} has somebody in it");
                }
                if let State::Rising(raising) = &now {
                    assert!(part(raising) < PARTS);
                }
            }
        }
    }
    for named in [0, 3, 4] {
        assert!(states.iter().any(|&(one, _)| one == named), "{states:?}");
    }
}

#[test]
fn whoever_works_in_a_shop_is_at_its_main_task() {
    let mut found = false;
    for world in moments() {
        for town in 0..world.town_count() {
            for shop in world.campaign().unwrap().workshops(town) {
                for &id in &shop.workers {
                    let seen = Seen::of(&world, id).unwrap();
                    if state(&seen, shop.kind) != State::Open || seen.town() != town {
                        continue;
                    }
                    let scene = life::Scene::of_shop(shop.kind);
                    // In bed with what goes about the town as well: then the reel leaves the shop out.
                    let ill = seen.life.condition.is_some() || seen.ill(id).is_some();
                    assert!(ill || life::reel(&seen).contains(&scene));
                    let set = life::set(&seen, scene);
                    assert_eq!(set.actors[0].id, id);
                    found = true;
                }
            }
        }
    }
    assert!(found, "nobody works in a shop in sixty years");
}

#[test]
fn the_ways_to_bread_add_up_to_the_town() {
    for world in moments() {
        for town in 0..world.town_count() {
            let Some(reign) = rule::Reign::of(&world, town) else {
                continue;
            };
            if reign.living.is_empty() {
                continue;
            }
            let set = rule::set(&reign, rule::Scene::Bread);
            let what = format!("the bread of {town}");
            all_in_sight(&set, &what);
            let ways = reign.campaign.bread_ways(town);
            let all = [
                ways.boiled,
                ways.own_oven,
                ways.lent_oven,
                ways.neighbour,
                ways.town_oven,
            ];
            let used = all.iter().filter(|&&homes| homes > 0).count();
            assert_eq!(set.names.len(), used, "{what}");
            // Whoever stands at a place gets their bread that way.
            assert!(set.actors.len() >= used, "{what}");
        }
    }
}

#[test]
fn everything_of_the_bakehouse_is_drawn_in_every_era() {
    let palette = Palette::load().unwrap();
    let mut things = vec![Thing::Trough, Thing::Casks(CELLAR), Thing::Gruel(0)];
    things.extend([Thing::Gruel(3), Thing::Rack(0), Thing::Rack(RACK)]);
    things.extend((0..RISING).map(Thing::OvenRising));
    for on in [false, true] {
        things.extend([Thing::Oven(on), Thing::HandMill(on), Thing::Millstones(on)]);
        things.extend([Thing::Boiler(on), Thing::Tub(on)]);
    }
    for look in 0..7 {
        for thing in &things {
            let what = What::Thing(*thing, look);
            assert!(set::missing(&what, Season::Summer, &palette).is_empty());
            let at = |step| set::shape(&what, Season::Summer, step, &palette).positions;
            let still = at(None);
            assert!(!still.is_empty() && still.iter().flatten().all(|v| v.is_finite()));
            assert!(still.iter().all(|p| p[1] > -0.004), "{what:?} sinks");
            if thing.moves() {
                let first = at(Some(0));
                let still = (1..motion::STEPS).all(|step| at(Some(step)) == first);
                assert!(!still, "{what:?} stands still");
            }
        }
    }
}
