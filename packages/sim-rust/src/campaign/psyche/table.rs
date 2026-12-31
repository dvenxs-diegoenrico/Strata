//! What a town's table for the hungry stirs (`customs/`), in each as what they are to it: who begins
//! one, who eats, who keeps it, who pays. Customs do not know of it: they are read here, once a day.
//! A usual year is felt and not remembered, but by who eats: hunger is real each time.
use super::anniversary::Remembered;
use super::*;

const KIND: EventKind = EventKind::Custom;
/// What there is to feel of it, as its event is told (`Psyche::tones`), once for each part of it.
const BEGUN: i8 = 1;
const FED: i8 = 2;
const LAID: i8 = 3;
const TAKEN_ON: i8 = 4;
const MISSED: i8 = -1;
const LEFT: i8 = -2;

/// Those of an event that feel one thing of it.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Part {
    tone: i8,
    pub(super) people: Vec<usize>,
    pub(super) others: Vec<usize>,
}

/// What people thought of others before the tables of a day, and the first event there could be of one.
#[derive(Default)]
pub(in super::super) struct Thought {
    from: usize,
    of: BTreeMap<usize, Vec<(usize, i8)>>,
}

impl Campaign {
    /// What the people of the towns with a table today think, before it is laid. Nothing with the
    /// layer off.
    pub(in super::super) fn thought_before_tables(&self, world: &World) -> Thought {
        let mut thought = Thought {
            from: self.events.len(),
            of: BTreeMap::new(),
        };
        if !self.psyche.on {
            return thought;
        }
        for town in 0..self.town_count {
            let mut customs = self.customs(town);
            // A whole year to the next time: it is today.
            if customs.any(|custom| self.days_to_table(custom) == DAYS_PER_YEAR) {
                let all = world.residents(town);
                thought
                    .of
                    .extend(all.map(|id| (id, self.lives[id].opinions.clone())));
            }
        }
        thought
    }

    /// Whoever has eaten thinks of the keeper what customs have made them think: the table is why,
    /// and judging it moves nothing more. Of a keeper with several tables that day, each is why of an
    /// equal part, the first of what is odd. Call it right after the tables.
    pub(in super::super) fn psyche_fed(&mut self, thought: Thought) {
        if !self.psyche.on {
            return;
        }
        // By who ate and at whose table.
        let mut fed: BTreeMap<(usize, usize), Vec<usize>> = BTreeMap::new();
        for event in thought.from..self.events.len() {
            let Some(table) = self.table_of(event) else {
                continue;
            };
            for &id in &table.eats {
                let of = fed.entry((id, table.custom.keeper)).or_default();
                of.push(event);
            }
        }
        for ((id, keeper), events) in fed {
            let known = thought.of.get(&id).into_iter().flatten();
            let before = known.into_iter().find(|(peer, _)| *peer == keeper);
            let before = before.map_or(0, |&(_, opinion)| opinion);
            let now = self.opinion(id, keeper).unwrap_or(0);
            let mut change = now.saturating_sub(before);
            let mut left = events.len() as i8;
            for event in events {
                let part = change / left + (change % left).signum();
                (change, left) = (change - part, left - 1);
                match part {
                    0 => _ = self.psyche.opined.insert((event, id)),
                    part => self.psyche_opined(id, keeper, event, part),
                }
            }
        }
    }

    /// The parts of an event of a custom that somebody feels, each to be judged by itself; nothing
    /// for any other event, nor for one that ends because nobody goes on with it.
    pub(super) fn parts_of_custom(&mut self, world: &World, event: usize) -> Vec<Part> {
        let told = &self.events[event];
        if told.kind != KIND {
            return Vec::new();
        }
        // The day is that of a hunger, and wears off by the years a table has been laid.
        let (parts, since, before) = match self.table_of(event) {
            Some(table) => (
                self.parts_of_table(world, table),
                table.custom.since,
                table.custom.times.saturating_sub(1),
            ),
            None => (self.parts_of_beginning(told), told.day, 0),
        };
        let day = Remembered {
            kind: Calamity::Hunger,
            year: since / DAYS_PER_YEAR + 1,
            before,
            hears: Vec::new(),
        };
        self.psyche.days.insert(event, day);
        parts
    }

    /// The founder, and whoever went hungry if it was somebody else.
    fn parts_of_beginning(&self, told: &Event) -> Vec<Part> {
        let Some(&founder) = told.actors.first() else {
            return Vec::new();
        };
        let hungry = told
            .cause
            .and_then(|cause| self.events[cause].actors.first());
        let others = hungry.copied().filter(|&id| id != founder);
        vec![Part {
            tone: BEGUN,
            people: vec![founder],
            others: others.into_iter().collect(),
        }]
    }

    /// Each in one part only: who eats, then who keeps it, then who pays.
    pub(super) fn parts_of_table(&self, world: &World, table: &Table) -> Vec<Part> {
        let keeper = table.custom.keeper;
        if table.ends && !table.missed {
            return Vec::new();
        }
        let paid: Vec<usize> = if table.ends {
            let ever = table.custom.homes.iter().filter(|(_, years)| *years > 0);
            ever.map(|&(home, _)| home).collect()
        } else {
            table.pays.iter().map(|&(home, _)| home).collect()
        };
        let month = self.day / DAYS_PER_MONTH;
        let payers = paid.iter().flat_map(|&home| &self.homes[home].members);
        let payers = payers.copied().filter(|&id| {
            let person = &world.people[id];
            id != keeper
                && person.town == table.custom.town
                && person.age(month) >= 16
                && !table.eats.contains(&id)
        });
        let payers: Vec<usize> = payers.collect();
        // The keeper owes their own bread to nobody.
        let (at_theirs, fed): (Vec<usize>, Vec<usize>) =
            table.eats.iter().partition(|&&id| id == keeper);
        let keeps = if at_theirs.is_empty() {
            vec![keeper]
        } else {
            Vec::new()
        };
        let part = |tone, people, others| Part {
            tone,
            people,
            others,
        };
        let parts = if table.ends {
            vec![part(LEFT, keeps, payers)]
        } else if table.handed_on {
            // Also in a year without bread: it is theirs from today.
            vec![
                part(FED, fed, at_theirs),
                part(TAKEN_ON, keeps, Vec::new()),
                part(LAID, Vec::new(), payers),
            ]
        } else if table.missed {
            vec![part(MISSED, keeps, Vec::new())]
        } else {
            vec![part(FED, fed, at_theirs), part(LAID, keeps, payers)]
        };
        let somebody = |part: &Part| !part.people.is_empty() || !part.others.is_empty();
        parts.into_iter().filter(somebody).collect()
    }

    /// The event is, from now on, this part of it.
    pub(super) fn turn_to_part(&mut self, event: usize, part: Part) {
        self.psyche_tone(event, part.tone);
        self.psyche_between(event, part.people, part.others);
    }
}
