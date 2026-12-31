use super::{
    rules::{hazards, life, medicine, verbs, QUIRKS},
    *,
};
use crate::rng::Rng;

/// What the chronicle says of two people who become friends; the audit counts them by it.
pub(crate) const MADE_FRIENDS: &str = "hicieron amistad";

/// Where comfort stands among a person's needs.
const COMFORT: usize = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Condition {
    Fever,
    Flux,
    Lung,
    Pox,
    Wound,
}

impl Condition {
    const ALL: [Self; 5] = [Self::Fever, Self::Flux, Self::Lung, Self::Pox, Self::Wound];
    fn key(self) -> &'static str {
        ["fever", "flux", "lung", "pox", "wound"][self as usize]
    }
    pub fn name(self) -> &'static str {
        [
            "Fiebre",
            "Disentería",
            "Afección pulmonar",
            "Viruela",
            "Herida",
        ][self as usize]
    }

    /// What someone has, inside a sentence.
    pub fn told(self) -> &'static str {
        [
            "fiebre",
            "disentería",
            "una afección pulmonar",
            "viruela",
            "una herida",
        ][self as usize]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeathCause {
    OldAge,
    Infant,
    Accident,
    Hunger,
    Illness,
    Childbirth,
    War,
    /// Only with the inner life on (`psyche/worst.rs`).
    Suicide,
}

impl DeathCause {
    pub fn name(self) -> &'static str {
        [
            "vejez",
            "mortalidad infantil",
            "accidente",
            "hambre",
            "enfermedad",
            "parto",
            "guerra",
            "suicidio",
        ][self as usize]
    }

    /// How a page says it of somebody.
    pub fn told(self) -> String {
        match self {
            Self::Suicide => "Se quitó la vida".to_owned(),
            _ => format!("Falleció por {}", self.name()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Life {
    pub household: usize,
    pub house: usize,
    pub activity: Activity,
    pub needs: [u8; 5],
    pub traits: [u8; 7],
    pub values: [u8; 10],
    pub genes: [u8; 7],
    pub quirks: [Option<u8>; 3],
    pub hunger: u8,
    pub received_ration: bool,
    pub mood: u8,
    pub condition: Option<Condition>,
    pub death: Option<DeathCause>,
    pub practitioner: bool,
    pub history: Vec<usize>,
    pub children: Vec<usize>,
    pub opinions: Vec<(usize, i8)>,
    pub born_day: i32,
    pub died_day: Option<u32>,
    pub(crate) offset: u32,
    pub(super) hunger_cause: Option<usize>,
    /// Days unfed in the current spell because the town had no grain / the household could not pay.
    pub(super) unfed_no_grain: u16,
    pub(super) unfed_unaffordable: u16,
    pub(super) illness_event: Option<usize>,
    pub(super) illness_until: u32,
    pregnant: Option<(u32, usize)>,
    next_conception: u32,
}

impl Life {
    /// What told of the illness they have, or of the last one.
    pub(super) fn illness_event(&self) -> Option<usize> {
        self.illness_event
    }

    pub(super) fn founder(home: usize, id: usize, age: u32, rng: &mut Rng) -> Self {
        let quirks = roll(rng, 1_000);
        let count = [600, 900, 980].partition_point(|&threshold| threshold <= quirks);
        let mut next_quirks = [None; 3];
        for i in 0..count {
            let mut quirk = roll(rng, QUIRKS.len() as u64) as u8;
            while next_quirks[..i].contains(&Some(quirk)) {
                quirk = (quirk + 1) % QUIRKS.len() as u8;
            }
            next_quirks[i] = Some(quirk);
        }
        Self {
            household: home,
            house: home,
            activity: match age {
                0..=4 => Activity::Play,
                5..=12 => Activity::Learn,
                13..=64 => Activity::Work,
                _ => Activity::Thrift,
            },
            needs: [255, 200, 180, 180, 170],
            traits: std::array::from_fn(|_| 15 + roll(rng, 71) as u8),
            values: std::array::from_fn(|_| 20 + roll(rng, 61) as u8),
            genes: std::array::from_fn(|_| 98 + roll(rng, 61) as u8),
            quirks: next_quirks,
            hunger: 0,
            received_ration: false,
            mood: 128,
            condition: None,
            death: None,
            practitioner: false,
            history: Vec::new(),
            children: Vec::new(),
            opinions: Vec::new(),
            born_day: -(age as i32 * DAYS_PER_YEAR as i32),
            died_day: None,
            offset: (id % DAYS_PER_WEEK as usize) as u32,
            hunger_cause: None,
            unfed_no_grain: 0,
            unfed_unaffordable: 0,
            illness_event: None,
            illness_until: 0,
            pregnant: None,
            next_conception: roll(rng, u64::from(DAYS_PER_YEAR) * 2),
        }
    }

    pub(super) fn in_house(
        home: usize,
        id: usize,
        day: u32,
        a: &Self,
        b: &Self,
        rng: &mut Rng,
    ) -> Self {
        let mut child = Self::founder(home, id, 0, rng);
        child.house = b.house;
        child.born_day = day as i32;
        for i in 0..child.genes.len() {
            let midpoint = (i32::from(a.genes[i]) + i32::from(b.genes[i])) / 2;
            let mutation = if roll(rng, 1_000) < 5 {
                roll(rng, 51) as i32 - 25
            } else {
                0
            };
            child.genes[i] =
                (((midpoint + 128) / 2) + roll(rng, 33) as i32 - 16 + mutation).clamp(0, 255) as u8;
        }
        for i in 0..child.traits.len() {
            child.traits[i] =
                ((u16::from(child.traits[i]) * 2 + u16::from(a.traits[i]) + u16::from(b.traits[i]))
                    / 4) as u8;
        }
        for i in 0..child.values.len() {
            child.values[i] =
                ((u16::from(child.values[i]) * 2 + u16::from(a.values[i]) + u16::from(b.values[i]))
                    / 4) as u8;
        }
        child
    }

    pub fn due(&self) -> Option<u32> {
        self.pregnant.map(|(due, _)| due)
    }

    /// The day a child is due, and its father.
    pub(super) fn bearing(&self) -> Option<(u32, usize)> {
        self.pregnant
    }

    pub fn quirk_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.quirks
            .iter()
            .filter_map(|quirk| quirk.map(|i| QUIRKS[i as usize]))
    }
}

impl Campaign {
    /// Moves what someone thinks of another; says what they thought before and what they do now.
    /// Whoever is forgotten to make room takes the reason for that opinion along.
    pub(super) fn move_opinion(&mut self, person: usize, peer: usize, change: i8) -> (i8, i8) {
        let opinions = &mut self.lives[person].opinions;
        let (moved, forgot) = change_opinion(opinions, peer, change);
        self.psyche.keep_reasons(person, opinions, forgot);
        self.psyche.note_crossing(person, peer, moved);
        moved
    }

    pub(super) fn make_decisions(&mut self, world: &mut World) {
        let mut by_town: [Vec<usize>; MAX_TOWNS] = Default::default();
        // Who a child can play with, and their age, so that each does not look through the town.
        let mut near: [Vec<(usize, u32)>; MAX_TOWNS] = Default::default();
        let (growing, month) = (self.childhood_enabled(), self.day / DAYS_PER_MONTH);
        for &id in &world.living {
            let person = &world.people[id];
            by_town[person.town].push(id);
            if growing && childhood::can_be_a_playmate(person.age(month)) {
                near[person.town].push((id, person.age(month)));
            }
        }
        self.ties_month();
        let mut news = Vec::new();
        // Once a day for each town, not for each person: the wood does not change by the hour.
        let wood: [i32; MAX_TOWNS] = std::array::from_fn(|town| self.wood_warmth(town));
        for &id in &world.living {
            let person = &world.people[id];
            if self.day % DAYS_PER_WEEK != self.lives[id].offset {
                continue;
            }
            self.end_owed_week(world, id);
            // The hunger that moves the choice: their own, or their household's (necessity).
            let felt = self.felt_hunger(id);
            let purse = self.ease(self.lives[id].household, person.town);
            let comfort = wood[person.town] - self.forced_toll(person.town, id)
                + self.roof_comfort(self.lives[id].household);
            let (bread, ease) = self.home_table(self.lives[id].household);
            let tilt = self.psyche_week(world, id);
            let resident = &mut self.lives[id];
            let age = person.age(self.day / DAYS_PER_MONTH);
            let stage = life().stage(age);
            for (need, decay) in resident.needs.iter_mut().zip([0, 21, 14, 14, 7]) {
                *need = need.saturating_sub(decay);
            }
            resident.needs[3] = (i32::from(resident.needs[3]) + comfort).clamp(0, 255) as u8;
            if bread > 0 && goods::at_the_table(age) {
                resident.needs[3] = resident.needs[3].saturating_add(bread);
                resident.needs[1] = resident.needs[1].saturating_add(ease);
            }
            resident.needs[0] = 255 - felt * 2;
            self.fade_opinions(id);
            let resident = &self.lives[id];
            let pending = self.pending.remove(&id);
            let decision_rng = world
                .rng
                .stream("campaign.decisions")
                .expect("decision stream");
            let mut activity = pending.map_or_else(
                || {
                    choose(
                        resident,
                        stage,
                        self.homes[resident.household].coins,
                        &tilt,
                        purse,
                        decision_rng,
                    )
                },
                |order| order.activity,
            );
            // Hunger at home comes before what they felt like, never before an order or a planned week.
            if pending.is_none() && self.must_earn(id, age, activity, felt) {
                activity = Activity::Work;
            }
            let town = person.town;
            let home = resident.household;
            let mut target =
                self.neighbour(&world.people, &by_town[town], id, activity, decision_rng);
            // A planned week comes after what character would have done has thrown its dice, so
            // nobody else's change.
            let low = psyche::laid_low(&tilt);
            let ties = self.ties_enabled();
            let mut at_work = false;
            // A week of work owed for a theft (`minors/record.rs`) takes the place of what they would do
            // and of an order, which is lost; but nobody ill or laid low is sent to work.
            let fit = !low && self.lives[id].condition.is_none();
            let owes = fit && self.weeks_of_work(world, id) > 0;
            let lost = pending.filter(|_| owes);
            let pending = pending.filter(|_| !owes);
            let busy = pending.is_some() || owes;
            let paid = self.pay_visit(id, busy || low);
            if paid {
                (activity, target) = (Activity::Socialize, None);
            } else if let Some((planned, along)) = self.planned(world, id, busy, low) {
                at_work = along;
                if planned == Activity::Quarrel {
                    target = self.rival(world, id);
                } else if planned != activity {
                    let rng = world.rng.stream("campaign.seat").expect("seat stream");
                    target = self.neighbour(&world.people, &by_town[town], id, planned, rng);
                }
                activity = planned;
            }
            if owes {
                (activity, target) = (Activity::Chore, None);
                self.note_owed_week(id);
                self.begin_owed_week(id);
                news.extend(lost.and_then(|order| self.order_lost(world, id, order)));
            }
            if ties && !paid && !owes && self.followed == Some(id) {
                target = self.picked(world, id, activity).or(target);
                self.ties.seat.saw(target, self.day);
            }
            if ties && target.is_some() && target == self.followed {
                self.ties.seat.seen.insert(id, self.day);
            }
            self.lives[id].activity = activity;
            let verb = &verbs()[activity as usize];
            let act = target.and_then(|peer| self.week_act(world, id, activity, peer));
            let effect = act.map_or(verb.effect, |act| act.effect());
            let cost = activity.coins_spent(self.homes[home].coins);
            let mut drunk = 0;
            let effect_applied = match (activity, target) {
                (Activity::Help, Some(peer)) if cost > 0 => {
                    let peer_home = self.lives[peer].household;
                    transfer(&mut self.homes, home, peer_home, cost);
                    true
                }
                (Activity::Spend, _) if cost > 0 => {
                    drunk = self.buy_beer(town, home, age, cost);
                    self.homes[home].coins -= cost - drunk;
                    self.markets[town].firm += cost - drunk;
                    true
                }
                (Activity::Help | Activity::Spend, _) => false,
                // What it gave was felt the day of the visit.
                _ => !paid,
            };
            self.onlooker.saw_week(
                id,
                WeekSeen {
                    day: self.day,
                    with: target,
                    act,
                    at_work,
                    coins: if effect_applied { cost } else { 0 },
                },
            );
            let resident = &mut self.lives[id];
            let before = resident.needs;
            if effect_applied {
                for (need, effect) in resident.needs.iter_mut().zip(effect) {
                    *need = (i32::from(*need) + effect).clamp(0, 255) as u8;
                }
            }
            if drunk > 0 {
                resident.needs[2] = resident.needs[2].saturating_add(Self::beer_company());
            }
            resident.mood = (resident
                .needs
                .iter()
                .map(|&need| u32::from(need))
                .sum::<u32>()
                / 5) as u8;
            let peer_name = target.map(|peer| world.people[peer].name(peer));
            let mut decision_cause = None;
            if let Some(order) = pending {
                let detail = match (effect_applied, peer_name) {
                    (false, _) => " · no contaba con recursos o un vecino disponible".to_owned(),
                    (true, Some(peer)) => format!(" · con {peer}"),
                    (true, None) => String::new(),
                };
                let mut changes = Vec::new();
                for (index, resource) in [(1, "energía"), (2, "convivencia")] {
                    let percent = |value| i32::from(value) * 100 / 255;
                    let delta = percent(resident.needs[index]) - percent(before[index]);
                    if delta != 0 {
                        changes.push(format!("{resource} {delta:+} pts"));
                    }
                }
                if effect_applied && matches!(activity, Activity::Help | Activity::Spend) {
                    changes.push(format!("{cost} monedas del hogar"));
                }
                let effect = if changes.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", changes.join(", "))
                };
                let text = format!(
                    "{} eligió «{}»{detail}{effect}.",
                    person.name(id),
                    activity.name()
                );
                let event = self.event_add(
                    EventKind::Decision,
                    Some(town),
                    &[id],
                    Some(order.event),
                    text.clone(),
                );
                decision_cause = Some(event);
                news.push(text);
            }
            // A child's own weeks; those of a grown person ask nothing of childhood.
            let childish = matches!(activity, Activity::Play | Activity::Learn | Activity::Chore);
            // A week owed is no practice at a parent's trade, so it does not throw for it either.
            if growing && childish && !owes {
                let rng = world.rng.stream("campaign.childhood");
                let rng = rng.expect("childhood stream");
                if activity == Activity::Play {
                    self.play(&world.people, rng, id, &near[town]);
                }
                self.grow_up(&world.people, rng, id, at_work);
            }
            // Some come with something that needs an answer: that is what the visit leaves.
            let asks = pending.is_none()
                && target.is_some_and(|peer| self.comes_to(world, id, peer, activity));
            if let Some(peer) = target.filter(|_| effect_applied && !asks) {
                match act {
                    Some(act) => self.after(world, id, peer, act, decision_cause),
                    None => {
                        let opinions = [verb.opinion, verb.opinion / 2];
                        if verb.opinion > 0 {
                            self.kept_company(id, peer);
                        }
                        self.befriend(world, id, peer, opinions, decision_cause);
                    }
                }
            }
        }
        for text in news {
            world.log(text);
        }
    }

    /// Whom an activity is done with: a familiar face most times, or someone of the town; `None`
    /// when it takes nobody.
    pub(super) fn neighbour(
        &self,
        people: &[Person],
        options: &[usize],
        id: usize,
        activity: Activity,
        rng: &mut Rng,
    ) -> Option<usize> {
        if verbs()[activity as usize].opinion == 0 {
            return None;
        }
        let (town, home) = (people[id].town, self.lives[id].household);
        let ties = self.ties_enabled();
        let reached = |peer: usize| {
            is_neighbour(people, &self.lives, peer, town, home)
                && !(ties && activity != Activity::Quarrel && self.at_odds(id, peer))
        };
        let familiar = if ties {
            self.closest(people, id, activity)
        } else {
            let mut known = self.lives[id].opinions.iter();
            known
                .find(|(peer, _)| reached(*peer))
                .map(|(peer, _)| *peer)
        };
        let found = if familiar.is_some() && roll(rng, 100) < self.familiar_percent() {
            familiar
        } else if options.len() > 1 {
            let start = roll(rng, options.len() as u64) as usize;
            options
                .iter()
                .cycle()
                .skip(start)
                .take(options.len().min(8))
                .copied()
                .find(|&peer| reached(peer))
        } else {
            None
        };
        let alone = ties && found.is_none() && activity == Activity::Socialize;
        found.or_else(|| alone.then(|| self.at_home(people, id)).flatten())
    }

    pub(super) fn health(&mut self, world: &mut World) {
        let monthly = self.day.is_multiple_of(DAYS_PER_MONTH);
        let rng = world.rng.stream("campaign.health").expect("health stream");
        let mut events = Vec::new();
        let mut dead = Vec::new();
        let sanitation: [i32; MAX_TOWNS] = std::array::from_fn(|town| {
            self.era_sanitation(town, medicine().tiers[self.medicine_tier].sanitation)
        });
        let learned = discoveries::learned_health(&self.discovery, self.learned_health);
        for &id in &world.living {
            let person = &world.people[id];
            let resident = &mut self.lives[id];
            let constitution = u32::from(resident.genes[2]);
            let health_tier = &medicine().tiers[self.medicine_tier];
            let town = person.town;
            if let Some(condition) = resident.condition {
                if self.day == resident.illness_until {
                    let base = [23, 37, 65, 170, 27][condition as usize];
                    let efficacy = health_tier.efficacy_permille[condition.key()];
                    let care = if self.practitioners[town] > 0 {
                        800
                    } else {
                        1_000
                    };
                    let risk = ((base * (1_000 - efficacy) * care) / 1_000_000).max(0) as u32;
                    // Working through the illness makes the end of it more dangerous.
                    let risk = if self.strained.remove(&id) {
                        risk * 3 / 2
                    } else {
                        risk
                    };
                    if roll(rng, 1_000) < risk {
                        dead.push((id, DeathCause::Illness, resident.illness_event));
                        continue;
                    }
                    resident.condition = None;
                    events.push((
                        id,
                        EventKind::Recovery,
                        resident.illness_event,
                        format!("se recuperó de {}.", condition.told()),
                    ));
                }
            }
            if resident.hunger >= 100 {
                dead.push((id, DeathCause::Hunger, resident.hunger_cause));
                continue;
            }
            if !monthly {
                continue;
            }
            let age = person.age(self.day / DAYS_PER_MONTH).min(130);
            let risk = hazards()[age as usize];
            let shelter = world.towns[town]
                .order
                .is_some_and(|(order, _)| order == Decree::Shelter);
            let protection = if shelter { 75 } else { 100 };
            let draw = roll(rng, 1_000_000);
            let mut floor = 0;
            let cause = risk
                .into_iter()
                .zip([DeathCause::OldAge, DeathCause::Infant, DeathCause::Accident])
                .find_map(|(risk, cause)| {
                    let reduction = match cause {
                        DeathCause::Infant => health_tier.efficacy_permille["infant"],
                        DeathCause::Accident => health_tier.efficacy_permille["accident"],
                        _ => 0,
                    };
                    // A mother who reads keeps her small child alive more often.
                    let reduction = match (cause, learned, person.parents) {
                        (DeathCause::Infant, Some((readers, health)), Some([mother, _]))
                            if readers.contains(&mother) =>
                        {
                            reduction
                                + (1_000 - reduction) * health.mother_infant_permille as i32 / 1_000
                        }
                        _ => reduction,
                    };
                    // What they eat moves the odds of the small and the old (diet rules).
                    let risk = match cause {
                        DeathCause::Infant => self.diet.child_death(id, risk),
                        DeathCause::OldAge => self.diet.old_age(id, risk),
                        _ => risk,
                    };
                    floor += risk * protection / 100 * (1_000 - reduction) as u32 / 1_000;
                    (draw < floor).then_some(cause)
                });
            if let Some(cause) = cause {
                dead.push((id, cause, None));
                continue;
            }
            let infection = (20 + u32::from(resident.hunger) / 2) * 128 / constitution.max(50);
            let infection = infection * (1_000 - sanitation[town]) as u32 / 1_000;
            let infection = self.diet.sickness(id, infection);
            let month = self.day / DAYS_PER_MONTH;
            let infection = self.holdings.sickness(resident.household, month, infection);
            if resident.condition.is_none() && roll(rng, 1_000) < infection {
                let condition = Condition::ALL[roll(rng, Condition::ALL.len() as u64) as usize];
                resident.condition = Some(condition);
                resident.illness_until = self.day + 5 + roll(rng, 35);
                events.push((
                    id,
                    EventKind::Illness,
                    None,
                    match condition {
                        Condition::Wound => format!("sufrió {}.", condition.told()),
                        _ => format!("enfermó de {}.", condition.told()),
                    },
                ));
            }
        }
        for (id, kind, cause, detail) in events {
            let person = &world.people[id];
            let event = self.event_add(
                kind,
                Some(person.town),
                &[id],
                cause,
                format!("{} {detail}", person.name(id)),
            );
            if kind == EventKind::Illness {
                self.lives[id].illness_event = Some(event);
            }
        }
        for (id, cause, event) in dead {
            self.die(world, id, cause, event);
        }
    }

    /// Wounds a healthy person until `until`; the wound then heals or kills as illnesses do.
    pub(super) fn injure(&mut self, id: usize, until: u32, event: usize) {
        let life = &mut self.lives[id];
        life.condition = Some(Condition::Wound);
        life.illness_until = until;
        life.illness_event = Some(event);
    }

    pub(super) fn die(
        &mut self,
        world: &mut World,
        id: usize,
        cause: DeathCause,
        event: Option<usize>,
    ) {
        let town = world.people[id].town;
        let deaths = &mut self.deaths_by_town[town];
        deaths.total += 1;
        deaths.hunger += u32::from(cause == DeathCause::Hunger);
        if cause == DeathCause::Hunger {
            let life = &self.lives[id];
            if life.unfed_no_grain >= life.unfed_unaffordable {
                self.hunger_split.no_grain += 1;
            } else {
                self.hunger_split.unaffordable += 1;
            }
        }
        deaths.last_day = Some(self.day);
        let daily = &mut self.markets[town].daily;
        daily.severe_hunger = daily
            .severe_hunger
            .saturating_sub(u32::from(self.lives[id].hunger >= 70));
        let household = self.lives[id].household;
        let partner = world.people[id]
            .partner
            .filter(|&peer| world.people[peer].died.is_none());
        let heirs: Vec<_> = self.lives[id]
            .children
            .iter()
            .copied()
            .filter(|&child| world.people[child].died.is_none())
            .collect();
        // Debts come before heirs when the household ends with this death (credit rules).
        if self.homes[household].members.len() == 1 {
            self.credit_estate(household);
        }
        let inheriting = partner
            .or(heirs.first().copied())
            .map(|heir| self.lives[heir].household);
        let home = &mut self.homes[household];
        let estate = home.coins / home.members.len() as u64;
        home.members.retain(|&member| member != id);
        let owned = (estate, id, inheriting);
        let estate = estate - self.levy_estate(household, town, owned);
        let mut distributed = 0;
        if let Some(peer) = partner {
            let share = if heirs.is_empty() {
                estate
            } else {
                estate * 333 / 1_000
            };
            transfer(
                &mut self.homes,
                household,
                self.lives[peer].household,
                share,
            );
            distributed += share;
        }
        if !heirs.is_empty() {
            let count = heirs.len() as u64;
            for (index, &heir) in heirs.iter().enumerate() {
                let share = (estate - distributed) / count
                    + u64::from((index as u64) < (estate - distributed) % count);
                transfer(
                    &mut self.homes,
                    household,
                    self.lives[heir].household,
                    share,
                );
            }
        }
        if self.homes[household].members.is_empty() {
            self.credit_heirs(
                household,
                town,
                inheriting.filter(|&heir| heir != household),
            );
            self.home_ended(household, inheriting.filter(|&heir| heir != household));
            self.markets[town].firm += std::mem::take(&mut self.homes[household].coins);
            self.active_homes.retain(|&home| home != household);
        }
        let person = &mut world.people[id];
        person.died = Some(self.day / DAYS_PER_MONTH);
        person.starved = cause == DeathCause::Hunger;
        world.deaths += 1;
        world.towns[town].population -= 1;
        world.living.retain(|&living| living != id);
        let life = &mut self.lives[id];
        life.death = Some(cause);
        life.died_day = Some(self.day);
        life.pregnant = None;
        life.condition = None;
        self.pending.remove(&id);
        self.strained.remove(&id);
        self.onlooker_left(id, town);
        self.drop_job_on_death(id);
        self.leave_field(id);
        self.end_childhood(id);
        let death = self.event_add(
            EventKind::Death,
            Some(town),
            &[id],
            event,
            self.death_told(&person.name(id), cause),
        );
        self.mark_death(town, death, cause);
        self.inherit_holdings(world, id, partner, &heirs, death);
        self.note_loss(world, id, death);
        self.note_toll(world, id, cause, death);
        self.note_starved(world, id, cause, death);
        if cause == DeathCause::Hunger {
            self.fame_starved(world, town, death);
        }
        self.grieve(world, id, death);
        self.schedule_funeral(id, death);
        self.scene_death(id, town, event);
    }

    pub(super) fn families(&mut self, world: &mut World) {
        let mut eligible: [[Vec<usize>; 2]; MAX_TOWNS] = Default::default();
        let rng = world
            .rng
            .stream("campaign.families")
            .expect("family stream");
        let mut couples = Vec::new();
        let mut deliveries = Vec::new();
        let learned = discoveries::learned_health(&self.discovery, self.learned_health);
        for &id in &world.living {
            let person = &world.people[id];
            let age = person.age(world.month);
            let resident = &mut self.lives[id];
            let partner = person
                .partner
                .filter(|&peer| world.people[peer].died.is_none());
            if let Some((due, parent)) = resident.pregnant {
                if self.day >= due {
                    resident.pregnant = None;
                    resident.next_conception = self.day + life().min_birth_spacing_days;
                    let twins = roll(rng, 1_000) < life().twins_permille;
                    let childbirth_risk = (10
                        * (1_000
                            - medicine().tiers[self.medicine_tier].efficacy_permille
                                ["childbirth"]))
                        / 1_000;
                    // A mother who reads dies in childbirth less often.
                    let childbirth_risk = match learned {
                        Some((readers, health)) if readers.contains(&id) => {
                            childbirth_risk * (1_000 - health.mother_childbirth_permille as i32)
                                / 1_000
                        }
                        _ => childbirth_risk,
                    };
                    deliveries.push((
                        id,
                        parent,
                        1 + u32::from(twins),
                        roll(rng, 1_000) < childbirth_risk as u32,
                    ));
                }
                continue;
            }
            if let Some(peer) =
                partner.filter(|_| person.female && self.day >= resident.next_conception)
            {
                let town = &world.towns[person.town];
                let chance = self.diet.births(id, life().fertility(age));
                let boon = if town
                    .order
                    .is_some_and(|(order, _)| order == Decree::Families)
                {
                    155
                } else {
                    100
                };
                if resident.hunger < 25
                    && town.population < town.capacity
                    && roll(rng, 1_000) < chance * boon / 100
                {
                    resident.pregnant = Some((self.day + life().gestation_days, peer));
                }
            } else if partner.is_none()
                && (18..=53).contains(&age)
                && roll(rng, 100) < 21
                && self.moments.free_to_match(id, self.day)
            {
                eligible[person.town][usize::from(person.female)].push(id);
            }
        }
        for [men, mut women] in eligible {
            for groom in men {
                let age = world.people[groom].age(world.month);
                let fits = |bride: usize| {
                    age.abs_diff(world.people[bride].age(world.month)) <= 12
                        && !related(groom, bride, &world.people)
                        && self.moments.may_match(groom, bride)
                };
                let found = self.sweetheart(groom, &women, fits);
                let found = found.or_else(|| {
                    women
                        .iter()
                        .take(24)
                        .enumerate()
                        .filter(|(_, bride)| fits(**bride))
                        .min_by_key(|(_, bride)| {
                            let a = &self.lives[groom];
                            let b = &self.lives[**bride];
                            a.values
                                .iter()
                                .zip(b.values)
                                .map(|(a, b)| u32::from(a.abs_diff(b)))
                                .sum::<u32>()
                        })
                        .map(|(i, _)| i)
                });
                if let Some(i) = found.filter(|_| roll(rng, 1_000) < 660) {
                    couples.push((groom, women.swap_remove(i)));
                }
            }
        }
        for (groom, bride) in couples {
            self.court(world, groom, bride);
        }
        for (mother, father, count, fatal) in deliveries {
            let mut cause = None;
            for _ in 0..count {
                if world.living.len() as u32 >= MAX_LIVING {
                    break;
                }
                let rng = world.rng.stream("campaign.genes").expect("genes stream");
                let town = world.people[mother].town;
                let id = world.people.len();
                let generation = 1 + world.people[mother]
                    .generation
                    .max(world.people[father].generation);
                self.lives.push(Life::in_house(
                    self.lives[mother].household,
                    id,
                    self.day,
                    &self.lives[mother],
                    &self.lives[father],
                    rng,
                ));
                self.psyche_grow();
                self.homes[self.lives[id].household].members.push(id);
                world.people.push(Person {
                    town,
                    born: world.month as i32,
                    died: None,
                    parents: Some([mother, father]),
                    partner: None,
                    latest_child: None,
                    children: 0,
                    generation,
                    female: roll(rng, 2_050) < 1_000,
                    starved: false,
                    next_birth: 0,
                });
                for parent in [mother, father] {
                    world.people[parent].children += 1;
                    world.people[parent].latest_child = Some(id);
                    self.lives[parent].children.push(id);
                }
                world.living.push(id);
                world.towns[town].population += 1;
                world.generation = world.generation.max(generation);
                world.births += 1;
                cause = Some(self.event_add(
                    EventKind::Birth,
                    Some(town),
                    &[mother, father, id],
                    None,
                    format!("Nació {}.", world.people[id].name(id)),
                ));
                self.seat_newborn(world, mother, id);
            }
            if fatal {
                self.die(world, mother, DeathCause::Childbirth, cause);
            }
        }
    }

    /// Two people leave their homes for one of their own.
    pub(super) fn marry(
        &mut self,
        world: &mut World,
        groom: usize,
        bride: usize,
        cause: Option<usize>,
    ) {
        world.people[groom].partner = Some(bride);
        world.people[bride].partner = Some(groom);
        let town = world.people[groom].town;
        let home = self.new_home(town);
        self.move_home(groom, home);
        self.move_home(bride, home);
        self.event_add(
            EventKind::Marriage,
            Some(town),
            &[groom, bride],
            cause,
            format!(
                "{} y {} formaron un hogar.",
                world.people[groom].name(groom),
                world.people[bride].name(bride)
            ),
        );
    }

    pub(super) fn move_home(&mut self, id: usize, destination: usize) {
        let home = self.lives[id].household;
        if home == destination {
            return;
        }
        let share = self.homes[home].coins / self.homes[home].members.len() as u64;
        transfer(&mut self.homes, home, destination, share);
        self.homes[home].members.retain(|&member| member != id);
        let emptied = self.homes[home].members.is_empty();
        if emptied {
            self.active_homes.retain(|index| *index != home);
        }
        self.homes[destination].members.push(id);
        self.lives[id].household = destination;
        if self.followed == Some(id) {
            self.moments.new_home();
        }
        if emptied {
            self.credit_moved(home, destination);
            self.holdings_moved(home, destination);
            self.home_ended(home, Some(destination));
        }
    }

    /// Homes with nobody to look after them join others: all of them, or only those of `left`.
    pub(super) fn guardians(&mut self, world: &World, left: Option<[usize; 2]>) {
        if self.refuge.on {
            return self.shelter(world, left);
        }
        let mut available: [Vec<usize>; MAX_TOWNS] = Default::default();
        let mut dependents = Vec::new();
        for &id in &self.active_homes {
            let home = &self.homes[id];
            if home.members.iter().any(|&member| {
                let person = &world.people[member];
                let age = person.age(world.month);
                (13..=72).contains(&age)
            }) {
                available[home.town].push(id);
            } else if left.is_none_or(|homes| homes.contains(&id)) {
                dependents.extend(home.members.iter().copied());
            }
        }
        let mut placements = [0; MAX_TOWNS];
        for id in dependents {
            let town = world.people[id].town;
            let homes = &available[town];
            if homes.is_empty() {
                continue;
            }
            let parents = world.people[id].parents.into_iter().flatten();
            let family_home = parents
                .filter(|&parent| world.people[parent].died.is_none())
                .map(|parent| self.lives[parent].household)
                .find(|home| homes.contains(home));
            let destination = family_home.unwrap_or(homes[placements[town] % homes.len()]);
            self.move_home(id, destination);
            placements[town] += 1;
        }
    }
}

/// Someone alive from another home of this town: whom a visit or a quarrel can reach.
pub(super) fn is_neighbour(
    people: &[Person],
    lives: &[Life],
    peer: usize,
    town: usize,
    home: usize,
) -> bool {
    people[peer].died.is_none() && people[peer].town == town && lives[peer].household != home
}

/// What a person does with their week: what suits their needs and temperament best, with what weighs
/// on their mind (`tilt`, by activity) and some chance. With `ease` (the drive layer), how their home
/// stands takes the place of their comfort in it.
pub(super) fn choose(
    resident: &Life,
    stage: usize,
    coins: u64,
    tilt: &[i32],
    ease: Option<u8>,
    rng: &mut Rng,
) -> Activity {
    let mut first = (i32::MIN, Activity::Rest);
    let mut second = first;
    let felt = resident.needs[COMFORT];
    for action in Activity::ALL {
        let verb = &verbs()[action as usize];
        let barred = tilt[action as usize] == psyche::BARRED;
        if !verb.allows(stage) || verb.unaffordable(coins) || barred {
            continue;
        }
        let urgency = verb
            .needs
            .iter()
            .zip(resident.needs)
            .map(|(weight, need)| weight * (255 - i32::from(need)) / 32)
            .sum::<i32>();
        let values = verb
            .values
            .iter()
            .zip(resident.values)
            .map(|(weight, value)| weight * i32::from(value) / 10)
            .sum::<i32>();
        let traits = verb
            .traits
            .iter()
            .zip(resident.traits)
            .map(|(weight, value)| weight * (i32::from(value) - 50) / 10)
            .sum::<i32>();
        let quirks = resident
            .quirks
            .iter()
            .flatten()
            .map(|&index| verb.quirks[index as usize])
            .sum::<i32>();
        let score = verb.base
            + urgency
            + values
            + traits
            + quirks
            + tilt[action as usize]
            + verb.mood * (255 - i32::from(resident.mood)) / 32
            - verb.risk * (100 - i32::from(resident.traits[5])) / 10
            + i32::from(resident.activity == action) * 6
            + if action == Activity::Study {
                i32::from(resident.genes[0]) / 15
            } else {
                0
            }
            + roll(rng, 29) as i32
            - 14;
        let push = |comfort: u8| verb.needs[COMFORT] * (255 - i32::from(comfort)) / 32;
        let score =
            score - push(felt) + push(ease.map_or(felt, |ease| drive::instead(action, ease)));
        if score > first.0 {
            second = first;
            first = (score, action);
        } else if score > second.0 {
            second = (score, action);
        }
    }
    if resident.quirks.contains(&Some(10)) && second.0 != i32::MIN {
        second.1
    } else {
        first.1
    }
}

/// What they thought before and what they do now, and whether somebody was forgotten to make room.
fn change_opinion(opinions: &mut Vec<(usize, i8)>, peer: usize, change: i8) -> ((i8, i8), bool) {
    if let Some((_, value)) = opinions.iter_mut().find(|(id, _)| *id == peer) {
        let old = *value;
        *value = value.saturating_add(change).clamp(-100, 100);
        return ((old, *value), false);
    }
    let full = opinions.len() >= 8;
    if !full {
        opinions.push((peer, change));
    } else if let Some(slot) = opinions
        .iter_mut()
        .min_by_key(|(_, value)| value.unsigned_abs())
    {
        *slot = (peer, change);
    }
    ((0, change), full)
}
