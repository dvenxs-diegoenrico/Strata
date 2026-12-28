//! The letters ladder (DESIGN §9.1, `data/world/letters.json`): how an island learns to keep words
//! outside its people's heads, and what changes once some of them read.
//!
//! The data lays new letters techniques over `discoveries.json` (tallies, seals, alphabet,
//! parchment, archive, paper; gazettes and schooling for all with the later eras) and edits a few
//! existing ones (writing needs seals, schools need the alphabet, printing needs paper). Every
//! person reads or does not: a child learns at `comingOfAge` with the town's schooling, and an
//! adult who studies may learn late. Readers raise the letters field; once a town writes, the
//! upper ranks of the lettered trades need a reader; records slow the forgetting of every field
//! and burn with the town; gazettes let readers check a false tale.
//!
//! All of it acts only in games with the letters-ladder rules (save flag): the base rules, and
//! every older save, never see it.
use super::*;
use std::collections::BTreeSet;

pub(super) const DATA: &str = include_str!("../../../../../data/world/letters.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct RawLadder {
    #[serde(default)]
    note: String,
    readers_permille: u32,
    coming_of_age: u32,
    parent_permille: u32,
    study_permille: u32,
    max_schooling_permille: u32,
    rank_gate: RawGate,
    archive_burn_percent: u32,
    milestones_permille: Vec<u32>,
    techniques: Vec<RawTechnique>,
    changes: Vec<RawChange>,
    health: Health,
}

/// What reading does for health, with the learned-health rules (`CampaignOptions::learned_health`).
#[derive(Deserialize, Debug, Clone, Copy)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Health {
    /// Medical knowledge a year per adult reader, in thousandths of a point.
    pub reader_medicine_permille: u32,
    /// Share of the under-five risk a reading mother takes away, per mille.
    pub mother_infant_permille: u32,
    /// Share of the childbirth risk a reading mother takes away, per mille.
    pub mother_childbirth_permille: u32,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawGate {
    after: String,
    from_rank: usize,
    tracks: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RawChange {
    id: String,
    #[serde(default)]
    threshold: Option<u32>,
    #[serde(default)]
    requires: Option<Vec<String>>,
    #[serde(default)]
    effects: Option<Effects>,
}

/// Literacy rules of a game with the letters ladder.
#[derive(Debug)]
pub(crate) struct Ladder {
    coming_of_age: u32,
    parent_permille: u64,
    study_permille: u64,
    max_schooling_permille: i64,
    /// The technique after which the gated ranks need a reader, and from which rank.
    gate_after: usize,
    gate_from_rank: usize,
    gate_tracks: Vec<usize>,
    archive_burn_percent: u64,
    milestones: Vec<u32>,
    pub(crate) health: Health,
}

/// Lays the ladder over the base data: new techniques after the others, edits to existing ones,
/// and readers as a source of the letters field.
pub(super) fn lay_over(raw: &mut Raw, text: &str) -> Result<RawLadder, String> {
    let mut ladder: RawLadder = serde_json::from_str(text).map_err(|e| e.to_string())?;
    for change in &ladder.changes {
        let tech = raw
            .techniques
            .iter_mut()
            .find(|t| t.id == change.id)
            .ok_or(format!("letters: no technique {} to change", change.id))?;
        if let Some(threshold) = change.threshold {
            tech.threshold = threshold;
        }
        if let Some(requires) = &change.requires {
            tech.requires.clone_from(requires);
        }
        if let Some(effects) = change.effects {
            tech.effects = effects;
        }
    }
    raw.techniques.append(&mut ladder.techniques);
    let field = raw
        .fields
        .iter_mut()
        .find(|f| f.id == "letters")
        .ok_or("letters: no letters field")?;
    field.sources.push(Source::Readers {
        permille: ladder.readers_permille,
    });
    Ok(ladder)
}

pub(super) fn compile_ladder(
    raw: RawLadder,
    fields: &[Field],
    techniques: &[Technique],
) -> Result<Ladder, String> {
    let _ = (raw.note, raw.readers_permille, fields.len());
    let gate_after = techniques
        .iter()
        .position(|t| t.id == raw.rank_gate.after)
        .ok_or(format!(
            "letters: unknown technique {}",
            raw.rank_gate.after
        ))?;
    let gate_tracks = raw
        .rank_gate
        .tracks
        .iter()
        .map(|t| careers::track_index(t).ok_or(format!("letters: unknown track {t}")))
        .collect::<Result<Vec<_>, _>>()?;
    let ascending = raw.milestones_permille.windows(2).all(|w| w[0] < w[1]);
    if !(2..=RANKS).contains(&raw.rank_gate.from_rank)
        || raw.max_schooling_permille > 1_000
        || raw.parent_permille > 1_000
        || raw.study_permille > 1_000
        || raw.archive_burn_percent > 100
        || raw.coming_of_age == 0
        || !ascending
        || raw.milestones_permille.iter().any(|&m| m == 0 || m > 1_000)
        || raw.health.mother_infant_permille > 1_000
        || raw.health.mother_childbirth_permille > 1_000
    {
        return Err("letters: a rate, rank or milestone out of range".into());
    }
    Ok(Ladder {
        coming_of_age: raw.coming_of_age,
        parent_permille: u64::from(raw.parent_permille),
        study_permille: u64::from(raw.study_permille),
        max_schooling_permille: i64::from(raw.max_schooling_permille),
        gate_after,
        gate_from_rank: raw.rank_gate.from_rank,
        gate_tracks,
        archive_burn_percent: u64::from(raw.archive_burn_percent),
        milestones: raw.milestones_permille,
        health: raw.health,
    })
}

/// Who reads, and the highest literacy milestone each town has announced.
#[derive(Clone, Debug, Default)]
pub(super) struct Literacy {
    readers: BTreeSet<usize>,
    milestone: [usize; MAX_TOWNS],
}

impl Literacy {
    pub(super) fn found_town(&mut self, parent: usize, town: usize) {
        self.milestone[town] = self.milestone[parent];
    }

    pub(super) fn reads(&self, person: usize) -> bool {
        self.readers.contains(&person)
    }
}

/// The readers of a game and what reading does for health, when the learned-health rules are on.
/// Takes the discovery field alone, so the daily health step can hold it beside its people.
pub(crate) fn learned_health(
    discovery: &Option<Box<DiscoveryState>>,
    on: bool,
) -> Option<(&BTreeSet<usize>, Health)> {
    let d = discovery.as_ref().filter(|d| on && d.letters)?;
    Some((&d.literacy.readers, d.rules().ladder.as_ref()?.health))
}

impl Campaign {
    fn ladder(&self) -> Option<&'static Ladder> {
        if self.letters_enabled() {
            self.drules().ladder.as_ref()
        } else {
            None
        }
    }

    #[cfg(test)]
    pub(crate) fn letters_teach(&mut self, person: usize, reads: bool) {
        let readers = &mut self.discovery.as_mut().unwrap().literacy.readers;
        if reads {
            readers.insert(person);
        } else {
            readers.remove(&person);
        }
    }

    /// Whether a person reads (always false without the letters ladder).
    pub fn reads(&self, person: usize) -> bool {
        self.discovery
            .as_ref()
            .is_some_and(|d| d.literacy.readers.contains(&person))
    }

    /// Adults (16 to 64) of a town who read, in permille; `None` without the letters ladder.
    pub fn literacy_permille(&self, world: &World, town: usize) -> Option<u32> {
        self.ladder()?;
        let (mut adults, mut readers) = (0u32, 0u32);
        for &id in &world.living {
            let person = &world.people[id];
            if person.town == town && (16..65).contains(&person.age(world.month)) {
                adults += 1;
                readers += u32::from(self.reads(id));
            }
        }
        Some((readers * 1_000).checked_div(adults).unwrap_or(0))
    }

    /// Adults (16 to 64) of the whole island who read, in permille; `None` without the ladder.
    pub fn island_literacy_permille(&self, world: &World) -> Option<u32> {
        self.ladder()?;
        let (mut adults, mut readers) = (0u32, 0u32);
        for &id in &world.living {
            if (16..65).contains(&world.people[id].age(world.month)) {
                adults += 1;
                readers += u32::from(self.reads(id));
            }
        }
        Some((readers * 1_000).checked_div(adults).unwrap_or(0))
    }

    /// The age at which a child learns to read, or does not; `None` without the ladder.
    pub(crate) fn reading_age(&self) -> Option<u32> {
        self.ladder().map(|ladder| ladder.coming_of_age)
    }

    /// Chance in a thousand that a child of the town learns to read.
    fn schooling(&self, ladder: &Ladder, town: usize) -> u64 {
        self.discovery_effects(town)
            .schooling_permille
            .clamp(0, ladder.max_schooling_permille) as u64
    }

    /// Chance in a thousand that school and home give a child, before their own weeks of learning.
    fn taught(&self, ladder: &Ladder, person: &Person, schooling: u64) -> u64 {
        let at_home = person
            .parents
            .is_some_and(|parents| parents.iter().any(|&parent| self.reads(parent)));
        schooling + u64::from(at_home) * ladder.parent_permille
    }

    /// Whether learning can add to what school and home give this child: there is something to
    /// add to, and room for more.
    pub(crate) fn can_be_taught(&self, world: &World, child: usize) -> bool {
        self.ladder().is_some_and(|ladder| {
            let person = &world.people[child];
            let base = self.taught(ladder, person, self.schooling(ladder, person.town));
            (1..ladder.max_schooling_permille as u64).contains(&base)
        })
    }

    /// The yearly step: who comes of age reading, which adults learn late, and the milestones.
    pub(super) fn yearly_letters(&mut self, world: &mut World) {
        let Some(ladder) = self.ladder() else {
            return;
        };
        let schooling: [u64; MAX_TOWNS] = std::array::from_fn(|t| self.schooling(ladder, t));
        let mut learners = Vec::new();
        for &id in &world.living {
            if self.reads(id) {
                continue;
            }
            let person = &world.people[id];
            let age = person.age(world.month);
            let chance = if age == ladder.coming_of_age {
                let base = self.taught(ladder, person, schooling[person.town]);
                self.schooled(id, base, ladder.max_schooling_permille as u64)
            } else if (16..65).contains(&age)
                && self.lives[id].activity == Activity::Study
                && schooling[person.town] > 0
            {
                ladder.study_permille
            } else {
                continue;
            };
            learners.push((id, chance.min(1_000)));
        }
        let rng = world
            .rng
            .stream("campaign.letters")
            .expect("letters stream");
        let learned: Vec<usize> = learners
            .into_iter()
            .filter(|&(_, chance)| u64::from(roll(rng, 1_000)) < chance)
            .map(|(id, _)| id)
            .collect();
        if let Some(d) = self.discovery.as_mut() {
            d.literacy.readers.extend(learned);
        }
        for town in 0..self.town_count {
            self.announce_literacy(world, ladder, town);
        }
    }

    /// A chronicle line when a town's readers pass a new milestone.
    fn announce_literacy(&mut self, world: &mut World, ladder: &Ladder, town: usize) {
        let permille = self.literacy_permille(world, town).unwrap_or(0);
        let reached = ladder.milestones.iter().filter(|&&m| permille >= m).count();
        let r = self.drules();
        let d = self.discovery.as_mut().expect("discovery layer");
        let before = d.literacy.milestone[town];
        d.literacy.milestone[town] = reached;
        if reached <= before {
            return;
        }
        // The cause is the newest letters technique the town gained.
        let letters = r.fields.iter().position(|f| f.id == "letters");
        let cause = r
            .techniques
            .iter()
            .zip(&d.held)
            .filter(|(t, _)| Some(t.field) == letters)
            .filter_map(|(_, held)| held[town])
            .max();
        let share = ladder.milestones[reached - 1] / 10;
        let text = format!(
            "En {} ya sabe leer el {share} % de los adultos.",
            TOWN_NAMES[town]
        );
        self.event_add(EventKind::Discovery, Some(town), &[], cause, text.clone());
        world.log(text);
    }

    /// Whether the letters ladder keeps a person from this rank: in a town that writes, the
    /// upper ranks of the lettered trades need a reader.
    pub(crate) fn needs_letters(
        &self,
        world: &World,
        person: usize,
        track: usize,
        rank: usize,
    ) -> bool {
        let Some(ladder) = self.ladder() else {
            return false;
        };
        let town = world.people[person].town;
        rank >= ladder.gate_from_rank
            && ladder.gate_tracks.contains(&track)
            && self.holds(town, Need::Technique(ladder.gate_after))
            && !self.reads(person)
    }

    /// Fire reaches a town that keeps records: part of every field's knowledge burns with them.
    pub(crate) fn burn_records(&mut self, world: &mut World, town: usize, fire: usize) {
        let Some(ladder) = self.ladder() else {
            return;
        };
        if self.discovery_effects(town).decay_permille >= 0 || ladder.archive_burn_percent == 0 {
            return;
        }
        let d = self.discovery.as_mut().expect("discovery layer");
        for field in d.knowledge.iter_mut() {
            let k = u64::from(field[town]);
            field[town] = (k - k * ladder.archive_burn_percent / 100) as u32;
        }
        let text = format!(
            "Arden los libros y el archivo de {}: se pierde una parte de lo que el pueblo sabía.",
            TOWN_NAMES[town]
        );
        self.event_add(
            EventKind::Discovery,
            Some(town),
            &[],
            Some(fire),
            text.clone(),
        );
        world.log(text);
    }

    /// Whether a reader checks a false tale against the gazette and does not believe it. No dice:
    /// the same person, tale and day always decide the same way, so the rumor rolls stay as they
    /// were.
    pub(crate) fn checks_tale(&self, town: usize, person: usize, tale: usize) -> bool {
        if self.ladder().is_none() || !self.reads(person) {
            return false;
        }
        let check = self
            .discovery_effects(town)
            .rumor_check_permille
            .clamp(0, 1_000) as u64;
        let mut hasher = crate::hash::Hasher::default();
        hasher.u32(person as u32).u32(tale as u32).u32(self.day);
        u64::from(hasher.digest_parts()[0] % 1_000) < check
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};

    #[test]
    fn the_ladder_keeps_every_base_index_and_settles_prerequisites_first() {
        let (base, ladder) = (rules(), ladder_rules());
        assert!(ladder.techniques.len() > base.techniques.len());
        for (a, b) in base.techniques.iter().zip(&ladder.techniques) {
            assert_eq!(a.id, b.id, "base techniques keep their index");
        }
        assert_eq!(base.order, (0..base.techniques.len()).collect::<Vec<_>>());
        let place = |t: usize| ladder.order.iter().position(|&o| o == t).unwrap();
        for (t, tech) in ladder.techniques.iter().enumerate() {
            for need in &tech.requires {
                if let Need::Technique(p) = *need {
                    assert!(place(p) < place(t), "{} settles after {}", tech.id, p);
                }
            }
        }
        let writing = ladder
            .techniques
            .iter()
            .position(|t| t.id == "letters.writing");
        let seals = ladder
            .techniques
            .iter()
            .position(|t| t.id == "letters.seals");
        assert!(ladder.techniques[writing.unwrap()]
            .requires
            .contains(&Need::Technique(seals.unwrap())));
    }

    #[test]
    fn broken_ladders_are_refused() {
        assert!(compile_with(DATA_BASE, Some(DATA)).is_ok());
        let cases = [
            // Writing needs seals, which then need writing: a loop.
            DATA.replacen(
                "\"requires\": [\"letters.tally\"]",
                "\"requires\": [\"letters.writing\"]",
                1,
            ),
            DATA.replacen("\"id\": \"letters.writing\"", "\"id\": \"letters.nope\"", 1),
            DATA.replacen("\"fromRank\": 4", "\"fromRank\": 9", 1),
            DATA.replacen("\"faith\", \"trade\"", "\"faith\", \"piracy\"", 1),
            DATA.replacen("[100, 250, 500, 750]", "[500, 250]", 1),
            DATA.replacen("\"parentPermille\": 250", "\"parentPermille\": 2000", 1),
        ];
        for bad in cases {
            assert!(compile_with(DATA_BASE, Some(&bad)).is_err());
        }
    }

    const DATA_BASE: &str = include_str!("../../../../../data/world/discoveries.json");

    #[test]
    fn once_a_town_writes_its_upper_lettered_ranks_need_a_reader() {
        let mut world =
            World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, CampaignOptions::GAME);
        for _ in 0..50 * 336 {
            world.advance_day();
        }
        let c = world.campaign().unwrap();
        let ladder = c.ladder().unwrap();
        let faith = careers::track_index("faith").unwrap();
        let craft = careers::track_index("craft").unwrap();
        let writes = |id: usize| c.holds(world.people[id].town, Need::Technique(ladder.gate_after));
        let living = || world.living.iter().copied();
        let unread = living()
            .find(|&id| writes(id) && !c.reads(id))
            .expect("a town that writes still has people who do not read");
        assert!(c.needs_letters(&world, unread, faith, 4));
        assert!(
            !c.needs_letters(&world, unread, faith, 3),
            "lower ranks stay open"
        );
        assert!(
            !c.needs_letters(&world, unread, craft, 6),
            "crafts are learned by hand"
        );
        if let Some(reader) = living().find(|&id| writes(id) && c.reads(id)) {
            assert!(!c.needs_letters(&world, reader, faith, 6));
        }
        let without = CampaignOptions {
            letters: false,
            ..CampaignOptions::GAME
        };
        let world = World::new_seeded_campaign(3, 1_100, Difficulty::Gentle, without);
        let c = world.campaign().unwrap();
        assert!(!c.needs_letters(&world, world.living[0], faith, 6));
    }
}
