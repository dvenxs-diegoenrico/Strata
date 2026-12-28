//! A new era does not change a town overnight: it is rebuilt. The hall goes first, then the
//! neighbourhoods one after another from the middle out, each with a working building of the
//! town, and last the hamlets. Until its turn comes a building keeps the look it had; then it
//! goes up in its new form over a season (`kit::stages`).
//!
//! All of it is worked out from the day and the eras the simulation has lived, never kept: a
//! loaded game shows the same half-built streets, and nothing about it is in the save.
use crate::kit::forms::AGRARIAN;
use crate::kit::stages;
use crate::relief::scatter;
use crate::scenery::{look_of, preview, HOUSES_PER_TILE};
use strata_sim::campaign::Campaign;

/// Days between one neighbourhood's turn and the next: half of what a building takes, so two
/// neighbourhoods are in scaffolding at a time. Every turn is a whole number of these, so the
/// whole island changes on the same days and its meshes are built again no more than needed.
pub const TURN_DAYS: u32 = stages::RAISE_DAYS / 2;
/// Towns do not all begin at once: each starts up to this many turns after the era.
const TOWN_TURNS: u32 = 5;

/// How a building stands in the change of eras.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Turn {
    /// The look it is drawn in.
    pub look: u8,
    /// How far up it is (`stages::PARTS` when it stands).
    pub part: u8,
    /// The day it was finished in this look; 0 for one that never changed.
    pub since: u32,
}

impl Turn {
    /// A building that stands in a look, with no work on it.
    pub const fn whole(look: u8) -> Self {
        Self {
            look,
            part: stages::PARTS,
            since: 0,
        }
    }

    pub fn stands(self) -> bool {
        self.part >= stages::PARTS
    }
}

impl Default for Turn {
    fn default() -> Self {
        Self::whole(AGRARIAN)
    }
}

/// The looks the island's eras have asked for: the first, and each change with its day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Eras {
    first: u8,
    changes: Vec<(u32, u8)>,
}

impl Eras {
    pub fn of(campaign: &Campaign) -> Self {
        // A look asked for from the command line is shown whole.
        if let Some(look) = preview() {
            return Self::still(look);
        }
        Self::new(
            0,
            campaign
                .era_history()
                .iter()
                .map(|&(day, era)| (day, look_of(era))),
        )
    }

    pub fn new(first: u8, changes: impl IntoIterator<Item = (u32, u8)>) -> Self {
        Self {
            first,
            changes: changes.into_iter().collect(),
        }
    }

    /// An island that has always looked like this.
    pub fn still(look: u8) -> Self {
        Self::new(look, [])
    }

    /// The look the island builds in on a day.
    pub fn asked(&self, day: u32) -> u8 {
        self.changes
            .iter()
            .rev()
            .find(|(from, _)| *from <= day)
            .map_or(self.first, |(_, look)| *look)
    }

    /// The look of the clothes a person born on `born` (`None`: before the game) wears on `day`,
    /// when they change `delay(n, from)` days after the `n`th change of era, begun on day `from`.
    pub fn worn(&self, day: u32, born: Option<u32>, delay: impl Fn(usize, u32) -> u32) -> u8 {
        let mut look = self.first;
        for (n, &(from, new)) in self.changes.iter().enumerate() {
            if from > day {
                break;
            }
            if born.is_some_and(|born| born >= from) {
                look = new;
            } else if from + delay(n, from) <= day {
                look = self.asked(from + delay(n, from));
            }
        }
        look
    }

    /// How a building stands on `day` when its turn comes `delay` days after a new era.
    /// `built` is the day it was first finished or begun, if known: what was built in an era is
    /// in its look already and waits for no turn.
    pub fn turn(&self, day: u32, delay: u32, built: Option<u32>) -> Turn {
        let mut now = Turn::whole(self.first);
        for &(from, look) in &self.changes {
            if from > day {
                break;
            }
            if built.is_some_and(|built| built >= from) {
                now = Turn {
                    since: from,
                    ..Turn::whole(look)
                };
                continue;
            }
            let start = from + delay;
            if start > day {
                break;
            }
            // Builders build what the island knows the day they start: an era that was lost
            // again before this building's turn never reached it.
            let look = self.asked(start);
            if look != now.look {
                now = Turn {
                    look,
                    part: stages::part_of(day - start),
                    since: start + stages::RAISE_DAYS,
                };
            }
        }
        now
    }
}

/// When a town's hall is rebuilt, in days after the era begins: each town in its own time.
pub fn hall(town: usize) -> u32 {
    scatter(town * 31 + 11) % (TOWN_TURNS + 1) * TURN_DAYS
}

/// When house `n` of a town is: with its neighbourhood, the houses that share its tile. The
/// first stand round the hall.
pub fn house(town: usize, n: usize) -> u32 {
    hall(town) + (n / HOUSES_PER_TILE + 1) as u32 * TURN_DAYS
}

/// When a working building of a town is: along with one of the first neighbourhoods, by what it
/// is and not by what else the town has, so a new chapel does not change the mill's turn.
pub fn works(town: usize, id: &str) -> u32 {
    let name: usize = id.bytes().map(usize::from).sum();
    hall(town) + (1 + scatter(name) % 6) * TURN_DAYS
}

/// When what is out in the land is, by the tile it stands on: the hamlets, the farms and the
/// fisheries. News reaches them later than the town.
pub fn outlying(tile: usize) -> u32 {
    (6 + scatter(tile * 13 + 5) % 8) * TURN_DAYS
}

/// When what a town has out in its fields is.
pub fn land(town: usize) -> u32 {
    hall(town) + 6 * TURN_DAYS
}

/// When a person changes into the clothes of a new era: each in their own time, within two
/// years and a half. `purse` is the fifth of the town they were in when it began (4 the
/// richest) and `age` how old they were: the rich dress in it first, and the old last.
pub fn clothes(person: usize, purse: u8, age: u32) -> u32 {
    let poor = 4 - u32::from(purse.min(4));
    let set_in_their_ways = match age {
        // Children wear what their parents buy them.
        0..13 => 1,
        13..30 => 0,
        30..45 => 1,
        45..60 => 2,
        _ => 3,
    };
    poor * 90 + set_in_their_ways * 80 + scatter(person * 7 + 19) % 240
}

/// How long after an era a ship of its build sails from a town, told by the day she leaves: the
/// first at once and the last of the old ones within two years.
pub fn ship(town: usize, sailed: u32) -> u32 {
    scatter(town * 97 + sailed as usize) % 672
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::MAX_HOUSES;
    use stages::{PARTS, RAISE_DAYS};
    use strata_sim::demo_world::MAX_TOWNS;

    #[test]
    fn a_building_keeps_its_look_until_its_turn_and_then_goes_up_in_the_new_one() {
        let eras = Eras::new(0, [(1_000, 1), (9_000, 2)]);
        let delay = 5 * TURN_DAYS;
        assert_eq!(eras.turn(999, delay, None), Turn::whole(0));
        // The era has come, but not here yet.
        assert_eq!(eras.turn(1_000 + delay - 1, delay, None), Turn::whole(0));
        let start = 1_000 + delay;
        let parts: Vec<u8> = (start..=start + RAISE_DAYS)
            .map(|day| {
                let turn = eras.turn(day, delay, None);
                assert_eq!((turn.look, turn.since), (1, start + RAISE_DAYS));
                turn.part
            })
            .collect();
        assert_eq!((parts[0], *parts.last().unwrap()), (0, PARTS));
        assert!(parts.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(eras.turn(9_000 + delay, delay, None).look, 2);
    }

    #[test]
    fn what_was_built_in_an_era_is_not_rebuilt_for_it() {
        let eras = Eras::new(0, [(1_000, 1), (9_000, 2)]);
        let new = eras.turn(1_010, 210, Some(1_005));
        assert_eq!((new.look, new.part), (1, PARTS));
        // But the next era does reach it, in its turn.
        assert_eq!(eras.turn(9_100, 210, Some(1_005)).look, 1);
        assert_eq!(eras.turn(9_210, 210, Some(1_005)).part, 0);
    }

    #[test]
    fn an_era_lost_again_before_its_turn_never_reaches_a_building() {
        let eras = Eras::new(1, [(1_000, 2), (1_100, 1)]);
        for day in 900..2_000 {
            assert_eq!(eras.turn(day, 210, None), Turn::whole(1), "day {day}");
        }
        // One that had begun is finished as begun and later built back.
        assert_eq!(eras.turn(1_050, 0, None).look, 2);
        assert_eq!(eras.turn(1_300, 0, None).look, 1);
    }

    #[test]
    fn a_town_is_rebuilt_from_the_middle_out_two_neighbourhoods_at_a_time() {
        let eras = Eras::new(2, [(0, 3)]);
        let mut starts = std::collections::BTreeSet::new();
        for town in 0..MAX_TOWNS {
            starts.insert(hall(town));
            assert!(house(town, 0) > hall(town), "the hall goes first");
            let mut last = 0;
            for n in 0..MAX_HOUSES {
                let delay = house(town, n);
                assert!(delay >= last && delay.is_multiple_of(TURN_DAYS));
                assert_eq!(delay, house(town, n / HOUSES_PER_TILE * HOUSES_PER_TILE));
                last = delay;
            }
            for day in 0..1_500 {
                let busy = (0..MAX_HOUSES)
                    .filter(|&n| !eras.turn(day, house(town, n), None).stands())
                    .count();
                assert!(busy <= 2 * HOUSES_PER_TILE, "{busy} houses up at once");
            }
            // Three years at the most: the shortest eras of a game last about five.
            for id in ["building_mill", "building_market", "building_granary"] {
                last = last.max(works(town, id));
            }
            last = last.max(land(town));
            assert!(last + RAISE_DAYS <= 336 * 3);
        }
        assert!((0..2_000).all(|tile| outlying(tile) + RAISE_DAYS <= 336 * 3));
        assert!(starts.len() > 2, "the towns do not all begin at once");
    }

    #[test]
    fn people_and_ships_change_a_few_at_a_time() {
        let eras = Eras::new(0, [(1_000, 1)]);
        let dressed = |day: u32, person: usize| {
            let (purse, age) = ((person % 5) as u8, (person / 5 % 80) as u32);
            eras.worn(day, None, |_, _| clothes(person, purse, age))
        };
        let changed = |day: u32| {
            let clothes = (0..400).filter(|&person| dressed(day, person) == 1).count();
            // A ship is as she was the day she sailed, so what counts is who sails that week.
            let ships = (0..100)
                .filter(|&n| {
                    let sailed = day + n % 7;
                    let town = n as usize % MAX_TOWNS;
                    eras.turn(sailed, ship(town, sailed), None).look == 1
                })
                .count();
            (clothes, ships)
        };
        assert_eq!(changed(900), (0, 0));
        let (early, half, late) = (changed(1_100), changed(1_400), changed(1_700));
        assert!(0 < early.0 && early.0 < half.0 && half.0 < late.0 && late.0 < 400);
        assert!((120..280).contains(&half.0), "{half:?}");
        assert!((25..90).contains(&half.1), "{half:?}");
        assert_eq!(changed(1_840), (400, 100));
        // Nobody goes back to what they wore before.
        for person in 0..400 {
            let worn: Vec<u8> = (1_000..1_900).map(|day| dressed(day, person)).collect();
            assert!(worn.windows(2).all(|pair| pair[0] <= pair[1]));
        }
    }

    #[test]
    fn the_rich_dress_in_the_new_era_first_and_the_old_last() {
        let mean = |purse: u8, age: u32| {
            (0..500)
                .map(|person| clothes(person, purse, age))
                .sum::<u32>()
                / 500
        };
        for purse in 0..4 {
            assert!(mean(purse, 20) > mean(purse + 1, 20));
        }
        for ages in [15, 35, 50, 70].windows(2) {
            assert!(mean(2, ages[0]) < mean(2, ages[1]));
        }
        assert!((0..2_000).all(|person| clothes(person, 0, 90) < 840));
        // Two eras close together, the second reaching someone sooner: they never go back.
        let eras = Eras::new(0, [(100, 1), (300, 2)]);
        let delays = |n: usize, _: u32| [700, 50][n];
        let worn: Vec<u8> = (0..1_200).map(|day| eras.worn(day, None, delays)).collect();
        assert!(worn.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!((worn[349], worn[350], worn[1_199]), (0, 2, 2));
        assert_eq!(eras.worn(310, Some(305), delays), 2, "born in the era");
        assert_eq!(eras.worn(310, Some(150), delays), 1, "and before the next");
    }

    #[test]
    fn a_town_half_way_is_drawn_in_both_looks_and_in_scaffolding() {
        use crate::{dressing, scenery, seasons::Climate, yard};
        let palette = crate::palette::Palette::load().unwrap();
        let sim = crate::sim::Sim::new(42);
        let world = sim.world();
        let terrain = world.campaign().unwrap().terrain();
        let climate = Climate::of(world);
        let old = scenery::Houses::of(world);
        let town = (0..MAX_TOWNS)
            .find(|&town| climate.settled[town] && old.standing[town] >= 9)
            .unwrap();
        let eras = Eras::new(0, [(0, 1)]);
        let day = house(town, 3) + RAISE_DAYS / 2;
        let mut half = old;
        for n in 0..MAX_HOUSES {
            half.turns[town][n] = eras.turn(day, house(town, n), None);
        }
        half.halls[town] = eras.turn(day, hall(town), None);
        // The first neighbourhood is done, the second going up and the fourth as it was.
        assert_eq!(half.turn(town, 0).look, 1);
        assert!(half.turn(town, 0).stands() && !half.turn(town, 3).stands());
        assert_eq!(half.turn(town, 9), Turn::whole(0));
        let new = old.in_look(1);
        let draw = |houses| scenery::towns(terrain, &palette, &climate, houses);
        let (before, now, after) = (draw(&old), draw(&half), draw(&new));
        assert!(before != now && now != after);
        // No smoke and no yard at a house in scaffolding; the others keep theirs.
        let smoke = |houses| scenery::hearths(terrain, &palette, &climate, houses).len();
        assert!(smoke(&half) > 0 && smoke(&half) < smoke(&new).max(smoke(&old)));
        let scene = dressing::Scene::of(world);
        let things = |houses| -> Vec<_> {
            dressing::pieces(terrain, &climate, houses, &scene)
                .into_iter()
                .map(|piece| piece.model)
                .collect()
        };
        let now = things(&half);
        assert!(now.len() < things(&old).len());
        assert!(now.contains(&"prop_well"), "the plaza goes with the hall");
        // A working building keeps its look and its turn whatever else the town gains.
        let eras = Eras::new(1, [(0, 2)]);
        for day in 0..1_000 {
            let mut few = yard::Yards::default();
            few.towns[town].mill = true;
            let mut many = few.clone();
            many.towns[town].market = true;
            many.towns[town].chapel = true;
            for yards in [&mut few, &mut many] {
                yard::Seen::default().note(yards, day, &eras);
            }
            let mill = |yards: &yard::Yards| {
                let id = "building_mill";
                (yards.look_of(town, id, 0), yards.life_of(town, id))
            };
            assert_eq!(mill(&few), mill(&many), "day {day}");
        }
    }

    #[test]
    fn an_empty_house_keeps_the_look_it_was_left_in_and_comes_down() {
        use crate::scenery::{Home, Houses, Lot};
        use strata_sim::campaign::{DwellingState, Fall};
        // Seed 42 leaves houses empty before its second era and lives on into it.
        let mut sim = crate::sim::Sim::new(42);
        let (mut left_behind, mut steps) = (0, std::collections::BTreeSet::new());
        for _ in 0..30 * 12 {
            sim.skip_days(28);
            let world = sim.world();
            let game = world.campaign().unwrap();
            let houses = Houses::of(world);
            for town in 0..world.towns().len() {
                let built: Vec<_> = game
                    .dwellings(town)
                    .iter()
                    .filter(|house| house.place == 0)
                    .collect();
                for n in 0..houses.standing[town] {
                    if houses.lots[town][n] != Lot::Empty {
                        continue;
                    }
                    let shown = houses.standing[town];
                    let house = built[((n + 1) * built.len()).div_ceil(shown) - 1];
                    assert_eq!(house.state(game.day()), DwellingState::Empty);
                    let Some(Fall::Abandoned(left)) = house.fallen else {
                        panic!("an empty house was left some day")
                    };
                    let then =
                        Eras::of(game).turn(left, self::house(town, n), Some(house.finished));
                    assert_eq!(
                        houses.turn(town, n),
                        Turn {
                            part: PARTS,
                            ..then
                        }
                    );
                    assert_eq!(houses.home(town, n), Home::Empty);
                    assert_ne!(houses.form(town, n), Home::Empty);
                    left_behind += u32::from(houses.turn(town, n).look < houses.look);
                    steps.insert(houses.decay[town][n]);
                }
            }
        }
        assert!(left_behind > 0, "none was left behind by an era");
        assert_eq!(steps.into_iter().collect::<Vec<_>>(), [1, 2, 3, 4]);
    }
}
