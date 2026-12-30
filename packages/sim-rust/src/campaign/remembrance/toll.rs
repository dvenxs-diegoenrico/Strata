//! What a calamity takes, gathered while it lasts, and the day it leaves when it is over.
use super::*;

/// How far back the causes of a death are followed.
const CAUSE_STEPS: usize = 6;

impl Campaign {
    /// A death has been told: if a calamity took them it is counted, under one kind only.
    pub(in super::super) fn note_toll(
        &mut self,
        world: &World,
        dead: usize,
        cause: DeathCause,
        death: usize,
    ) {
        if !self.remembrance.on {
            return;
        }
        let Some((kind, event)) = self.calamity_of(cause, death) else {
            return;
        };
        let near = self.family_left(world, dead);
        let day = self.day;
        let spell = self.spell(world.people[dead].town, kind, event);
        match spell.dead.last_mut() {
            Some((last, count)) if *last == day => *count += 1,
            _ => spell.dead.push((day, 1)),
        }
        spell.last = day;
        spell.bereaved.extend(near);
        spell.bereaved.sort_unstable();
        spell.bereaved.dedup();
    }

    /// Those of their home and their family who are alive, in no order and maybe twice.
    pub(in super::super) fn family_left(&self, world: &World, dead: usize) -> Vec<usize> {
        let mut near: Vec<usize> = self.homes[self.lives[dead].household].members.clone();
        let person = &world.people[dead];
        near.extend(person.partner);
        near.extend(&self.lives[dead].children);
        for parent in person.parents.into_iter().flatten() {
            near.push(parent);
            near.extend(&self.lives[parent].children);
        }
        near.retain(|&id| id != dead && world.people[id].died.is_none());
        near
    }

    /// A disaster has wrecked homes.
    pub(in super::super) fn note_wrecked(&mut self, town: usize, homes: u32, event: usize) {
        if !self.remembrance.on || homes == 0 {
            return;
        }
        let Some(kind) = self.event(event).and_then(|event| of_event(event.kind)) else {
            return;
        };
        let day = self.day;
        let spell = self.spell(town, kind, event);
        spell.homes += homes;
        spell.last = day;
        if homes > spell.blow.1 {
            spell.blow = (day, homes);
        }
    }

    fn spell(&mut self, town: usize, kind: Calamity, event: usize) -> &mut Spell {
        let spells = &mut self.remembrance.spells;
        let open = spells
            .iter()
            .position(|spell| spell.town == town && spell.kind == kind);
        let place = open.unwrap_or_else(|| {
            spells.push(Spell {
                town,
                kind,
                event,
                dead: Vec::new(),
                homes: 0,
                blow: (0, 0),
                last: 0,
                bereaved: Vec::new(),
            });
            spells.len() - 1
        });
        &mut spells[place]
    }

    /// The calamity behind a death, and what tells of it.
    fn calamity_of(&self, cause: DeathCause, death: usize) -> Option<(Calamity, usize)> {
        let mut at = self.event(death)?.cause;
        let direct = at.unwrap_or(death);
        match cause {
            DeathCause::Hunger => return Some((Calamity::Hunger, direct)),
            DeathCause::War => return Some((Calamity::War, direct)),
            // Whatever took whom they could not go on without did not take them.
            DeathCause::Suicide => return None,
            _ => {}
        }
        for _ in 0..CAUSE_STEPS {
            let event = self.event(at?)?;
            if let Some(kind) = of_event(event.kind) {
                return Some((kind, event.id));
            }
            at = event.cause;
        }
        None
    }

    /// Once a month: what has been quiet long enough is over.
    pub(in super::super) fn close_spells(&mut self, world: &World) {
        if !self.remembrance.on {
            return;
        }
        let (day, quiet) = (self.day, rules().spell.quiet_days);
        let spells = std::mem::take(&mut self.remembrance.spells);
        let (over, open): (Vec<_>, Vec<_>) = spells
            .into_iter()
            .partition(|spell| spell.last + quiet <= day);
        self.remembrance.spells = open;
        for spell in over {
            self.leave_day(world, spell);
        }
    }

    fn leave_day(&mut self, world: &World, spell: Spell) {
        let rule = rules();
        let dead: u32 = spell.dead.iter().map(|(_, count)| count).sum();
        let people = world.towns[spell.town].population;
        let of = |permille: u32, all: u32| all * permille / 1_000;
        let deadly =
            dead >= rule.spell.least_dead && dead >= of(rule.spell.dead_permille, people + dead);
        let wrecked = spell.homes >= rule.spell.least_homes
            && spell.homes >= of(rule.spell.homes_permille, people);
        if people == 0 || !(deadly || wrecked) {
            return;
        }
        let day = KeptDay {
            town: spell.town,
            kind: spell.kind,
            event: spell.event,
            about: if deadly {
                worst_day(&spell.dead)
            } else {
                spell.blow.0
            },
            dead,
            homes: spell.homes,
            feast: false,
            times: 0,
            last: None,
        };
        let same = |kept: &KeptDay| kept.town == day.town && kept.kind == day.kind;
        if let Some(place) = self.remembrance.days.iter().position(same) {
            if self.remembrance.days[place].weight() >= day.weight() {
                // A lesser one of the kind opens the old wound again, for those who have it.
                let event = self.remembrance.days[place].event;
                self.renew(event, &spell.bereaved);
                return;
            }
            self.forget_day(world, place);
        } else {
            let days = &self.remembrance.days;
            let here = (0..days.len()).filter(|&place| days[place].town == day.town);
            if here.clone().count() >= rule.most {
                let lightest = here.min_by_key(|&place| days[place].weight());
                let lightest = lightest.expect("a town with days");
                if days[lightest].weight() >= day.weight() {
                    return;
                }
                self.forget_day(world, lightest);
            }
        }
        for id in world.living.iter().copied() {
            let person = &world.people[id];
            if person.town != day.town || person.age(world.month) < rule.holds.from_age {
                continue;
            }
            let loss = spell.bereaved.binary_search(&id).is_ok();
            self.hold(
                world,
                id,
                Held {
                    event: day.event,
                    lived: true,
                    loss,
                    from: None,
                    strength: [rule.holds.lived, rule.holds.loss][usize::from(loss)],
                },
            );
        }
        self.remembrance.totals.begun[day.kind as usize] += 1;
        self.remembrance.days.push(day);
    }

    /// Those who lived the older one and have lost somebody to a lesser one of its kind now mourn that day.
    fn renew(&mut self, event: usize, bereaved: &[usize]) {
        for id in bereaved {
            let list = self.remembrance.held.get_mut(id).into_iter().flatten();
            for held in list.filter(|held| held.event == event && held.lived) {
                (held.loss, held.strength) = (true, rules().holds.loss);
            }
        }
    }

    /// Puts it among what somebody holds. With too much, what is no day of their own town gives way first, and
    /// then the faintest: a town keeps fewer days than a person can hold, so theirs always fit.
    pub(super) fn hold(&mut self, world: &World, person: usize, held: Held) {
        let town = world.people[person].town;
        let days = &self.remembrance.days;
        let theirs = |event| {
            let mut days = days.iter();
            event == held.event || days.any(|day| day.town == town && day.event == event)
        };
        let list = self.remembrance.held.entry(person).or_default();
        list.retain(|other| other.event != held.event);
        list.push(held);
        if list.len() > rules().holds.most_held {
            let place = |&at: &usize| (theirs(list[at].event), list[at].strength);
            let first = (0..list.len()).min_by_key(place);
            list.remove(first.expect("a list with more than it can hold"));
        }
    }

    /// The town keeps it no more, and its people let it go, unless another town keeps a day of the same
    /// thing. Whoever moved away still holds it.
    pub(super) fn forget_day(&mut self, world: &World, place: usize) {
        let day = self.remembrance.days.remove(place);
        if self
            .remembrance
            .days
            .iter()
            .any(|other| other.event == day.event)
        {
            return;
        }
        self.remembrance.held.retain(|&id, list| {
            if world.people[id].town == day.town {
                list.retain(|held| held.event != day.event);
            }
            !list.is_empty()
        });
    }
}

fn of_event(kind: EventKind) -> Option<Calamity> {
    Some(match kind {
        EventKind::Epidemic => Calamity::Epidemic,
        EventKind::War => Calamity::War,
        EventKind::Fire => Calamity::Fire,
        EventKind::Volcano => Calamity::Eruption,
        EventKind::Flood => Calamity::Flood,
        _ => return None,
    })
}

/// The first day of the week with the most dead: the one people would name.
fn worst_day(dead: &[(u32, u32)]) -> u32 {
    let week = |from: u32| -> u32 {
        let days = dead
            .iter()
            .filter(|(day, _)| (from..from + 7).contains(day));
        days.map(|(_, count)| count).sum()
    };
    let mut worst = (0, 0);
    for &(day, _) in dead {
        let count = week(day);
        if count > worst.1 {
            worst = (day, count);
        }
    }
    worst.0
}
