//! Atmosphere of the 3D relief: seasons, surf foam and the flipbook effects that show what the
//! simulation is doing (chimney smoke, splashes, ash, alarms, riots, banners, war).
//!
//! Everything here is presentation. Placement and timing are pure functions of the world state and
//! the host clock, so they are unit-tested without a GL context.

use std::collections::BTreeMap;

use macroquad::prelude::*;
use serde::Deserialize;
use strata_sim::campaign::Campaign;

use super::scene::{blank, quad, Scene};
use super::{card, ReliefView};
use crate::island::{Island, Season};

const SHEET: &[u8] = include_bytes!("../../../../assets/packed/effects.png");
const MANIFEST: &str = include_str!("../../../../assets/packed/manifest.json");

/// Unrest levels at which a protest and a riot break out (`data/world/unrest.json`).
pub const PROTEST_AT: u32 = 350;
pub const RIOT_AT: u32 = 650;

/// Days of consumption a store may hold before the extra rots faster (`data/world/spoilage.json`).
pub const KEEP_DAYS: u32 = 180;

/// Width of the surf reaching out from the shore, in tiles.
const FOAM_WIDTH: f32 = 0.42;
const FOAM_LIFT: f32 = 0.028;

/// Colour multiplier of a season, applied on top of the time of day.
pub fn season_tone(season: Season) -> [f32; 3] {
    match season {
        Season::Spring => [0.97, 1.03, 0.97],
        Season::Summer => [1.03, 1.00, 0.94],
        Season::Harvest => [1.05, 0.96, 0.86],
        Season::Winter => [0.90, 0.98, 1.10],
    }
}

/// A sea cell side that touches land: `side` is 0 north, 1 east, 2 south, 3 west.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shore {
    pub x: i32,
    pub y: i32,
    pub side: u8,
}

/// Every sea-cell side of a `width` x `depth` map that faces land. Cells outside the map count as sea.
pub fn shore_edges(width: i32, depth: i32, is_land: impl Fn(i32, i32) -> bool) -> Vec<Shore> {
    let mut edges = Vec::new();
    for y in 0..depth {
        for x in 0..width {
            if is_land(x, y) {
                continue;
            }
            for (side, (dx, dy)) in [(0, -1), (1, 0), (0, 1), (-1, 0)].into_iter().enumerate() {
                if is_land(x + dx, y + dy) {
                    edges.push(Shore {
                        x,
                        y,
                        side: side as u8,
                    });
                }
            }
        }
    }
    edges
}

/// Opacity of the surf at `along` (position along the coast) and `time`: it breathes in and out.
pub fn foam_alpha(time: f32, along: f32) -> f32 {
    0.36 + 0.24 * (time * 2.2 + along * 1.7).sin()
}

/// What a town is going through, from worst to calm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mood {
    Calm,
    Protest,
    Riot,
    War,
}

pub fn mood(unrest: u32, at_war: bool) -> Mood {
    if at_war {
        Mood::War
    } else if unrest >= RIOT_AT {
        Mood::Riot
    } else if unrest >= PROTEST_AT {
        Mood::Protest
    } else {
        Mood::Calm
    }
}

/// One flipbook placed relative to a town: (manifest flipbook name, offset in tiles, lift, size).
pub type Placement = (&'static str, Vec2, f32, f32);

pub fn town_effects(mood: Mood) -> Vec<Placement> {
    match mood {
        Mood::Calm => vec![],
        Mood::Protest => vec![("alarm-pulse", vec2(0.0, 0.0), 0.7, 2.2)],
        Mood::Riot => vec![
            ("riot-fire", vec2(-1.1, 0.4), 0.0, 1.5),
            ("riot-fire", vec2(1.0, -0.6), 0.0, 1.3),
            ("alarm-pulse", vec2(0.0, 0.0), 0.7, 2.2),
        ],
        Mood::War => vec![
            ("clash-spark", vec2(-0.5, 0.2), 0.3, 1.6),
            ("battle-smoke", vec2(0.9, -0.5), 0.2, 2.0),
            ("riot-fire", vec2(-1.2, -0.8), 0.0, 1.2),
            ("signal-fire", vec2(1.6, 1.2), 0.0, 1.4),
        ],
    }
}

/// Water at the edge of a town while an urgent flood warning stands.
pub fn flood_effects(urgent: bool, dikes: bool) -> Vec<Placement> {
    match (urgent, dikes) {
        (false, _) => vec![],
        (true, true) => vec![("flood-water", vec2(2.4, 1.8), 0.0, 1.5)],
        (true, false) => vec![
            ("flood-water", vec2(2.4, 1.8), 0.0, 1.8),
            ("flood-water", vec2(-2.6, 1.2), 0.0, 1.8),
            ("flood-water", vec2(0.2, 2.8), 0.0, 1.8),
        ],
    }
}

/// Months of crisis after which households start to leave (`data/world/migration.json`).
pub const MIGRATION_AFTER: u32 = 3;

/// A dust trail on the road out of a town in prolonged crisis.
pub fn crisis_effects(crisis_months: u32) -> Vec<Placement> {
    if crisis_months >= MIGRATION_AFTER {
        vec![("dust-trail", vec2(-3.0, 0.5), 0.0, 1.4)]
    } else {
        vec![]
    }
}

#[derive(Deserialize)]
struct Manifest {
    assets: Vec<Asset>,
    flipbooks: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Asset {
    id: String,
    #[serde(default)]
    animation: Option<Animation>,
}

#[derive(Deserialize)]
struct Animation {
    #[serde(default)]
    fps: f32,
    #[serde(default)]
    frames_px: Vec<[f32; 4]>,
}

/// One looping flipbook on `effects.png`.
pub struct Book {
    pub fps: f32,
    pub frames: Vec<Rect>,
}

impl Book {
    /// Frame shown at `time` seconds, wrapping around.
    pub fn frame(&self, time: f32) -> Rect {
        self.frames[(time * self.fps) as usize % self.frames.len()]
    }
}

/// Flipbooks by manifest name (`riot-fire`, `chimney-smoke`, ...).
pub fn load_books() -> BTreeMap<String, Book> {
    let manifest: Manifest = serde_json::from_str(MANIFEST).expect("valid Strata art manifest");
    let by_id: BTreeMap<_, _> = manifest
        .assets
        .into_iter()
        .filter_map(|a| a.animation.map(|n| (a.id, n)))
        .collect();
    manifest
        .flipbooks
        .into_iter()
        .filter_map(|(name, id)| {
            let animation = by_id.get(&id)?;
            (!animation.frames_px.is_empty()).then(|| {
                (
                    name,
                    Book {
                        fps: animation.fps,
                        frames: animation
                            .frames_px
                            .iter()
                            .map(|r| Rect::new(r[0], r[1], r[2], r[3]))
                            .collect(),
                    },
                )
            })
        })
        .collect()
}

/// Days of food in a store, given the grain held and the town's daily demand.
pub fn store_days(grain: u64, demand: u64) -> u32 {
    (grain / demand.max(1)).min(u32::MAX as u64) as u32
}

/// True when a store is past what it can keep, so its grain is rotting visibly.
pub fn spoiling(days: u32) -> bool {
    days > KEEP_DAYS
}

/// Flipbooks for an outbreak: fever haze once people are sick, a pennant under quarantine.
pub fn epidemic_effects(started: bool, sick: u32, quarantine: bool) -> Vec<Placement> {
    let mut placed = Vec::new();
    if started && sick > 0 {
        placed.push(("fever-haze", vec2(1.2, 2.6), 0.0, 1.2));
    }
    if quarantine {
        placed.push(("banner-wave", vec2(-2.6, -0.4), 0.0, 1.4));
    }
    placed
}

/// Flipbooks for the volcano: steam from the signs, then plume and tremors when the eruption is
/// certain, and a dust trail of carts once the town is told to evacuate.
pub fn volcano_effects(urgent: bool, evacuated: bool) -> Vec<Placement> {
    if !urgent {
        return vec![("warm-steam", vec2(2.4, 0.6), 0.0, 1.1)];
    }
    let mut placed = vec![
        ("eruption-plume", vec2(2.8, -2.2), 0.4, 2.6),
        ("tremor-dust", vec2(-2.2, 2.4), 0.0, 1.2),
    ];
    if evacuated {
        placed.push(("dust-trail", vec2(-3.4, 0.2), 0.0, 1.4));
    }
    placed
}

/// Flipbooks for a fire: smoke on the signs, flames and embers when the blaze is certain
/// (smaller if a firebreak was cut).
pub fn fire_effects(urgent: bool, firebreak: bool) -> Vec<Placement> {
    if !urgent {
        return vec![("smoke-column", vec2(-2.8, -2.0), 0.0, 1.6)];
    }
    vec![
        ("smoke-column", vec2(-2.8, -2.0), 0.0, 2.2),
        (
            "wildfire",
            vec2(-2.6, -1.6),
            0.0,
            if firebreak { 1.2 } else { 2.0 },
        ),
        ("ember-drift", vec2(-1.8, -2.4), 0.8, 1.6),
    ]
}

/// Grain being poured into the stores while the harvest is brought in.
pub fn harvest_effects(season: Season) -> Vec<Placement> {
    if season == Season::Harvest {
        vec![("grain-pour", vec2(-0.6, 3.2), 0.0, 1.7)]
    } else {
        Vec::new()
    }
}

/// Days a funeral candle keeps burning at the town after a burial.
pub const MOURNING_DAYS: u32 = 3;

/// Snow lying on a ground sprite, as the alpha of the white overlay. Water, shore, lava,
/// streets and ploughed fields stay bare; rock and mountains hold the most.
pub fn snow_cover(sprite: &str) -> Option<f32> {
    let bare = [
        "water", "shallow", "beach", "lava", "road", "bridge", "cobble", "fertile",
    ];
    if bare.iter().any(|word| sprite.contains(word)) {
        None
    } else if sprite.contains("mountain") || sprite.contains("scree") {
        Some(0.7)
    } else {
        Some(0.36)
    }
}

/// Where the sun throws shadows: ground offset direction (x, z), length factor and strength.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sun {
    pub direction: Vec2,
    pub length: f32,
    pub strength: f32,
}

/// Low sun casts long shadows, noon ones are short and the moon only leaves faint ones.
/// Dawn shadows fall west, sunset ones east, so they swing over the day.
pub fn sun(phase: crate::daylight::Phase) -> Sun {
    use crate::daylight::Phase;
    let (direction, length, strength) = match phase {
        Phase::Dawn => (vec2(-1.0, 0.35), 2.2, 0.85),
        Phase::Noon => (vec2(0.15, 0.55), 0.8, 1.0),
        Phase::Sunset => (vec2(1.0, 0.35), 2.4, 0.9),
        Phase::Night => (vec2(0.4, 0.7), 1.3, 0.35),
    };
    Sun {
        direction: direction.normalize(),
        length,
        strength,
    }
}

/// True when `town` buried someone within the last [`MOURNING_DAYS`] days of `today`.
pub fn recent_funeral<'a>(
    events: impl Iterator<Item = &'a strata_sim::campaign::Event>,
    town: usize,
    today: u32,
) -> bool {
    events.into_iter().any(|e| {
        e.kind == strata_sim::campaign::EventKind::Funeral
            && e.town == Some(town)
            && e.day <= today
            && today - e.day < MOURNING_DAYS
    })
}

pub struct Atmosphere {
    sheet: Texture2D,
    books: BTreeMap<String, Book>,
}

impl Atmosphere {
    pub fn new() -> Self {
        let sheet = Texture2D::from_file_with_format(SHEET, Some(ImageFormat::Png));
        sheet.set_filter(FilterMode::Nearest);
        Self {
            sheet,
            books: load_books(),
        }
    }

    /// Colour multiplier of the current season for `demo`'s calendar.
    pub fn tone(&self, demo: &ReliefView<'_>) -> [f32; 3] {
        season_tone(Season::at(demo.world.calendar().month))
    }

    /// Draws surf foam and flipbook effects. The pixel material must be active.
    pub fn draw(
        &self,
        scene: &Scene,
        island: &Island,
        demo: &ReliefView<'_>,
        right: Vec3,
        up: Vec3,
    ) {
        self.draw_foam(scene, demo.time);
        let mut effects = blank(Some(&self.sheet));
        let mut put = |name: &str, local: Vec2, lift: f32, size: f32| {
            if let Some(book) = self.books.get(name) {
                let at = scene.point(local) + Vec3::Y * lift;
                let phase = (local.x * 0.37 + local.y * 0.23) % 1.0;
                card(
                    &mut effects,
                    &self.sheet,
                    book.frame(demo.time + phase),
                    at,
                    right,
                    up,
                    size,
                    false,
                );
            }
        };
        for house in &island.layout().buildings {
            if house.chimney {
                put(
                    "chimney-smoke",
                    vec2(house.x + 0.5, house.y + 0.5),
                    0.9,
                    1.3,
                );
            }
        }
        for point in &island.layout().emitters.splash {
            put("splash", Vec2::from(*point), 0.0, 1.2);
        }
        for point in &island.layout().emitters.ash {
            put("ashfall", Vec2::from(*point), 0.6, 1.8);
        }
        let season = Season::at(demo.world.calendar().month);
        for site in &scene.towns {
            for (name, offset, lift, size) in harvest_effects(season) {
                put(name, *site + offset, lift, size);
            }
        }
        if let Some(campaign) = demo.world.campaign() {
            for (town, site) in scene.towns.iter().enumerate() {
                for (name, offset, lift, size) in town_effects(town_mood(campaign, town)) {
                    put(name, *site + offset, lift, size);
                }
                let watch = campaign.flood_watch(town);
                for (name, offset, lift, size) in flood_effects(
                    watch.is_some_and(|w| w.urgent),
                    watch.is_some_and(|w| w.dikes),
                ) {
                    put(name, *site + offset, lift, size);
                }
                for (name, offset, lift, size) in crisis_effects(campaign.crisis_months(town)) {
                    put(name, *site + offset, lift, size);
                }
                if any_pact(town, scene.towns.len(), |a, b| campaign.has_pact(a, b)) {
                    put("pact-seal", *site + vec2(-1.8, 1.4), 0.6, 1.2);
                }
                if let Some(watch) = campaign.epidemic_watch(town) {
                    for (name, offset, lift, size) in
                        epidemic_effects(watch.started, watch.sick, watch.quarantine)
                    {
                        put(name, *site + offset, lift, size);
                    }
                }
                if let Some(watch) = campaign.volcano_watch(town) {
                    for (name, offset, lift, size) in volcano_effects(watch.urgent, watch.evacuated)
                    {
                        put(name, *site + offset, lift, size);
                    }
                }
                if let Some(watch) = campaign.fire_watch(town) {
                    for (name, offset, lift, size) in fire_effects(watch.urgent, watch.firebreak) {
                        put(name, *site + offset, lift, size);
                    }
                }
                if campaign.soil(town) < 0 {
                    put("ashfall", *site + vec2(0.0, -1.0), 0.6, 1.8);
                }
                if let Some(report) = campaign.food_report(town) {
                    let days =
                        store_days(demo.world.towns()[town].grain as u64, report.demand as u64);
                    if spoiling(days) {
                        put("rot-spores", *site + vec2(1.4, 1.9), 0.0, 0.9);
                    }
                }
                if recent_funeral(campaign.events().rev(), town, campaign.day()) {
                    put("mourning-candle", *site + vec2(-1.2, -1.6), 0.0, 0.9);
                }
                if campaign.seat(town).is_some() {
                    put("banner-wave", *site + vec2(1.7, -1.3), 0.0, 1.6);
                }
            }
        }
        draw_mesh(&effects);
    }

    fn draw_foam(&self, scene: &Scene, time: f32) {
        let mut foam = blank(None);
        let [width, depth] = [scene.size.x as i32, scene.size.y as i32];
        for edge in shore_edges(width, depth, |x, y| scene.is_land(x, y)) {
            let (x, y) = (edge.x as f32, edge.y as f32);
            let along = if edge.side % 2 == 0 { x } else { y };
            let alpha = foam_alpha(time, along);
            let (a, b) = match edge.side {
                0 => ((x, y), (x + 1.0, y)),
                1 => ((x + 1.0, y), (x + 1.0, y + 1.0)),
                2 => ((x, y + 1.0), (x + 1.0, y + 1.0)),
                _ => ((x, y), (x, y + 1.0)),
            };
            let inward = match edge.side {
                0 => vec2(0.0, FOAM_WIDTH),
                1 => vec2(-FOAM_WIDTH, 0.0),
                2 => vec2(0.0, -FOAM_WIDTH),
                _ => vec2(FOAM_WIDTH, 0.0),
            };
            let corner = |p: Vec2| {
                let q = p - scene.size * 0.5;
                vec3(q.x, FOAM_LIFT, q.y)
            };
            let (p0, p1) = (vec2(a.0, a.1), vec2(b.0, b.1));
            quad(
                &mut foam,
                [
                    corner(p0),
                    corner(p1),
                    corner(p1 + inward),
                    corner(p0 + inward),
                ],
                [Vec2::ZERO; 4],
                Color::new(0.93, 0.97, 0.95, alpha),
            );
        }
        draw_mesh(&foam);
    }
}

/// True when `town` holds a pact with any other of the `count` towns.
fn any_pact(town: usize, count: usize, has_pact: impl Fn(usize, usize) -> bool) -> bool {
    (0..count).any(|other| other != town && has_pact(town, other))
}

fn town_mood(campaign: &Campaign, town: usize) -> Mood {
    let at_war = campaign.rebellion(town).is_some()
        || campaign
            .wars()
            .iter()
            .any(|war| war.attacker == town || war.defender == town);
    mood(campaign.unrest(town), at_war)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seasons_differ_and_winter_is_the_coldest() {
        let tones = [
            Season::Spring,
            Season::Summer,
            Season::Harvest,
            Season::Winter,
        ]
        .map(season_tone);
        for (i, a) in tones.iter().enumerate() {
            for b in &tones[i + 1..] {
                assert_ne!(a, b);
            }
        }
        let winter = season_tone(Season::Winter);
        assert!(winter[2] > winter[0], "winter leans blue");
        assert!(
            season_tone(Season::Harvest)[0] > season_tone(Season::Harvest)[2],
            "harvest leans warm"
        );
    }

    #[test]
    fn shore_edges_find_each_sea_side_facing_land() {
        // A single land cell in the middle of a 3x3 map has four sea neighbours.
        let edges = shore_edges(3, 3, |x, y| (x, y) == (1, 1));
        assert_eq!(edges.len(), 4);
        assert!(edges.contains(&Shore {
            x: 1,
            y: 0,
            side: 2
        }));
        assert!(edges.contains(&Shore {
            x: 0,
            y: 1,
            side: 1
        }));
        assert!(edges.contains(&Shore {
            x: 2,
            y: 1,
            side: 3
        }));
        assert!(edges.contains(&Shore {
            x: 1,
            y: 2,
            side: 0
        }));
        assert!(shore_edges(3, 3, |_, _| false).is_empty());
        assert!(shore_edges(3, 3, |_, _| true).is_empty());
    }

    #[test]
    fn foam_breathes_inside_the_open_unit_interval() {
        for n in 0..400 {
            let alpha = foam_alpha(n as f32 * 0.07, n as f32 * 0.31);
            assert!((0.1..=0.65).contains(&alpha), "{alpha}");
        }
    }

    #[test]
    fn moods_follow_unrest_and_war() {
        assert_eq!(mood(0, false), Mood::Calm);
        assert_eq!(mood(PROTEST_AT - 1, false), Mood::Calm);
        assert_eq!(mood(PROTEST_AT, false), Mood::Protest);
        assert_eq!(mood(RIOT_AT, false), Mood::Riot);
        assert_eq!(mood(0, true), Mood::War);
        assert_eq!(mood(RIOT_AT, true), Mood::War);
        assert!(town_effects(Mood::Calm).is_empty());
        assert!(town_effects(Mood::Riot).iter().any(|e| e.0 == "riot-fire"));
        assert!(town_effects(Mood::War).iter().any(|e| e.0 == "clash-spark"));
    }

    #[test]
    fn floods_and_crises_place_known_flipbooks() {
        assert!(flood_effects(false, false).is_empty());
        assert!(
            flood_effects(true, true).len() < flood_effects(true, false).len(),
            "dikes hold the water back"
        );
        assert!(crisis_effects(MIGRATION_AFTER - 1).is_empty());
        assert_eq!(crisis_effects(MIGRATION_AFTER).len(), 1);
        let books = load_books();
        for (name, ..) in flood_effects(true, false)
            .into_iter()
            .chain(crisis_effects(MIGRATION_AFTER))
        {
            assert!(books.contains_key(name), "missing flipbook {name}");
        }
    }

    #[test]
    fn migration_threshold_matches_the_rules() {
        let rules: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/world/migration.json")).unwrap();
        assert_eq!(rules["crisisMonths"].as_u64(), Some(MIGRATION_AFTER as u64));
    }

    #[test]
    fn a_pact_with_any_other_town_counts() {
        assert!(any_pact(1, 5, |a, b| (a, b) == (1, 3)));
        assert!(!any_pact(1, 5, |_, _| false));
        assert!(
            !any_pact(2, 5, |a, b| a == b),
            "a town has no pact with itself"
        );
    }

    #[test]
    fn thresholds_match_the_unrest_rules() {
        let rules: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/world/unrest.json")).unwrap();
        assert_eq!(rules["protestAt"].as_u64(), Some(PROTEST_AT as u64));
        assert_eq!(rules["riotAt"].as_u64(), Some(RIOT_AT as u64));
    }

    #[test]
    fn every_effect_in_a_placement_is_a_packed_flipbook() {
        let books = load_books();
        for mood in [Mood::Calm, Mood::Protest, Mood::Riot, Mood::War] {
            for (name, ..) in town_effects(mood) {
                assert!(books.contains_key(name), "missing flipbook {name}");
            }
        }
        for name in [
            "chimney-smoke",
            "splash",
            "ashfall",
            "banner-wave",
            "pact-seal",
        ] {
            assert!(books.contains_key(name), "missing flipbook {name}");
        }
    }

    #[test]
    fn a_flipbook_wraps_around_its_frames() {
        let book = &load_books()["riot-fire"];
        assert_eq!(book.frames.len(), 6);
        assert_eq!(book.frame(0.0), book.frames[0]);
        assert_eq!(book.frame(6.0 / book.fps), book.frames[0]);
        assert_eq!(book.frame(1.5 / book.fps), book.frames[1]);
    }

    #[test]
    fn snow_skips_water_streets_and_fields_and_piles_on_rock() {
        for bare in [
            "water_coastal_origins_deep-a_base",
            "terrain_coastal_origins_beach-a_base",
            "terrain_riverine_village_road-cross_intact",
            "terrain_farmland_village_fertile-a_base",
        ] {
            assert_eq!(snow_cover(bare), None, "{bare}");
        }
        let meadow = snow_cover("terrain_woodland_origins_meadow-a_base").unwrap();
        let rock = snow_cover("terrain_highland_origins_scree-a_base").unwrap();
        assert!(rock > meadow && meadow > 0.0);
    }

    #[test]
    fn shadows_are_long_at_the_ends_of_the_day_and_faint_at_night() {
        use crate::daylight::Phase;
        let [dawn, noon, sunset, night] = Phase::ALL.map(sun);
        assert!(dawn.length > noon.length && sunset.length > noon.length);
        assert!(night.strength < noon.strength);
        assert!(dawn.direction.x < 0.0 && sunset.direction.x > 0.0);
        for s in [dawn, noon, sunset, night] {
            assert!((s.direction.length() - 1.0).abs() < 1e-4);
        }
    }

    #[test]
    fn a_candle_burns_for_three_days_after_a_funeral_in_that_town() {
        use strata_sim::campaign::{Event, EventKind};
        let funeral = |day, town| Event {
            id: 0,
            day,
            kind: EventKind::Funeral,
            town: Some(town),
            actors: vec![],
            cause: None,
            text: String::new(),
        };
        let events = [funeral(10, 2)];
        assert!(recent_funeral(events.iter(), 2, 10));
        assert!(recent_funeral(events.iter(), 2, 12));
        assert!(!recent_funeral(events.iter(), 2, 13));
        assert!(!recent_funeral(events.iter(), 1, 10));
        assert!(!recent_funeral(events.iter(), 2, 9));
    }

    #[test]
    fn stores_rot_only_past_the_keep_limit_and_it_matches_the_rules() {
        let rules: serde_json::Value =
            serde_json::from_str(include_str!("../../../../data/world/spoilage.json")).unwrap();
        assert_eq!(rules["keepDays"].as_u64(), Some(KEEP_DAYS as u64));
        assert!(!spoiling(store_days(180 * 50, 50)));
        assert!(spoiling(store_days(181 * 50, 50)));
        assert_eq!(store_days(1000, 0), 1000);
    }

    #[test]
    fn spoilage_and_funeral_flipbooks_exist() {
        let books = load_books();
        for name in ["rot-spores", "grain-pour", "mourning-candle"] {
            assert!(books.contains_key(name), "missing flipbook {name}");
        }
    }

    #[test]
    fn grain_is_poured_only_at_harvest_and_the_flipbook_exists() {
        for season in [Season::Spring, Season::Summer, Season::Winter] {
            assert!(harvest_effects(season).is_empty());
        }
        let books = load_books();
        let placed = harvest_effects(Season::Harvest);
        assert_eq!(placed.len(), 1);
        assert!(books.contains_key(placed[0].0));
    }

    #[test]
    fn outbreaks_and_eruptions_place_known_flipbooks() {
        assert!(epidemic_effects(false, 0, false).is_empty());
        assert!(epidemic_effects(true, 0, false).is_empty());
        assert_eq!(epidemic_effects(true, 3, false).len(), 1);
        assert_eq!(epidemic_effects(true, 3, true).len(), 2);
        assert_eq!(volcano_effects(false, false).len(), 1);
        assert!(volcano_effects(true, true).len() > volcano_effects(true, false).len());
        let books = load_books();
        for (name, ..) in epidemic_effects(true, 3, true)
            .into_iter()
            .chain(volcano_effects(false, false))
            .chain(volcano_effects(true, true))
        {
            assert!(books.contains_key(name), "missing flipbook {name}");
        }
    }

    #[test]
    fn fires_place_known_flipbooks_and_a_firebreak_shrinks_the_blaze() {
        assert_eq!(fire_effects(false, false).len(), 1);
        let (open, cut) = (fire_effects(true, false), fire_effects(true, true));
        assert_eq!(open.len(), cut.len());
        let size = |placed: &[Placement]| placed.iter().find(|p| p.0 == "wildfire").unwrap().3;
        assert!(size(&cut) < size(&open));
        let books = load_books();
        for (name, ..) in open.into_iter().chain(fire_effects(false, false)) {
            assert!(books.contains_key(name), "missing flipbook {name}");
        }
    }
}
