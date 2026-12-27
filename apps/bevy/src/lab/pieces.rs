//! What stands on a model island, read from its world: as many houses as its town has, burnt,
//! flooded or going up as they are there, and the buildings that its rules bring. An island
//! without justice has no watchtower, one without trade no stalls, one without letters no school.
use std::collections::{BTreeMap, BTreeSet};

use bevy::math::Vec3;
use strata_panels::lab::news::Sign;
use strata_sim::campaign::{Campaign, DwellingState};
use strata_sim::demo_world::World;

use crate::kit;
use crate::scenery::{self, Home};
use crate::yard;

use super::plots::{Plot, Plots};
use super::table;

/// How much bigger than life a building and a small thing are drawn, as on a board.
pub const HOUSES: f32 = 6.8;
const THINGS: f32 = 14.0;
/// Deaths for each cross in the graveyard.
const DEAD_PER_CROSS: u32 = 12;

/// One thing set down on a model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Piece {
    pub model: &'static str,
    pub at: Vec3,
    pub yaw: f32,
    pub scale: f32,
    /// Where in its loop it starts, or `None` if it stands still.
    pub beat: Option<u32>,
}

/// What is happening in each town of an island right now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Happening(BTreeSet<(usize, Sign)>);

impl Happening {
    pub fn note(&mut self, town: usize, sign: Sign) {
        self.0.insert((town, sign));
    }

    pub fn has(&self, town: usize, sign: Sign) -> bool {
        self.0.contains(&(town, sign))
    }

    /// The worst thing each town is going through.
    pub fn worst(&self) -> BTreeMap<usize, Sign> {
        let mut out = BTreeMap::new();
        for &(town, sign) in self.0.iter().filter(|(_, sign)| sign.grim()) {
            out.entry(town).or_insert(sign);
        }
        out
    }

    /// What the world itself says goes on for days or months.
    pub fn of(world: &World) -> Self {
        let mut now = Self::default();
        let Some(campaign) = world.campaign() else {
            return now;
        };
        for war in campaign.wars() {
            now.note(war.attacker, Sign::War);
            now.note(war.defender, Sign::War);
        }
        for town in 0..campaign.town_count() {
            if campaign.rebellion(town).is_some() {
                now.note(town, Sign::Revolt);
            }
            let watch = campaign.epidemic_watch(town);
            if watch.is_some_and(|watch| watch.started && watch.sick > 0) {
                now.note(town, Sign::Plague);
            }
            if campaign.unrest(town) >= ANGRY {
                now.note(town, Sign::Riot);
            }
            let short = campaign
                .food_report(town)
                .map_or(0, |r| r.shortage_percent());
            if short >= HUNGRY {
                now.note(town, Sign::Hunger);
            }
        }
        now
    }
}

/// The unrest from which people gather at the hall, and the part of the bread missing from which
/// they beg.
const ANGRY: u32 = 350;
const HUNGRY: u32 = 12;

/// The name of a building as an era builds it, or as the kit has it for every era.
fn styled(kind: &str, look: u8) -> &'static str {
    [format!("era{look}_{kind}"), format!("building_{kind}")]
        .iter()
        .find_map(|id| kit::find(id))
        .map_or("building_house", |model| model.id)
}

fn still(model: &'static str, at: Vec3, yaw: f32, scale: f32) -> Piece {
    Piece {
        model,
        at,
        yaw,
        scale,
        beat: None,
    }
}

/// Everything that stands in the towns of an island.
///
/// From far away (`far`) half the houses stand for all of them, to have room to be drawn bigger.
pub fn pieces(world: &World, plots: &Plots, now: &Happening, far: bool) -> Vec<Piece> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let look = scenery::look_of(campaign.era_history().last().map_or(0, |&(_, era)| era));
    let mut out = Vec::new();
    for (town, plot) in plots.towns.iter().enumerate() {
        let people = world.towns().get(town).map_or(0, |state| state.population);
        if people > 0 {
            homes(&mut out, campaign, town, plot, now, look);
            if far {
                let mut n = 0;
                out.retain(|piece| {
                    let house = piece.at != plot.site && plot.houses.contains(&piece.at);
                    n += usize::from(house);
                    !house || n % 2 == 1
                });
            }
            common(&mut out, campaign, town, plot, now, look);
        }
        let dead = campaign.town_deaths(town).total / DEAD_PER_CROSS;
        let crosses = plot.graves.iter().take(dead as usize);
        out.extend(crosses.map(|&at| still("prop_grave_cross", at, 0.0, THINGS)));
    }
    out
}

/// How many houses stand for a town of this many: more for more people, on a board of twenty.
pub fn shown(dwellings: usize, room: usize) -> usize {
    (((dwellings as f32).sqrt() * 1.5).ceil() as usize).min(room)
}

fn homes(
    out: &mut Vec<Piece>,
    campaign: &Campaign,
    town: usize,
    plot: &Plot,
    now: &Happening,
    look: u8,
) {
    let dwellings = campaign.dwellings(town);
    let count = shown(dwellings.len(), plot.houses.len());
    for (n, &at) in plot.houses.iter().take(count).enumerate() {
        let yaw = [0.0, 0.5, -0.4, 0.2][n % 4];
        let state = dwellings[n * dwellings.len() / count].state(campaign.day());
        let burning = now.has(town, Sign::Fire) && n % 4 == 1;
        let flooded = now.has(town, Sign::Flood) && n % 2 == 0;
        let ashen = now.has(town, Sign::Eruption) && n % 3 != 1;
        if burning {
            out.push(Piece {
                beat: Some(n as u32 * 5),
                ..still("disaster_fire_house", at, yaw, HOUSES)
            });
            out.push(Piece {
                beat: Some(n as u32 * 7),
                ..still("disaster_smoke", at + Vec3::Y, yaw, HOUSES * 0.6)
            });
            continue;
        }
        if flooded || ashen {
            let model = if flooded {
                "disaster_flood_house"
            } else {
                "disaster_ash_house"
            };
            out.push(Piece {
                beat: Some(n as u32 * 5),
                ..still(model, at, yaw, HOUSES)
            });
            continue;
        }
        let home = if n % 5 == 4 {
            Home::Townhouse
        } else {
            Home::House
        };
        let model = match state {
            DwellingState::Standing => home.in_look(look).model(),
            DwellingState::Ruin => Home::Ruin.model(),
            DwellingState::Empty => "building_ruin",
            DwellingState::Works { stage, .. } => Home::Works(stage as u8).model(),
        };
        out.push(still(model, at, yaw, HOUSES));
    }
}

fn common(
    out: &mut Vec<Piece>,
    campaign: &Campaign,
    town: usize,
    plot: &Plot,
    now: &Happening,
    look: u8,
) {
    // Without a government nobody raises a hall: people meet around a fire.
    if campaign.state_enabled() {
        out.push(still(styled("civic", look), plot.site, 0.0, HOUSES * 1.15));
    } else {
        out.push(Piece {
            beat: Some(0),
            ..still("prop_campfire", plot.site, 0.0, THINGS * 1.6)
        });
    }
    let held = campaign.techniques(town);
    let rules = [
        (campaign.trade_enabled(), "market"),
        (campaign.watch_level(town) > 0, "watchtower"),
        (campaign.posito_enabled(), "granary"),
        (
            held.contains(&yard::SCHOOLS) || campaign.letters_enabled() && held.len() > 3,
            "school",
        ),
        (campaign.careers_enabled(), "workshop"),
        (held.contains(&yard::WATERMILL), "mill"),
    ];
    let there = rules.iter().filter(|(on, _)| *on);
    for (n, ((_, kind), &at)) in there.zip(&plot.common).enumerate() {
        out.push(Piece {
            beat: (*kind == "mill").then_some(0),
            ..still(styled(kind, look), at, [0.3, -0.2, 0.0][n % 3], HOUSES)
        });
        if *kind == "granary" {
            // The sacks are the grain put by: they go as it is given out.
            let kept = campaign.posito_grain(town) * 4 / campaign.posito_reserve(town).max(1);
            for sack in 0..kept.min(4) {
                let beside = Vec3::new(1.9, 0.0, sack as f32 * 0.9 - 1.0);
                out.push(still("prop_sacks", at + beside, 0.4, THINGS));
            }
        }
    }
    let beside = |n: usize, far: f32| {
        let turn = n as f32 * 2.1 + 0.6;
        let at = plot.site + Vec3::new(turn.cos() * far, 0.0, turn.sin() * far);
        table::ashore(campaign.terrain(), at, plot.site)
    };
    let mut moving = |model, at, scale, n: u32| {
        out.push(Piece {
            beat: Some(n * 5),
            ..still(model, at, 0.0, scale)
        });
    };
    if now.has(town, Sign::Revolt) || now.has(town, Sign::Riot) {
        for n in 0..3 {
            moving(
                "disaster_barricade",
                beside(n, 3.6),
                THINGS * 0.75,
                n as u32,
            );
        }
    }
    if now.has(town, Sign::War) {
        moving("disaster_war_camp", beside(1, 6.0), HOUSES, 0);
    }
    if now.has(town, Sign::Plague) {
        moving("disaster_quarantine", beside(2, 5.0), HOUSES, 0);
        moving("disaster_pyre", beside(0, 5.0), THINGS * 0.7, 3);
    }
    if now.has(town, Sign::Eruption) {
        moving("disaster_lava_vent", beside(1, 9.0), HOUSES * 1.4, 0);
        moving(
            "disaster_smoke",
            beside(1, 9.0) + Vec3::Y * 2.0,
            HOUSES * 1.6,
            4,
        );
    }
    if now.has(town, Sign::Blight) || now.has(town, Sign::Hunger) {
        for (n, &at) in plot.fields.iter().take(3).enumerate() {
            moving("disaster_blight_field", at, THINGS, n as u32);
        }
    }
    if let Some(shore) = plot.shore {
        out.push(still("wild_nets", shore, 0.3, THINGS));
        if let Some(water) = plot.harbour {
            let way = (water - shore) * Vec3::new(1.0, 0.0, 1.0);
            let yaw = -way.z.atan2(way.x);
            if campaign.trade_enabled() {
                let end = shore.lerp(water, 0.5).with_y(0.05);
                out.push(still("prop_dock", end, yaw, THINGS));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seasons::Climate;
    use strata_sim::campaign::{CampaignOptions, Difficulty};
    use strata_sim::lab::trial::Trial;

    fn island(rule: Option<&str>) -> World {
        let options = match rule {
            Some(rule) => CampaignOptions::GAME.with(rule, false).unwrap(),
            None => CampaignOptions::GAME,
        };
        let trial = Trial {
            seed: 42,
            dice: 0,
            years: 1,
            difficulty: Difficulty::Gentle,
            options,
        };
        let mut world = trial.begin();
        for _ in 0..100 {
            world.advance_day();
        }
        world
    }

    fn models(world: &World, now: &Happening) -> Vec<&'static str> {
        let terrain = world.campaign().unwrap().terrain();
        let plots = Plots::of(terrain, &Climate::of(world));
        pieces(world, &plots, now, false)
            .iter()
            .map(|p| p.model)
            .collect()
    }

    #[test]
    fn every_piece_is_in_the_kit_and_the_rules_show_in_what_is_built() {
        let usual = island(None);
        let mut now = Happening::of(&usual);
        for sign in [
            Sign::War,
            Sign::Revolt,
            Sign::Plague,
            Sign::Flood,
            Sign::Eruption,
            Sign::Hunger,
        ] {
            now.note(0, sign);
        }
        now.note(1, Sign::Fire);
        let all = models(&usual, &now);
        for model in &all {
            assert!(kit::find(model).is_some(), "{model}");
        }
        for model in [
            "disaster_fire_house",
            "disaster_flood_house",
            "disaster_war_camp",
        ] {
            assert!(all.contains(&model), "{model}");
        }
        let has = |world: &World, part: &str| {
            let calm = Happening::default();
            models(world, &calm)
                .iter()
                .any(|model| model.contains(part))
        };
        assert!(has(&usual, "market") && has(&usual, "granary") && has(&usual, "civic"));
        assert!(!has(&island(Some("trade")), "market"));
        assert!(!has(&island(Some("posito")), "granary"));
        assert!(!has(&island(Some("state")), "civic"));
    }

    #[test]
    fn more_homes_show_more_houses() {
        let room = 40;
        let counts: Vec<usize> = [0, 1, 20, 60, 150].map(|n| shown(n, room)).to_vec();
        assert_eq!(counts[0], 0);
        assert!(counts.is_sorted() && counts[4] > counts[2] + 4);
    }
}
