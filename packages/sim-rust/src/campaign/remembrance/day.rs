//! The day itself: it is told at home, those who hold it come, and what it has become is settled.
//! What will happen is worked out first (`will_keep`), without touching anything, so that whoever asks
//! the evening before is told what the town then does, unless somebody dies or moves in between.
use super::*;

const SOCIAL: usize = 2;
const FAMILY: usize = 2;
const LOYALTY: usize = 7;
/// How many others somebody thinks something of; `people.rs` lets one go to make room for another.
const KNOWN: usize = 8;
/// What the day is to those who come (`Campaign::psyche_tone`): it hurts, or it is a feast.
const MOURNED: i8 = 1;
const FEAST: i8 = 2;

/// How a town keeps one of its days on one date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keeping {
    /// The day as it is once kept.
    pub day: KeptDay,
    /// Everybody who comes, in ascending id: nobody the time it ends.
    pub parts: Vec<(usize, DayPart)>,
    /// Whoever tells the story: of those who hold it most firmly, the eldest.
    pub leader: Option<usize>,
    /// It turns into a feast.
    pub turns: bool,
    /// Too few hold it: this is the last time.
    pub ends: bool,
    /// Those who come and lived it.
    pub lived: u32,
    /// Who hears it, from whom and how firmly they take it.
    told: Vec<(usize, usize, u8)>,
}

impl Keeping {
    pub fn part(&self, person: usize) -> Option<DayPart> {
        let place = self.parts.binary_search_by_key(&person, |&(id, _)| id);
        place.ok().map(|place| self.parts[place].1)
    }
}

impl Campaign {
    /// Every day: the towns that keep it today do.
    pub(in super::super) fn keep_days(&mut self, world: &World) {
        if !self.remembrance.on {
            return;
        }
        self.remembrance.today.clear();
        // From the last, as keeping one can take it out.
        for place in (0..self.remembrance.days.len()).rev() {
            if self.remembrance.days[place].falls_on(self.day) {
                self.keep_day(world, place);
            }
        }
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            self.let_a_year_pass(world);
        }
    }

    /// What was told is a little fainter each year, wherever they live. What is let go stays in the list
    /// with no strength: it is not told to them again.
    pub(super) fn let_a_year_pass(&mut self, world: &World) {
        let gone = |id: &usize| world.people[*id].died.is_some();
        self.remembrance.held.retain(|id, _| !gone(id));
        for held in self.remembrance.held.values_mut().flatten() {
            if !held.lived {
                held.strength = held.strength.saturating_sub(rules().told.fade);
            }
        }
    }

    /// How a town would keep this day the next time it comes after today, as things stand.
    pub fn will_keep(&self, world: &World, day: &KeptDay) -> Keeping {
        self.keeping(world, day, self.day + self.days_to(day))
    }

    /// On that date, with the ages people have by then.
    fn keeping(&self, world: &World, day: &KeptDay, date: u32) -> Keeping {
        let month = date / DAYS_PER_MONTH;
        let rule = rules();
        let living = world.living.iter().copied();
        let here: Vec<usize> = living
            .filter(|&id| {
                let person = &world.people[id];
                person.town == day.town && person.age(month) >= rule.holds.from_age
            })
            .collect();
        let holds = |id: usize| self.held_of(id, day.event);
        let told = self.who_hears(world, &here, day.event, month);
        let firm = rule.day.firm;
        let hears = |id: usize| {
            let place = told.binary_search_by_key(&id, |&(id, _, _)| id).ok()?;
            Some(told[place].2)
        };
        let come: Vec<(usize, Option<Held>, u8)> = here
            .iter()
            .filter_map(|&id| {
                let held = holds(id);
                let strength = held.map(|held| held.strength).or_else(|| hears(id))?;
                (strength >= firm).then_some((id, held, strength))
            })
            .collect();
        let lived = come
            .iter()
            .filter(|(_, held, _)| held.is_some_and(|held| held.lived));
        let lived = lived.count() as u32;
        let share = |part: u32, of: usize| part * 1_000 / of.max(1) as u32;
        let ends = come.is_empty() || share(come.len() as u32, here.len()) < rule.ends.held_below;
        let turns = !ends && !day.feast && share(lived, come.len()) < rule.feast.lived_below;
        let feast = day.feast || turns;
        let leader = come.iter().max_by_key(|&&(id, _, strength)| {
            let born = std::cmp::Reverse(self.lives[id].born_day);
            (strength, born, std::cmp::Reverse(id))
        });
        let leader = leader.map(|&(id, _, _)| id);
        let part = |id: usize| match holds(id) {
            Some(held) if held.lived && held.loss && !feast => Some(DayPart::Mourns),
            Some(held) if held.strength >= firm => Some(DayPart::Attends),
            // Whoever is told goes along with those who told them.
            _ if hears(id).is_some() => Some(DayPart::Hears),
            _ if feast => Some(DayPart::Attends),
            _ => None,
        };
        let parts = here.iter().filter(|_| !ends);
        let parts = parts.filter_map(|&id| Some((id, part(id)?)));
        Keeping {
            parts: parts.collect(),
            day: KeptDay {
                feast,
                times: day.times + u32::from(!ends),
                ..day.clone()
            },
            leader,
            turns,
            ends,
            lived,
            told: if ends { Vec::new() } else { told },
        }
    }

    fn keep_day(&mut self, world: &World, place: usize) {
        let rule = rules();
        let before = self.remembrance.days[place].clone();
        let mut kept = self.keeping(world, &before, self.day);
        let text = words(world, &before, &kept);
        // What happened leads to the day, and the day to its end.
        let cause = before.last.filter(|_| kept.ends).unwrap_or(before.event);
        let who: Vec<usize> = kept.leader.into_iter().collect();
        let kind = EventKind::Remembrance;
        let told = self.event_add(kind, Some(before.town), &who, Some(cause), text);
        kept.day.last = Some(told);
        let times = kept.day.times;
        let worth_telling =
            kept.ends || kept.turns || times == 1 || times.is_multiple_of(rule.day.told_every);
        if !worth_telling {
            self.remembrance.routine.push(told);
        }
        if kept.ends {
            self.forget_day(world, place);
            self.remembrance.totals.ended += 1;
        } else {
            for &(id, teller, strength) in &kept.told {
                let from = Some(teller);
                let event = before.event;
                self.hold(
                    world,
                    id,
                    Held {
                        event,
                        lived: false,
                        loss: false,
                        from,
                        strength,
                    },
                );
            }
            let feast = kept.day.feast;
            let company = [rule.day.company, rule.feast.company][usize::from(feast)];
            for &(id, _) in &kept.parts {
                let need = &mut self.lives[id].needs[SOCIAL];
                *need = need.saturating_add(company);
            }
            let mourners = kept.parts.iter();
            let mourners = mourners.filter(|(_, part)| *part == DayPart::Mourns);
            let mourners: Vec<usize> = mourners.map(|&(id, _)| id).collect();
            self.mourn_together(&mourners);
            self.feel_the_day(told, &kept, mourners);
            let totals = &mut self.remembrance.totals;
            totals.told += kept.told.len() as u32;
            totals.kept += 1;
            totals.feasts += u32::from(kept.turns);
            self.remembrance.days[place] = kept.day.clone();
        }
        self.remembrance.today.push(kept);
    }

    /// Whom the day moves, and how (`data/people/psyche.json`): at a feast everybody who comes; before
    /// that, those who lost somebody and, more faintly, the others who lived it.
    fn feel_the_day(&mut self, told: usize, kept: &Keeping, mourners: Vec<usize>) {
        let come = kept.parts.iter().map(|&(id, _)| id);
        if kept.day.feast {
            self.psyche_tone(told, FEAST);
            self.psyche_befell(told, come.collect());
            return;
        }
        let event = kept.day.event;
        let others = come.filter(|id| mourners.binary_search(id).is_err());
        let others = others.filter(|&id| self.held_of(id, event).is_some_and(|held| held.lived));
        let others = others.collect();
        self.psyche_tone(told, MOURNED);
        self.psyche_between(told, mourners, others);
    }

    /// What somebody holds, if they have not let it go.
    pub(super) fn held_of(&self, person: usize, event: usize) -> Option<Held> {
        let list = self.remembrance.held.get(&person)?;
        let held = list.iter().copied().find(|held| held.event == event);
        held.filter(|held| held.strength >= rules().told.least)
    }

    /// Each child who has never heard it hears it from whoever holds it most firmly at home.
    fn who_hears(
        &self,
        world: &World,
        here: &[usize],
        event: usize,
        month: u32,
    ) -> Vec<(usize, usize, u8)> {
        let rule = &rules().told;
        let hears = here.iter().filter_map(|&id| {
            let knew = self.remembrance.held.get(&id);
            let knew = knew.is_some_and(|list| list.iter().any(|held| held.event == event));
            if knew || world.people[id].age(month) > rule.until_age {
                return None;
            }
            let home = self.homes[self.lives[id].household].members.iter();
            let tellers = home.filter(|&&other| other != id);
            let tellers = tellers.filter_map(|&other| Some((other, self.held_of(other, event)?)));
            let (teller, held) =
                tellers.max_by_key(|(other, held)| (held.strength, std::cmp::Reverse(*other)))?;
            let values = &self.lives[id].values;
            let cares = u32::from(values[FAMILY]) + u32::from(values[LOYALTY]);
            let firm = u32::from(held.strength);
            // Never more firmly than whoever told it.
            let strength = (firm * rule.percent / 100 * (500 + 5 * cares) / 1_000).min(firm) as u8;
            (strength >= rule.least).then_some((id, teller, strength))
        });
        hears.collect()
    }

    /// Those who lost somebody to the same thing warm to each other for some months: each thinks better of a
    /// few of the others, first those they know best. Nobody is forgotten to make room for it.
    fn mourn_together(&mut self, mourners: &[usize]) {
        let rule = &rules().day;
        for &id in mourners {
            let known = &self.lives[id].opinions;
            let mut near: Vec<(std::cmp::Reverse<i8>, usize)> = known
                .iter()
                .filter(|(other, opinion)| {
                    *opinion < rule.bond_to && mourners.binary_search(other).is_ok()
                })
                .map(|&(other, opinion)| (std::cmp::Reverse(opinion), other))
                .collect();
            near.sort_unstable();
            near.truncate(rule.mates);
            let room = (rule.mates - near.len()).min(KNOWN.saturating_sub(known.len()));
            let place = mourners.partition_point(|&other| other <= id);
            let around = mourners[place..].iter().chain(&mourners[..place]);
            let strangers = around
                .filter(|&&other| other != id && known.iter().all(|&(person, _)| person != other));
            let strangers: Vec<usize> = strangers.copied().take(room).collect();
            for other in near.into_iter().map(|(_, other)| other).chain(strangers) {
                let now = self.opinion_of(id, other);
                self.move_opinion(id, other, rule.bond.min(rule.bond_to.saturating_sub(now)));
            }
        }
    }
}

/// What the chronicle says of it.
fn words(world: &World, before: &KeptDay, kept: &Keeping) -> String {
    let name = TOWN_NAMES[before.town];
    let (title, of_title, it) = (before.title(), before.of_title(), before.kind.pronoun());
    let Some(leader) = kept.leader else {
        return format!("Nadie recuerda ya {title} en {name}: el día pasa como otro cualquiera.");
    };
    let who = world.people[leader].name(leader);
    if kept.ends {
        return format!("Casi nadie recuerda ya {title} en {name}, y el día pasa como otro cualquiera. {who} es de los últimos que {it} tienen presente.");
    }
    let come = match kept.parts.len() - 1 {
        0 => format!("acude {who}, y nadie más"),
        1 => format!("acuden {who} y 1 vecino más"),
        many => format!("acuden {who} y {many} vecinos más"),
    };
    let left = match kept.lived {
        0 => format!("ya no queda nadie que {it} viviera"),
        1 => format!("queda 1 que {it} vivió"),
        many => format!("quedan {many} que {it} vivieron"),
    };
    if kept.turns {
        format!("{name} hace fiesta por haber salido {of_title}: {left}. {who} cuenta la historia.")
    } else if before.feast {
        format!("Fiesta en {name} por haber salido {of_title}: {come}.")
    } else if before.times == 0 {
        format!("{name} guarda por primera vez el día {of_title}: {come}.")
    } else {
        format!("{name} recuerda {title}: {come}.")
    }
}
