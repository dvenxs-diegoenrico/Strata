//! Once a year: of whom each town tells now, who hears it at home, and what it has become on the way.
use super::*;

const FAMILY: usize = 2;
const LOYALTY: usize = 7;
const STATUS: usize = 1;

/// How a story that is this far from what happened is handed on by somebody of this standing and this
/// opinion of who it is about. Whoever minds how things look makes it bigger; whoever is fond of them,
/// the good and not the bad.
pub(super) fn hand_on(told: u16, status: u8, opinion: i8, kind: FameKind) -> u16 {
    let rule = &rules().drift;
    let fond = match kind {
        FameKind::BadRuler => -i64::from(opinion),
        _ => i64::from(opinion),
    };
    let permille = 1_000 + (i64::from(status) - 50) * rule.status + fond * rule.opinion;
    let told = i64::from(told) * permille.max(0) / 1_000;
    told.clamp(
        i64::from(rule.least_permille),
        i64::from(rule.most_permille),
    ) as u16
}

impl Campaign {
    /// On the first day of each year.
    pub(in super::super) fn tell_fames(&mut self, world: &World) {
        if !self.fames.on || !self.day.is_multiple_of(DAYS_PER_YEAR) {
            return;
        }
        self.count_the_year(world);
        self.let_fame_fade(world);
        for town in 0..self.town_count {
            for kind in FameKind::ALL {
                self.settle_fame(world, town, kind);
            }
        }
        self.tell_at_home(world);
    }

    fn let_fame_fade(&mut self, world: &World) {
        let rule = &rules().tells;
        let held = &mut self.fames.held;
        held.retain(|&id, _| world.people[id].died.is_none());
        for heard in held.values_mut().flatten().filter(|heard| !heard.lived) {
            heard.strength = heard.strength.saturating_sub(rule.fade);
        }
    }

    /// Whoever the town tells of goes on, gives way or is forgotten.
    fn settle_fame(&mut self, world: &World, town: usize, kind: FameKind) {
        let mut told = self.fames.told.iter();
        let place = told.position(|fame| fame.town == town && fame.kind == kind);
        let first = self.foremost(town, kind);
        let Some(place) = place else {
            if let Some((person, fact)) = first {
                self.begin_fame(world, town, kind, person, fact, None);
            }
            return;
        };
        let old = self.fames.told[place].clone();
        if self.fames.deeds.contains_key(&(town, old.person)) {
            match self.earned(town, old.person, kind) {
                // A master who took up another trade is told of for the first.
                Some(fact)
                    if fact.trade() == old.fact.trade() && fact.weight >= old.fact.weight =>
                {
                    self.fames.told[place].fact = fact;
                }
                None if kind == FameKind::GoodRuler => {
                    self.end_fame(world, place, &rules().undone);
                    return;
                }
                _ => {}
            }
        }
        let now = self.fames.told[place].clone();
        let passes = u64::from(rules().earns.passes) + 1_000;
        let beaten = first.filter(|&(person, fact)| {
            let weight = u64::from(fact.weight) * 1_000;
            person != now.person && weight > u64::from(now.fact.weight) * passes
        });
        if let Some((person, fact)) = beaten {
            self.drop_fame(place);
            self.fames.totals.passed_on[kind as usize] += 1;
            self.begin_fame(world, town, kind, person, fact, Some(now));
        } else if self.fame_said(world, &now).hardly_any() {
            self.end_fame(world, place, &rules().forgotten);
        }
    }

    fn begin_fame(
        &mut self,
        world: &World,
        town: usize,
        kind: FameKind,
        person: usize,
        fact: Fact,
        old: Option<Fame>,
    ) {
        let words = &rules().kinds[kind as usize];
        let name = |id: usize| world.people[id].name(id);
        let mut text = match &old {
            Some(old) => words.takes.replace("{old}", &name(old.person)),
            None => words.begins.clone(),
        };
        if let Some((track, rank)) = fact.rank {
            let title = format!(
                "{} ({})",
                careers::rank_title(usize::from(track), usize::from(rank)),
                careers::track_name(usize::from(track))
            );
            text = text.replace("{title}", &title);
        }
        let text = text
            .replace("{town}", TOWN_NAMES[town])
            .replace("{name}", &name(person))
            .replace("{fact}", &fact.unit.count(fact.number));
        let event = self.event_add(EventKind::Fame, Some(town), &[person], fact.event, text);
        self.fames.totals.begun[kind as usize] += 1;
        self.fames.told.push(Fame {
            town,
            kind,
            person,
            event,
            since: self.day,
            fact,
        });
        let rule = &rules().tells;
        for id in world.residents(town) {
            if world.people[id].age(world.month) >= rule.grown_from {
                self.fames.held.entry(id).or_default().push(Heard {
                    event,
                    lived: true,
                    from: None,
                    told: 1_000,
                    strength: rule.lived,
                });
            }
        }
    }

    fn end_fame(&mut self, world: &World, place: usize, words: &str) {
        let fame = self.drop_fame(place);
        self.fames.totals.ended[fame.kind as usize] += 1;
        let text = words
            .replace("{town}", TOWN_NAMES[fame.town])
            .replace("{name}", &world.people[fame.person].name(fame.person));
        let (town, who) = (Some(fame.town), [fame.person]);
        self.event_add(EventKind::Fame, town, &who, Some(fame.event), text);
    }

    /// Nobody tells it any more, nor is it earned again with what was told until now.
    fn drop_fame(&mut self, place: usize) -> Fame {
        let fame = self.fames.told.remove(place);
        for list in self.fames.held.values_mut() {
            list.retain(|heard| heard.event != fame.event);
        }
        self.fames.held.retain(|_, list| !list.is_empty());
        if let Some(deeds) = self.fames.deeds.get_mut(&(fame.town, fame.person)) {
            // Of a trade they left, nothing counts for the one they have now.
            if fame.kind != FameKind::Master
                || fame.fact.trade() == deeds.rank.map(|(track, _)| track)
            {
                deeds.spent[fame.kind as usize] = fame.fact.weight;
            }
        }
        fame
    }

    /// Each child who has never heard a story of their town hears it from whoever holds it most firmly
    /// at home. All of it is worked out before anybody is told, so nobody is told by who heard it today.
    fn tell_at_home(&mut self, world: &World) {
        let mut news = Vec::new();
        for (place, fame) in self.fames.told.iter().enumerate() {
            for id in world.residents(fame.town) {
                if let Some(heard) = self.hears(world, id, fame) {
                    news.push((id, place, heard));
                }
            }
        }
        for (id, place, heard) in news {
            self.fames.held.entry(id).or_default().push(heard);
            self.fames.totals.told += 1;
            let (about, kind) = (self.fames.told[place].person, self.fames.told[place].kind);
            self.think_of_the_famous(world, id, about, kind);
        }
    }

    fn hears(&self, world: &World, id: usize, fame: &Fame) -> Option<Heard> {
        let rule = &rules().tells;
        let age = world.people[id].age(world.month);
        let knew = self.fames.held.get(&id);
        let knew = knew.is_some_and(|list| list.iter().any(|heard| heard.event == fame.event));
        if knew || id == fame.person || !(rule.from_age..=rule.until_age).contains(&age) {
            return None;
        }
        let home = self.homes[self.lives[id].household].members.iter();
        let holds = home.filter(|&&other| other != id);
        let holds = holds.filter_map(|&other| Some((other, self.told_of(other, fame.event)?)));
        let (teller, held) =
            holds.max_by_key(|(other, held)| (held.strength, std::cmp::Reverse(*other)))?;
        let values = &self.lives[id].values;
        let cares = u32::from(values[FAMILY]) + u32::from(values[LOYALTY]);
        let firm = u32::from(held.strength);
        let strength = (firm * rule.percent / 100 * (500 + 5 * cares) / 1_000).min(firm) as u8;
        let by = &self.lives[teller];
        let opinion = self.opinion_of(teller, fame.person);
        let status = by.values[STATUS];
        (strength >= rule.least).then(|| Heard {
            event: fame.event,
            lived: false,
            from: Some(teller),
            told: hand_on(held.told, status, opinion, fame.kind),
            strength,
        })
    }

    /// What somebody holds of a story, if they have not let it go.
    pub(super) fn told_of(&self, person: usize, event: usize) -> Option<Heard> {
        let list = self.fames.held.get(&person)?;
        let heard = list.iter().copied().find(|heard| heard.event == event);
        heard.filter(|heard| heard.strength >= rules().tells.least)
    }
}
