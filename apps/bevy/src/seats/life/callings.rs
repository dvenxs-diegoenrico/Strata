//! At work on the land or at a post of the town: one scene for each ladder of `careers_land.json`
//! and `careers_offices.json`, and the things of each, which other scenes put down too.
use super::days::{inside, outside};
use super::props::{building, form, outdoors, thing, walls};
use super::seen::Seen;
use crate::kit::figures::Trade;
use crate::scenery::Point;
use crate::seats::furniture::{Thing, TABLE};
use crate::seats::ground::Ground;
use crate::seats::room::Use;
use crate::seats::set::{Actor, Gesture, Prop, Set};

/// What a calling is worked with, at a place of its own out of doors: as wide as two people.
pub fn things(seen: &Seen, trade: Trade, at: Point) -> Vec<Prop> {
    let on = |x: f32, y: f32, z: f32| [at[0] + x, at[1] + y, at[2] + z];
    let kit = |id, x, z, yaw| Prop::kit(id, on(x, 0.0, z), yaw);
    let desk = |on_it: Vec<Prop>| {
        let mut out = vec![thing(seen, Thing::Desk, at, 0.0)];
        out.extend(on_it);
        out
    };
    let laid = |id, x, yaw| Prop::kit(id, on(x, TABLE, 0.0), yaw);
    match trade {
        Trade::None | Trade::Farm => vec![
            kit(form(seen, "prop_plough"), 0.0, 0.0, -0.5),
            kit("prop_sacks", 0.05, -0.03, 0.4).sized(0.8),
        ],
        Trade::Commerce => vec![kit(form(seen, "prop_stall"), 0.0, 0.0, 0.0).sized(0.85)],
        Trade::Craft => vec![thing(seen, Thing::Workbench, at, 0.0)],
        Trade::Faith => vec![
            thing(seen, Thing::Altar, at, 0.0),
            thing(seen, Thing::Candle, on(-0.035, 0.045, 0.0), 0.0),
            thing(seen, Thing::Candle, on(0.035, 0.045, 0.0), 0.0),
        ],
        Trade::Medicine => vec![
            thing(seen, Thing::Shelf(true), on(0.0, 0.0, -0.02), 0.0),
            kit("tool_mortar", 0.035, 0.02, 0.0),
        ],
        Trade::Herd => vec![
            kit("animal_sheep", -0.03, 0.0, 0.7),
            kit("animal_sheep", 0.045, -0.035, -0.9),
        ],
        Trade::Fish => vec![
            kit("wild_nets", 0.0, -0.02, 0.1).sized(0.7),
            kit("prop_baskets", 0.055, 0.02, 0.4).sized(0.8),
        ],
        Trade::Forest => vec![
            // The wood itself: at a house of the later eras its place is taken by a machine.
            kit("prop_logpile", 0.0, -0.02, 0.15).sized(0.85),
            kit("nature_stump", 0.06, 0.03, 0.0).sized(0.6),
        ],
        Trade::Mine => vec![
            kit("nature_boulders", -0.01, -0.02, 0.3).sized(0.5),
            kit("prop_crate", 0.06, 0.02, 0.4).sized(0.8),
        ],
        Trade::Clerk => desk(vec![
            laid("tool_ledger", -0.02, 0.2),
            laid("gear_scroll", 0.025, -0.3).sized(0.8),
        ]),
        Trade::Tax => {
            let mut out = desk(vec![laid("gear_purse", 0.02, 0.0)]);
            out.push(thing(seen, Thing::Chest(3), on(0.07, 0.0, 0.03), -0.4));
            out
        }
        Trade::Envoy => vec![
            kit(form(seen, "prop_signpost"), 0.0, -0.02, 0.1),
            kit("tool_banner", 0.045, 0.0, -0.2),
        ],
        Trade::Politics => vec![
            kit("prop_crate", 0.0, 0.0, 0.1).sized(0.9),
            kit("tool_banner", 0.05, -0.02, -0.2),
        ],
        Trade::Judge => desk(vec![laid("gear_gavel", 0.02, 0.5)]),
        Trade::Soldier => vec![
            kit(form(seen, "prop_barrel"), 0.0, -0.01, 0.0),
            kit(arm(seen.look), -0.03, 0.005, 0.2),
            kit(arm(seen.look), 0.035, 0.005, -0.2),
        ],
        Trade::Sailor => vec![
            kit(form(seen, "prop_barrel"), -0.025, -0.01, 0.0),
            kit("gear_rope", 0.03, 0.01, 0.4).sized(1.3),
        ],
        Trade::Guard => vec![kit(form(seen, "prop_lamp"), 0.0, 0.0, 0.0)],
        Trade::Mercenary => vec![thing(seen, Thing::Chest(2), at, 0.1)],
        Trade::Spy => vec![
            kit(form(seen, "prop_barrel"), -0.02, 0.0, 0.0),
            kit("prop_crate", 0.035, -0.01, 0.5).sized(0.85),
        ],
    }
}

/// What a soldier of this era leaves against a barrel.
fn arm(look: u8) -> &'static str {
    match look {
        0 | 1 => "tool_spear",
        2 => "gear_musket",
        3 | 4 => "gear_rifle",
        _ => "gear_prod",
    }
}

/// How a calling is seen at work beside its own things.
pub fn at_work(seen: &Seen, trade: Trade) -> Gesture {
    match trade {
        Trade::None | Trade::Craft => Gesture::Work,
        Trade::Faith | Trade::Politics => Gesture::Preach,
        Trade::Medicine | Trade::Clerk | Trade::Spy => Gesture::Read,
        Trade::Commerce | Trade::Tax | Trade::Envoy | Trade::Judge => Gesture::Talk,
        Trade::Herd | Trade::Soldier | Trade::Sailor | Trade::Guard | Trade::Mercenary => {
            Gesture::Idle
        }
        // By hand while the tool is swung, then behind a machine.
        Trade::Farm | Trade::Fish | Trade::Forest | Trade::Mine => {
            let swung = crate::kit::callings::dress(trade, seen.look).is_none_or(|d| !d.carries);
            if swung {
                Gesture::Work
            } else {
                Gesture::Idle
            }
        }
    }
}

/// Where a calling is, in words that follow a name.
pub fn does(trade: Trade) -> &'static str {
    match trade {
        Trade::None | Trade::Farm => "trabaja la tierra",
        Trade::Commerce => "atiende el puesto",
        Trade::Craft => "está con la faena",
        Trade::Faith => "habla a los fieles",
        Trade::Medicine => "cuida a los enfermos",
        Trade::Herd => "guarda el rebaño",
        Trade::Fish => "pesca en la orilla",
        Trade::Forest => "corta leña en el monte",
        Trade::Mine => "saca piedra de la veta",
        Trade::Clerk => "lleva los papeles del pueblo",
        Trade::Tax => "recauda para el pueblo",
        Trade::Envoy => "lleva la palabra del pueblo",
        Trade::Politics => "habla a la plaza",
        Trade::Judge => "escucha a las partes",
        Trade::Soldier => "forma con la milicia",
        Trade::Sailor => "prepara la barca",
        Trade::Guard => "hace la ronda",
        Trade::Mercenary => "espera quien pague",
        Trade::Spy => "escucha sin que se note",
    }
}

/// Those of the same calling first, then whoever else is about.
struct Crew(Vec<usize>, usize);

impl Crew {
    fn of(seen: &Seen, mates: usize) -> Self {
        let mut ids = seen.workmates(mates);
        let mates = ids.len();
        for id in seen.others(6 + mates, |age| age >= 16) {
            if !ids.contains(&id) && seen.ill(id).is_none() {
                ids.push(id);
            }
        }
        Self(ids, mates)
    }

    fn mate(&mut self) -> Option<usize> {
        (self.1 > 0).then(|| {
            self.1 -= 1;
            self.0.remove(0)
        })
    }

    /// Somebody of another trade.
    fn other(&mut self) -> Option<usize> {
        (self.0.len() > self.1).then(|| self.0.remove(self.1))
    }
}

/// Someone at work on the land or at a post. For any other trade, the field.
pub fn scene(seen: &Seen, trade: Trade) -> Set {
    if !trade.is_calling() || trade == Trade::Farm {
        return super::days::field(seen);
    }
    let mut crew = Crew::of(seen, 3);
    let gesture = at_work(seen, trade);
    let me = |at, yaw| seen.actor(seen.id, gesture, at, yaw);
    let mut actors: Vec<Actor> = Vec::new();
    let mates = |crew: &mut Crew, spots: &[(Point, f32)]| -> Vec<Actor> {
        spots
            .iter()
            .filter_map(|&(at, yaw)| Some(seen.actor(crew.mate()?, gesture, at, yaw)))
            .collect()
    };
    match trade {
        Trade::Herd => {
            let mut props = outdoors(seen, Ground::Meadow, true);
            for (x, z, yaw) in [
                (-0.15, 0.03, 0.6),
                (-0.07, -0.08, 1.9),
                (0.11, 0.045, -1.2),
                (0.17, -0.06, 2.6),
                (0.05, -0.15, 0.2),
            ] {
                props.push(Prop::kit("animal_sheep", [x, 0.0, z], yaw));
            }
            props.push(Prop::kit("animal_dog", [0.055, 0.0, 0.065], -0.6));
            for x in [-0.2, 0.0, 0.2] {
                let fence = form(seen, "prop_fence");
                props.push(Prop::kit(fence, [x, 0.0, -0.24], 0.0));
            }
            actors.push(me([0.0, 0.0, 0.02], 0.25));
            actors.extend(mates(&mut crew, &[([-0.19, 0.0, -0.06], 0.9)]));
            outside(props, actors, 0.42)
        }
        Trade::Fish | Trade::Sailor => {
            let mut props = outdoors(seen, Ground::Shore, true);
            props.push(thing(seen, Thing::Tide, [0.0, 0.0, 0.07], 0.0));
            if trade == Trade::Fish {
                props.push(Prop::kit("prop_dock", [-0.2, 0.0, 0.13], 0.0));
                props.push(Prop::kit("prop_rowboat", [0.12, 0.0, 0.16], 1.2));
                props.push(Prop::kit("wild_nets", [-0.16, 0.0, -0.09], 0.35));
                props.push(Prop::kit("prop_baskets", [-0.075, 0.0, -0.045], 0.5).sized(0.8));
            } else {
                let boat = form(seen, "prop_fishing_boat");
                props.push(Prop::kit(boat, [0.1, 0.0, 0.17], 1.25));
                props.extend(things(seen, trade, [-0.13, 0.0, -0.05]));
                props.push(Prop::kit(form(seen, "prop_crate"), [0.05, 0.0, -0.09], 0.3));
                props.push(Prop::kit("prop_sacks", [0.115, 0.0, -0.095], -0.2).sized(0.8));
            }
            actors.push(me([-0.02, 0.0, 0.03], 0.35));
            let spots = [([0.07, 0.0, -0.02], 0.5), ([-0.13, 0.0, 0.035], 0.1)];
            actors.extend(mates(&mut crew, &spots));
            outside(props, actors, 0.42)
        }
        Trade::Forest => {
            let mut props = outdoors(seen, Ground::Meadow, false);
            for (id, x, z, size) in [
                ("nature_oak", 0.12, -0.05, 0.8),
                ("nature_pine", -0.21, -0.17, 0.9),
                ("nature_pine", 0.27, -0.22, 1.0),
                ("nature_oak", -0.06, -0.3, 0.9),
                ("nature_stump", -0.12, 0.05, 0.8),
                ("nature_stump", 0.19, 0.06, 0.7),
            ] {
                props.push(Prop::kit(id, [x, 0.0, z], x * 9.0).sized(size));
            }
            props.push(Prop::kit("prop_logpile", [-0.14, 0.0, -0.06], 0.25));
            actors.push(me([0.055, 0.0, -0.015], 1.9));
            let spots = [([-0.075, 0.0, 0.03], -0.9), ([0.17, 0.0, 0.0], -2.2)];
            actors.extend(mates(&mut crew, &spots));
            outside(props, actors, 0.42)
        }
        Trade::Mine => {
            let mut props = outdoors(seen, Ground::Yard, false);
            for (id, x, z, yaw, size) in [
                ("wild_crag", 0.06, -0.26, 0.4, 0.7),
                ("nature_outcrop", -0.19, -0.18, 0.3, 0.7),
                ("nature_boulders", 0.1, -0.045, 0.7, 0.55),
                ("nature_boulders", -0.12, 0.02, 2.0, 0.4),
            ] {
                props.push(Prop::kit(id, [x, 0.0, z], yaw).sized(size));
            }
            let cart = form(seen, "prop_cart");
            props.push(Prop::kit(cart, [-0.16, 0.0, -0.055], 0.6).sized(0.85));
            actors.push(me([0.03, 0.0, 0.01], 0.9));
            let spots = [([0.17, 0.0, -0.01], -1.0), ([-0.07, 0.0, 0.045], -1.0)];
            actors.extend(mates(&mut crew, &spots));
            outside(props, actors, 0.42)
        }
        Trade::Clerk | Trade::Judge => {
            let mut props = walls(seen, Use::Hall);
            let desk = [0.0, 0.0, -0.05];
            props.extend(things(seen, trade, desk));
            props.push(thing(seen, Thing::Shelf(false), [-0.16, 0.0, -0.15], 0.0));
            props.push(thing(seen, Thing::Stool, [0.0, 0.0, -0.09], 0.0));
            props.push(thing(seen, Thing::Rug, [0.0, 0.0, 0.04], 0.0));
            actors.push(me([0.0, 0.0, -0.09], 0.0));
            if trade == Trade::Clerk {
                actors.extend(mates(&mut crew, &[([-0.12, 0.0, -0.1], 0.6)]));
                if let Some(id) = crew.other() {
                    actors.push(seen.plain(id, Gesture::Listen, [0.095, 0.0, 0.0], -2.2));
                }
            } else {
                // One party on each side, and neither is said to be right.
                for (gesture, x, yaw) in [
                    (Gesture::Talk, -0.065, 2.5),
                    (Gesture::Listen, 0.065, -2.5),
                    (Gesture::Listen, 0.15, -2.1),
                ] {
                    if let Some(id) = crew.other() {
                        actors.push(seen.plain(id, gesture, [x, 0.0, 0.035], yaw));
                    }
                }
            }
            inside(Use::Hall, props, actors)
        }
        Trade::Tax => {
            let mut props = outdoors(seen, Ground::Yard, true);
            props.push(Prop::kit(
                building(seen, "house"),
                [0.13, 0.0, -0.22],
                -0.15,
            ));
            props.extend(things(seen, trade, [-0.13, 0.0, -0.05]));
            actors.push(me([-0.01, 0.0, 0.02], 1.0));
            if let Some(id) = crew.other() {
                actors.push(seen.plain(id, Gesture::Buy, [0.055, 0.0, 0.0], -1.2));
            }
            if let Some(id) = crew.other() {
                actors.push(seen.plain(id, Gesture::Listen, [0.13, 0.0, 0.01], -1.3));
            }
            outside(props, actors, 0.42)
        }
        Trade::Envoy => {
            let mut props = outdoors(seen, Ground::Plaza, true);
            props.push(Prop::kit(building(seen, "civic"), [0.0, 0.0, -0.4], 0.0));
            props.extend(things(seen, trade, [-0.15, 0.0, -0.06]));
            actors.push(me([-0.04, 0.0, 0.01], 1.2));
            for (gesture, x, z, yaw) in [
                (Gesture::Listen, 0.045, 0.0, -1.3),
                (Gesture::Listen, 0.11, -0.04, -1.2),
                (Gesture::Listen, 0.13, 0.035, -1.6),
            ] {
                if let Some(id) = crew.other() {
                    actors.push(seen.plain(id, gesture, [x, 0.0, z], yaw));
                }
            }
            outside(props, actors, 0.42)
        }
        Trade::Politics => {
            let mut props = outdoors(seen, Ground::Plaza, true);
            props.push(Prop::kit(building(seen, "civic"), [0.05, 0.0, -0.42], 0.0));
            for x in [-0.09, 0.09] {
                props.push(Prop::kit("tool_banner", [x, 0.0, -0.1], 0.0));
            }
            props.push(thing(seen, Thing::Platform, [0.0, 0.0, -0.065], 0.0));
            actors.push(me([0.0, STEP, -0.065], 0.0));
            for (x, z, yaw) in [
                (-0.09, 0.03, 2.4),
                (0.085, 0.025, -2.4),
                (-0.16, -0.01, 1.9),
                (0.16, -0.015, -1.9),
                (-0.02, 0.065, 3.0),
            ] {
                if let Some(id) = crew.other() {
                    actors.push(seen.plain(id, Gesture::Listen, [x, 0.0, z], yaw));
                }
            }
            outside(props, actors, 0.42)
        }
        Trade::Soldier => {
            let mut props = outdoors(seen, Ground::Yard, true);
            props.push(Prop::kit(building(seen, "tower"), [0.22, 0.0, -0.4], -0.2));
            props.extend(things(seen, trade, [0.16, 0.0, -0.05]));
            let target = form(seen, "prop_scarecrow");
            props.push(Prop::kit(target, [-0.21, 0.0, -0.07], 0.7));
            actors.push(me([-0.03, 0.0, 0.02], 0.0));
            let spots = [
                ([0.03, 0.0, 0.02], 0.0),
                ([0.09, 0.0, 0.02], 0.0),
                ([-0.09, 0.0, 0.02], 0.0),
            ];
            actors.extend(mates(&mut crew, &spots));
            outside(props, actors, 0.4)
        }
        Trade::Guard => {
            let mut props = outdoors(seen, Ground::Plaza, true);
            let tower = building(seen, "watchtower");
            props.push(Prop::kit(tower, [-0.17, 0.0, -0.3], 0.2));
            for (x, z) in [(-0.16, -0.05), (0.15, -0.08)] {
                props.push(Prop::kit(form(seen, "prop_lamp"), [x, 0.0, z], 0.0));
            }
            let beat = seen.actor(seen.id, Gesture::Walk, [-0.14, 0.0, 0.035], 0.0);
            actors.push(beat.walking([0.13, 0.0, 0.025], 7.0));
            actors.extend(mates(&mut crew, &[([0.1, 0.0, -0.06], 0.0)]));
            outside(props, actors, 0.42)
        }
        Trade::Mercenary => {
            let mut props = outdoors(seen, Ground::Yard, true);
            props.push(Prop::kit(building(seen, "inn"), [-0.12, 0.0, -0.36], 0.15));
            props.extend(things(seen, trade, [0.14, 0.0, -0.05]));
            props.push(Prop::kit("prop_campfire", [0.015, 0.0, -0.085], 0.0));
            actors.push(me([-0.06, 0.0, 0.0], 0.7));
            let spots = [([0.08, 0.0, -0.01], -0.7), ([0.01, 0.0, 0.05], 0.2)];
            actors.extend(mates(&mut crew, &spots));
            outside(props, actors, 0.42)
        }
        // `Trade::Spy`, and there is no other.
        _ => {
            let mut props = outdoors(seen, Ground::Plaza, true);
            let stall = form(seen, "prop_stall");
            props.push(Prop::kit(stall, [0.12, 0.0, -0.1], -0.2));
            props.extend(things(seen, trade, [-0.105, 0.0, -0.005]));
            actors.push(me([-0.14, 0.0, -0.05], 1.2));
            for (gesture, x, z, yaw) in [
                (Gesture::Talk, 0.03, 0.02, 1.4),
                (Gesture::Listen, 0.1, 0.025, -1.4),
            ] {
                if let Some(id) = crew.other() {
                    actors.push(seen.plain(id, gesture, [x, 0.0, z], yaw));
                }
            }
            outside(props, actors, 0.42)
        }
    }
}

/// How high whoever speaks to the square stands.
const STEP: f32 = 0.022;
