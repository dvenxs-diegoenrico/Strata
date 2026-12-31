//! How loud each bed sounds and what calls: read from the world and from where the camera is, never
//! the other way round. Pure, so it is tested without a speaker.
use std::collections::BTreeSet;

use strata_sim::campaign::EventKind;
use strata_sim::demo_world::World;
use strata_sim::routine::{now, Doing, Now, Place, TownDay};
use strata_sim::terrain::Terrain;

use super::synth::{Bed, Cue};
use crate::relief;
use crate::seasons::Season;

/// Where the listener is and when.
#[derive(Clone, Copy, Debug)]
pub struct Ear {
    /// The point of the ground the camera looks at.
    pub at: [f32; 2],
    /// How far the camera is from it.
    pub far: f32,
    /// How high the sun stands: below zero it is night.
    pub sun: f32,
    /// How far the nearest town hall is, and how many live there.
    pub town: Option<(f32, u32)>,
    /// What that town is doing now, when it lives its day by the hour.
    pub hour: Option<Hubbub>,
}

/// The call of the town's timepiece when the clock passes six, noon or six: none before there is
/// a bell (the rooster and the sun do), then the bell, the whistle and the pips.
pub fn hour_call(look: u8, before: u16, now: u16) -> Option<Cue> {
    let struck = [360, 720, 1_080]
        .into_iter()
        .any(|hour| before < hour && now >= hour && now - before < 120);
    let call = match look {
        0 | 1 => return None,
        2 => Cue::Toll,
        3 => Cue::Whistle,
        _ => Cue::Pips,
    };
    struck.then_some(call)
}

/// What can be heard of a town at a minute of its day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hubbub {
    pub minute: u16,
    /// When the sun comes up today.
    pub dawn: u16,
    /// The share of its people out of doors and about.
    pub out: f32,
    pub smithy: bool,
    pub stalls: usize,
    /// The eras that still keep hens by the house.
    pub roosters: bool,
}

/// Reads the plan of the day at a minute.
pub fn hubbub(day: &TownDay, minute: u16, dawn: u16, roosters: bool) -> Hubbub {
    let about = day
        .people
        .iter()
        .filter(|(_, stops)| {
            matches!(now(stops, minute), Some(Now::At(stop))
                if stop.doing != Doing::Sleep && !matches!(stop.place, Place::Home(_)))
                || matches!(now(stops, minute), Some(Now::Between { .. }))
        })
        .count();
    let stalls: BTreeSet<usize> = day
        .openings
        .iter()
        .filter_map(|opening| match opening.place {
            Place::Stall(who) if day.open(opening.place, minute).is_some() => Some(who),
            _ => None,
        })
        .collect();
    Hubbub {
        minute,
        dawn,
        out: about as f32 / day.people.len().max(1) as f32,
        smithy: day.open(Place::Smithy, minute).is_some(),
        stalls: stalls.len(),
        roosters,
    }
}

pub type Levels = [f32; Bed::ALL.len()];

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the ground round a point is sea, 0 to 1. Off the map all of it is.
pub fn shore(terrain: &Terrain, at: [f32; 2]) -> f32 {
    let (mut wet, mut all) = (0, 0);
    for i in -4..=4 {
        for j in -4..=4 {
            let (x, z) = (at[0] + i as f32 * 2.5, at[1] + j as f32 * 2.5);
            all += 1;
            let sea =
                relief::tile_at(terrain, x, z).is_none_or(|tile| terrain.tiles[tile].is_sea());
            wet += i32::from(sea);
        }
    }
    wet as f32 / all as f32
}

/// The beds, in the order of [`Bed::ALL`], 0 to 1.
pub fn levels(terrain: &Terrain, season: Season, ear: Ear) -> Levels {
    // From far above only the sea and the wind arrive.
    let near = 1.0 - smooth(18.0, 75.0, ear.far);
    let day = smooth(-0.12, 0.12, ear.sun);
    let wet = shore(terrain, ear.at);
    let land = 1.0 - wet;
    let (cold, birds, crickets) = match season {
        Season::Spring => (0.10, 1.0, 0.4),
        Season::Summer => (0.0, 0.8, 1.0),
        Season::Harvest => (0.12, 0.5, 0.7),
        Season::Winter => (0.35, 0.12, 0.0),
    };
    let by_town = ear
        .town
        .map_or(0.0, |(far, _)| 1.0 - smooth(4.0, 20.0, far));
    // By the hour the murmur is of whoever is about; without it, of the light.
    let stir = ear.hour.map_or(0.25 + 0.75 * day, |hour| {
        let stalls = if hour.stalls > 0 { 0.1 } else { 0.0 };
        (0.15 + 0.75 * (hour.out / 0.4).min(1.0) + stalls).min(1.0)
    });
    let crowd = ear.town.map_or(0.0, |(_, people)| {
        by_town * (people as f32 / 500.0).min(1.0).sqrt() * stir
    });
    let smithy = ear.hour.is_some_and(|hour| hour.smithy);
    let first_light = ear.hour.is_some_and(|hour| {
        hour.roosters && (hour.dawn.saturating_sub(30)..hour.dawn + 45).contains(&hour.minute)
    });
    // Gulls keep to where land and water meet.
    let coast = smooth(0.05, 0.25, wet) * (1.0 - smooth(0.75, 0.95, wet));
    Bed::ALL.map(|bed| match bed {
        Bed::Sea => 0.40 * (1.0 - near) + near * (0.06 + 0.60 * wet),
        Bed::Wind => 0.16 + cold + 0.22 * (1.0 - near),
        Bed::Birds => 0.5 * birds * day * land * near,
        Bed::Crickets => 0.35 * crickets * (1.0 - day) * land * near,
        Bed::Crowd => 0.55 * crowd * near,
        Bed::Hammer => 0.3 * by_town * near * f32::from(u8::from(smithy)),
        Bed::Gulls => 0.35 * coast * day * near,
        Bed::Rooster => 0.4 * by_town * near * f32::from(u8::from(first_light)),
    })
}

/// Hears the followed life: which events are new since the last time, and which dangers of its town
/// were already announced.
#[derive(Debug, Default)]
pub struct Listener {
    world: Option<u32>,
    next: usize,
    dangers: BTreeSet<(usize, &'static str, u32)>,
}

impl Listener {
    /// The call for what has happened since the last time, the gravest first. `generation` tells
    /// one game from another: what a game brought with it when it was loaded is not news.
    pub fn hear(&mut self, world: &World, generation: u32) -> Option<Cue> {
        let campaign = world.campaign()?;
        let fresh = self.world.replace(generation) == Some(generation);
        if !fresh {
            self.next = 0;
            self.dangers.clear();
        }
        let followed = campaign.followed();
        let mut heard = None;
        let mut take = |cue: Cue| {
            let grave = |cue: Cue| Cue::ALL.iter().position(|&other| other == cue);
            if heard.is_none_or(|now| grave(cue) < grave(now)) {
                heard = Some(cue);
            }
        };
        while let Some(event) = campaign.event(self.next) {
            self.next += 1;
            if !fresh || !followed.is_some_and(|id| event.actors.contains(&id)) {
                continue;
            }
            match event.kind {
                EventKind::Death => take(Cue::Bell),
                EventKind::Birth | EventKind::Marriage => take(Cue::Chime),
                EventKind::Career if event.text.contains("ascendió") => take(Cue::Rise),
                _ => {}
            }
        }
        if let Some(id) = followed {
            let town = world.person(id).town;
            let sure = [
                campaign
                    .flood_watch(town)
                    .filter(|w| w.urgent)
                    .map(|w| ("flood", w.day)),
                campaign
                    .volcano_watch(town)
                    .filter(|w| w.urgent)
                    .map(|w| ("volcano", w.day)),
                campaign
                    .fire_watch(town)
                    .filter(|w| w.urgent)
                    .map(|w| ("fire", w.day)),
                campaign
                    .epidemic_watch(town)
                    .filter(|w| w.started)
                    .map(|w| ("epidemic", w.day)),
            ];
            for (what, day) in sure.into_iter().flatten() {
                if self.dangers.insert((town, what, day)) && fresh {
                    take(Cue::Drum);
                }
            }
        }
        heard
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_sim::campaign::{CampaignOptions, Difficulty};

    fn world() -> World {
        World::new_seeded_campaign(42, 1_100, Difficulty::Gentle, CampaignOptions::GAME)
    }

    fn level(levels: Levels, bed: Bed) -> f32 {
        levels[Bed::ALL.iter().position(|&other| other == bed).unwrap()]
    }

    fn ear(at: [f32; 2]) -> Ear {
        Ear {
            hour: None,
            at,
            far: 12.0,
            sun: 0.6,
            town: None,
        }
    }

    /// The middle of the land and a point of open sea.
    fn inland_and_offshore(terrain: &Terrain) -> ([f32; 2], [f32; 2]) {
        let spots = (0..terrain.tiles.len())
            .map(|i| relief::center(terrain, i % terrain.width, i / terrain.width));
        let wet = |at: &[f32; 2]| (shore(terrain, *at) * 1_000.0) as u32;
        let dry = spots.clone().min_by_key(wet).unwrap();
        (dry, spots.max_by_key(wet).unwrap())
    }

    #[test]
    fn the_sea_is_heard_on_the_shore_and_the_birds_inland() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        let (inland, offshore) = inland_and_offshore(terrain);
        let here = levels(terrain, Season::Spring, ear(inland));
        let there = levels(terrain, Season::Spring, ear(offshore));
        assert!(level(there, Bed::Sea) > 3.0 * level(here, Bed::Sea));
        assert!(level(here, Bed::Birds) > 0.3);
        assert_eq!(level(there, Bed::Birds), 0.0);
    }

    #[test]
    fn the_night_and_the_winter_change_who_sings() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        let (inland, _) = inland_and_offshore(terrain);
        let night = Ear {
            sun: -0.5,
            ..ear(inland)
        };
        let summer = levels(terrain, Season::Summer, night);
        assert_eq!(level(summer, Bed::Birds), 0.0);
        assert!(level(summer, Bed::Crickets) > 0.2);
        let winter = levels(terrain, Season::Winter, night);
        assert_eq!(level(winter, Bed::Crickets), 0.0);
        assert!(level(winter, Bed::Wind) > level(summer, Bed::Wind));
    }

    #[test]
    fn a_town_murmurs_as_loud_as_it_is_full_and_only_up_close() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        let crowd = |town, far| {
            let ear = Ear {
                town,
                far,
                hour: None,
                ..ear([0.0, 0.0])
            };
            level(levels(terrain, Season::Spring, ear), Bed::Crowd)
        };
        assert!(crowd(Some((2.0, 600)), 12.0) > crowd(Some((2.0, 60)), 12.0));
        assert!(crowd(Some((2.0, 60)), 12.0) > 0.0);
        assert_eq!(crowd(Some((2.0, 0)), 12.0), 0.0);
        assert_eq!(crowd(Some((30.0, 600)), 12.0), 0.0);
        assert_eq!(crowd(Some((2.0, 600)), 105.0), 0.0);
        assert_eq!(crowd(None, 12.0), 0.0);
    }

    #[test]
    fn the_town_is_heard_at_what_it_is_doing() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        let (inland, _) = inland_and_offshore(terrain);
        let at = |hour| {
            let ear = Ear {
                town: Some((2.0, 500)),
                hour,
                ..ear(inland)
            };
            levels(terrain, Season::Spring, ear)
        };
        let noon = Hubbub {
            minute: 720,
            dawn: 360,
            out: 0.6,
            smithy: true,
            stalls: 4,
            roosters: true,
        };
        let shut = Hubbub {
            smithy: false,
            stalls: 0,
            out: 0.02,
            ..noon
        };
        assert!(level(at(Some(noon)), Bed::Hammer) > 0.1);
        assert_eq!(level(at(Some(shut)), Bed::Hammer), 0.0);
        assert_eq!(level(at(None), Bed::Hammer), 0.0);
        assert!(level(at(Some(noon)), Bed::Crowd) > 2.0 * level(at(Some(shut)), Bed::Crowd));
        // The rooster has the first of the day and only that.
        let dawn = Hubbub {
            minute: 370,
            ..shut
        };
        assert!(level(at(Some(dawn)), Bed::Rooster) > 0.1);
        assert_eq!(level(at(Some(noon)), Bed::Rooster), 0.0);
        let later = Hubbub {
            roosters: false,
            ..dawn
        };
        assert_eq!(level(at(Some(later)), Bed::Rooster), 0.0);
    }

    #[test]
    fn the_hour_is_struck_by_whatever_the_era_keeps_it_with() {
        assert_eq!(hour_call(1, 355, 365), None);
        assert_eq!(hour_call(2, 355, 365), Some(Cue::Toll));
        assert_eq!(hour_call(3, 715, 720), Some(Cue::Whistle));
        assert_eq!(hour_call(6, 1_075, 1_081), Some(Cue::Pips));
        assert_eq!(hour_call(2, 365, 370), None, "struck once");
        assert_eq!(
            hour_call(2, 0, 700),
            None,
            "a jump of the clock is not heard"
        );
    }

    #[test]
    fn gulls_cry_over_the_water_by_day() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        let (inland, offshore) = inland_and_offshore(terrain);
        assert_eq!(
            level(levels(terrain, Season::Spring, ear(inland)), Bed::Gulls),
            0.0
        );
        let coast = (0..terrain.tiles.len())
            .map(|i| relief::center(terrain, i % terrain.width, i / terrain.width))
            .find(|&at| (0.3..0.7).contains(&shore(terrain, at)))
            .unwrap();
        let by_day = level(levels(terrain, Season::Spring, ear(coast)), Bed::Gulls);
        let night = Ear {
            sun: -0.5,
            ..ear(coast)
        };
        assert!(by_day > 0.1);
        assert_eq!(
            level(levels(terrain, Season::Spring, night), Bed::Gulls),
            0.0
        );
        assert_eq!(
            level(levels(terrain, Season::Spring, ear(offshore)), Bed::Gulls),
            0.0
        );
    }

    #[test]
    fn no_level_ever_leaves_its_range() {
        let world = world();
        let terrain = world.campaign().unwrap().terrain();
        for season in [
            Season::Spring,
            Season::Summer,
            Season::Harvest,
            Season::Winter,
        ] {
            for step in 0..200 {
                let n = step as f32;
                let ear = Ear {
                    hour: (step % 2 == 0).then_some(Hubbub {
                        minute: (step * 37 % 1_440) as u16,
                        dawn: 360,
                        out: (n * 0.11).fract(),
                        smithy: step % 4 == 0,
                        stalls: (step % 5) as usize,
                        roosters: step % 3 == 0,
                    }),
                    at: [n - 100.0, 60.0 - n * 0.6],
                    far: 4.0 + n,
                    sun: (n * 0.37).sin(),
                    town: Some((n * 0.2, step * 9)),
                };
                for level in levels(terrain, season, ear) {
                    assert!((0.0..=1.0).contains(&level), "{season:?} {ear:?}: {level}");
                }
            }
        }
    }

    #[test]
    fn the_followed_life_is_heard_and_an_old_game_is_not_news() {
        let options = CampaignOptions::GAME;
        let mut world = World::new_seeded_campaign(7, 1_100, Difficulty::Gentle, options);
        // A grown-up: a child may die before anything else worth a call.
        let id = crate::sim::first_adult(&world).unwrap();
        world.follow(id).unwrap();
        let mut ear = Listener::default();
        assert_eq!(ear.hear(&world, 0), None);
        let mut calls = Vec::new();
        while world.person(id).died.is_none() {
            world.advance_day();
            calls.extend(ear.hear(&world, 0));
        }
        assert_eq!(calls.last(), Some(&Cue::Bell), "the death is heard");
        assert_eq!(calls.iter().filter(|&&cue| cue == Cue::Bell).count(), 1);
        // What was heard is what that life went through, no more and no less.
        let campaign = world.campaign().unwrap();
        let history = || {
            let events = campaign.life(id).unwrap().history.iter();
            events.map(|&event| campaign.event(event).unwrap())
        };
        let home = history().any(|e| matches!(e.kind, EventKind::Birth | EventKind::Marriage));
        assert!(home, "the test needs a life with a wedding or a birth");
        assert!(calls.contains(&Cue::Chime));
        let rose = history().any(|e| e.kind == EventKind::Career && e.text.contains("ascendió"));
        assert!(rose || !calls.contains(&Cue::Rise));
        assert_eq!(ear.hear(&world, 0), None, "nothing is told twice");
        // The same world as another game, as when it is loaded: none of it is new.
        assert_eq!(ear.hear(&world, 1), None);
    }
}
