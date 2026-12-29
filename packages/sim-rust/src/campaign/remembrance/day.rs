//! The day itself: it is told at home, those who hold it come, and what it has become is settled.
use super::*;

const SOCIAL: usize = 2;
const FAMILY: usize = 2;
const LOYALTY: usize = 7;

impl Campaign {
    /// Every day: the towns that keep it today do.
    pub(in super::super) fn keep_days(&mut self, world: &World) {
        if !self.remembrance.on {
            return;
        }
        let today = self.day;
        let falls = |day: &KeptDay| day.falls_on(today);
        // From the last, as keeping one can take it out.
        for place in (0..self.remembrance.days.len()).rev() {
            if falls(&self.remembrance.days[place]) {
                self.keep_day(world, place);
            }
        }
        if self.day.is_multiple_of(DAYS_PER_YEAR) {
            let gone = |id: &usize| world.people[*id].died.is_some();
            self.remembrance.held.retain(|id, _| !gone(id));
        }
    }

    fn keep_day(&mut self, world: &World, place: usize) {
        let rule = rules();
        let day = self.remembrance.days[place].clone();
        let from_age = rule.holds.from_age;
        let here: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == day.town)
            .filter(|&id| world.people[id].age(world.month) >= from_age)
            .collect();
        self.fade_told(&here, day.event);
        self.tell_at_home(&here, day.event);
        let holds = |id: usize| self.held_of(id, day.event);
        let firm = |held: &Held| held.strength >= rule.day.firm;
        let come: Vec<(usize, Held)> = here
            .iter()
            .filter_map(|&id| Some((id, holds(id).filter(firm)?)))
            .collect();
        let share = |part: usize, of: usize| (part * 1_000 / of.max(1)) as u32;
        let name = TOWN_NAMES[day.town];
        // Whoever holds it most firmly leads; between two, the eldest.
        let leader = come
            .iter()
            .max_by_key(|(id, held)| {
                let born = self.lives[*id].born_day;
                (
                    held.strength,
                    std::cmp::Reverse(born),
                    std::cmp::Reverse(*id),
                )
            })
            .map(|&(id, _)| id);
        let Some(leader) = leader.filter(|_| share(come.len(), here.len()) >= rule.ends.held_below)
        else {
            self.forget_day(world, place);
            self.remembrance.totals.ended += 1;
            let title = day.title();
            let text = match leader {
                Some(last) => format!(
                    "Casi nadie acude ya a recordar {title} en {name}. {} es de los últimos que lo tienen presente.",
                    world.people[last].name(last)
                ),
                None => format!("Nadie recuerda ya {title} en {name}: el día pasa como otro cualquiera."),
            };
            let who: Vec<usize> = leader.into_iter().collect();
            let cause = day.last.or(Some(day.event));
            self.event_add(EventKind::Remembrance, Some(day.town), &who, cause, text);
            return;
        };
        let lived = come.iter().filter(|(_, held)| held.lived).count();
        let turns = !day.feast && share(lived, come.len()) < rule.feast.lived_below;
        let feast = day.feast || turns;
        let guests: Vec<usize> = if feast {
            here
        } else {
            come.iter().map(|&(id, _)| id).collect()
        };
        let company = [rule.day.company, rule.feast.company][usize::from(feast)];
        for &id in &guests {
            let need = &mut self.lives[id].needs[SOCIAL];
            *need = need.saturating_add(company);
        }
        let mourners: Vec<usize> = come
            .iter()
            .filter(|(_, held)| held.lived && held.loss)
            .map(|&(id, _)| id)
            .collect();
        if !feast {
            self.mourn_together(&mourners);
        }
        let who = world.people[leader].name(leader);
        let (title, of_title) = (day.title(), day.of_title());
        let many = guests.len();
        let left = match lived {
            0 => "ya no queda nadie que lo viviera".to_owned(),
            1 => "queda 1 que lo vivió".to_owned(),
            _ => format!("quedan {lived} que lo vivieron"),
        };
        let text = if turns {
            format!(
                "{name} hace fiesta por haber salido {of_title}: {left}. {who} cuenta la historia."
            )
        } else if feast {
            format!("Fiesta en {name} por haber salido {of_title}. {who} cuenta la historia ante {many} vecinos.")
        } else if day.times == 0 {
            format!(
                "{name} guarda por primera vez el día {of_title}: {many} vecinos acuden con {who}."
            )
        } else {
            format!("{name} recuerda {title}: {many} vecinos acuden con {who}.")
        };
        let cause = Some(day.event);
        let told = self.event_add(
            EventKind::Remembrance,
            Some(day.town),
            &[leader],
            cause,
            text,
        );
        let kept = &mut self.remembrance.days[place];
        (kept.feast, kept.last) = (feast, Some(told));
        kept.times += 1;
        self.remembrance.totals.kept += 1;
        self.remembrance.totals.feasts += u32::from(turns);
    }

    pub(super) fn held_of(&self, person: usize, event: usize) -> Option<Held> {
        let list = self.remembrance.held.get(&person)?;
        list.iter().copied().find(|held| held.event == event)
    }

    /// What was told fades a little from one year to the next; what was lived does not.
    fn fade_told(&mut self, here: &[usize], event: usize) {
        let rule = &rules().told;
        for id in here {
            let Some(list) = self.remembrance.held.get_mut(id) else {
                continue;
            };
            for held in list.iter_mut() {
                if held.event == event && !held.lived {
                    held.strength = held.strength.saturating_sub(rule.fade);
                }
            }
            list.retain(|held| held.lived || held.strength >= rule.least);
        }
    }

    /// Whoever does not hold it hears it from whoever holds it most firmly at home.
    fn tell_at_home(&mut self, here: &[usize], event: usize) {
        let rule = &rules().told;
        let mut told = Vec::new();
        for &id in here {
            if self.held_of(id, event).is_some() {
                continue;
            }
            let home = &self.homes[self.lives[id].household].members;
            let tellers = home.iter().filter(|&&other| other != id);
            let tellers = tellers.filter_map(|&other| Some((other, self.held_of(other, event)?)));
            let best =
                tellers.max_by_key(|(other, held)| (held.strength, std::cmp::Reverse(*other)));
            let Some((teller, held)) = best else { continue };
            let values = &self.lives[id].values;
            let cares = u32::from(values[FAMILY]) + u32::from(values[LOYALTY]);
            let strength =
                u32::from(held.strength) * rule.percent / 100 * (500 + 5 * cares) / 1_000;
            // Never more firmly than whoever told it.
            let strength = strength.min(u32::from(held.strength)) as u8;
            if strength >= rule.least {
                told.push((id, teller, strength));
            }
        }
        for (id, teller, strength) in told {
            self.remembrance.totals.told += 1;
            self.hold(
                id,
                Held {
                    event,
                    lived: false,
                    loss: false,
                    from: Some(teller),
                    strength,
                },
            );
        }
    }

    /// Those who lost somebody to the same thing grow closer: each thinks better of a few of the others.
    fn mourn_together(&mut self, mourners: &[usize]) {
        let rule = &rules().day;
        for (place, &id) in mourners.iter().enumerate() {
            let others = mourners.iter().cycle().skip(place + 1);
            for &other in others.take(rule.mates.min(mourners.len() - 1)) {
                if self.opinion_of(id, other) < rule.bond_to {
                    self.move_opinion(id, other, rule.bond);
                }
            }
        }
    }
}
