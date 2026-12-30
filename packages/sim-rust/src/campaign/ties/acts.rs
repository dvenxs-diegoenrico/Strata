//! What two people do together in a week. The followed life picks it (`orders.rs`); for the rest it
//! is what their activity comes to with that person. The same act moves the same for both.
use super::{rules::rules, *};

/// The order is that of the data and of the save: a new act goes at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Talk,
    Confide,
    Comfort,
    Gift,
    AskCoin,
    Court,
    Propose,
    Argue,
    Gossip,
}

impl Act {
    pub const ALL: [Self; 9] = [
        Self::Talk,
        Self::Confide,
        Self::Comfort,
        Self::Gift,
        Self::AskCoin,
        Self::Court,
        Self::Propose,
        Self::Argue,
        Self::Gossip,
    ];

    pub(super) fn key(self) -> &'static str {
        [
            "talk", "confide", "comfort", "gift", "askCoin", "court", "propose", "argue", "gossip",
        ][self as usize]
    }

    pub fn label(self) -> &'static str {
        &rules().acts[self as usize].label
    }

    /// The weekly activity it is a form of.
    pub(in super::super) fn activity(self) -> Activity {
        rules().acts[self as usize].activity()
    }

    /// What it does for the needs of whoever does it.
    pub(in super::super) fn effect(self) -> [i32; 5] {
        let rule = &rules().acts[self as usize];
        let verb = &verbs()[self.activity() as usize];
        std::array::from_fn(|need| verb.effect[need] + rule.needs[need])
    }

    /// What it moves in the other's opinion of them, and in theirs.
    pub(in super::super) fn opinions(self) -> [i8; 2] {
        let rule = &rules().acts[self as usize];
        [rule.theirs, rule.own]
    }
}

impl Campaign {
    /// What a resident's week with this person comes to; `None` without the layer or when the
    /// activity takes nobody.
    pub(in super::super) fn week_act(
        &self,
        world: &World,
        id: usize,
        activity: Activity,
        peer: usize,
    ) -> Option<Act> {
        if !self.ties.on {
            return None;
        }
        match activity {
            Activity::Help => Some(Act::Gift),
            Activity::Quarrel => Some(Act::Argue),
            Activity::Socialize => {
                let grown = [id, peer].into_iter().all(|id| {
                    world.people[id].age(world.month) >= rules().acts[Act::Confide as usize].min_age
                });
                let friend = rules().friend_opinion;
                let trusted =
                    || self.opinion_of(id, peer) >= friend && self.opinion_of(peer, id) >= friend;
                Some(if grown && self.can_comfort(id, peer) {
                    Act::Comfort
                } else if grown && trusted() {
                    Act::Confide
                } else {
                    Act::Talk
                })
            }
            _ => None,
        }
    }

    /// The trouble someone could be comforted for now, and the event it comes from if it has one:
    /// a death near them, an illness, or hunger bad enough for the chronicle to tell.
    pub(in super::super) fn trouble(&self, id: usize) -> Option<Option<usize>> {
        let life = &self.lives[id];
        if let Some(death) = self.grief(id) {
            Some(Some(death))
        } else if life.condition.is_some() {
            Some(life.illness_event)
        } else {
            (life.hunger >= HUNGER_TOLD).then_some(life.hunger_cause)
        }
    }

    /// Whose death this person mourns, if any.
    fn grief(&self, id: usize) -> Option<usize> {
        let grief = self.ties.grief.get(&id);
        let lasts = grief.filter(|(until, _)| self.day < *until);
        lasts.map(|&(_, death)| death)
    }

    /// The same, for the onlooker and for whoever runs a workshop.
    pub(in super::super) fn mourned(&self, id: usize) -> Option<usize> {
        self.grief(id)
    }

    pub(in super::super) fn mourns_since(&self, id: usize, days: u32) -> bool {
        let death = self.grief(id);
        death.is_some_and(|death| self.day < self.events[death].day + days)
    }

    pub(in super::super) fn mourns(&self, id: usize) -> bool {
        self.grief(id).is_some()
    }

    pub(in super::super) fn can_comfort(&self, id: usize, peer: usize) -> bool {
        let lately = self.ties.comforted.get(&[id, peer]);
        lately.is_none_or(|&until| self.day >= until) && self.trouble(peer).is_some()
    }

    /// Those of the home and the nearest kin of the dead have something to be comforted for.
    pub(in super::super) fn grieve(&mut self, world: &World, dead: usize, death: usize) {
        if !self.ties.on {
            return;
        }
        let person = &world.people[dead];
        let home = &self.homes[self.lives[dead].household].members;
        let near = person.parents.into_iter().flatten().chain(person.partner);
        let near = near.chain(self.lives[dead].children.iter().copied());
        let until = self.day + rules().grief_days;
        for id in near.chain(home.iter().copied()) {
            if id != dead && world.people[id].died.is_none() {
                self.ties.grief.insert(id, (until, death));
            }
        }
    }

    /// Forgets the griefs and comforts that no longer count.
    pub(in super::super) fn ties_month(&mut self) {
        if self.ties.on && self.day.is_multiple_of(DAYS_PER_MONTH) {
            let day = self.day;
            self.ties.grief.retain(|_, (until, _)| day < *until);
            self.ties.comforted.retain(|_, until| day < *until);
            self.ties.rests.retain(|_, until| day < *until);
        }
    }

    /// What it gives whoever does it, and the coins it takes. Says how many.
    pub(in super::super) fn gain(&mut self, id: usize, peer: usize, act: Act) -> u64 {
        let homes = [id, peer].map(|id| self.lives[id].household);
        let coins = act.activity().coins_spent(self.homes[homes[0]].coins);
        transfer(&mut self.homes, homes[0], homes[1], coins);
        self.feel(id, act.effect());
        coins
    }

    /// Moves the needs of a person, and the mood that comes of them.
    pub(in super::super) fn feel(&mut self, id: usize, effect: [i32; 5]) {
        let life = &mut self.lives[id];
        for (need, effect) in life.needs.iter_mut().zip(effect) {
            *need = (i32::from(*need) + effect).clamp(0, 255) as u8;
        }
        life.mood = (life.needs.iter().map(|&need| u32::from(need)).sum::<u32>() / 5) as u8;
    }

    /// What is left between the two: what they think of each other, and the comfort given.
    pub(in super::super) fn after(
        &mut self,
        world: &World,
        id: usize,
        peer: usize,
        act: Act,
        cause: Option<usize>,
    ) {
        let mut cause = cause;
        if act == Act::Comfort {
            let until = self.day + rules().comfort_days;
            self.ties.comforted.insert([id, peer], until);
            let trouble = self.trouble(peer).flatten();
            let text = told(world, id, peer, act);
            let town = Some(world.people[id].town);
            let event = self.event_add(EventKind::Talk, town, &[id, peer], trouble, text);
            self.psyche_tone(event, 1);
            cause = cause.or(Some(event));
        }
        let opinions = act.opinions();
        if opinions[0] > 0 {
            self.kept_company(id, peer);
        }
        if opinions != [0, 0] {
            self.befriend(world, id, peer, opinions, cause);
        }
    }

    /// Moves what `peer` thinks of `id` and the other way round, and tells of a friendship made or
    /// broken.
    pub(in super::super) fn befriend(
        &mut self,
        world: &World,
        id: usize,
        peer: usize,
        [theirs, own]: [i8; 2],
        cause: Option<usize>,
    ) {
        let (old, now) = self.move_opinion(peer, id, theirs);
        self.move_opinion(id, peer, own);
        // Those who live together are more than that already.
        if self.ties.on && self.lives[id].household == self.lives[peer].household {
            return;
        }
        let (bond, tone) = if old < 50 && now >= 50 {
            (MADE_FRIENDS, 1)
        } else if old > -50 && now <= -50 {
            ("se volvieron rivales", -1)
        } else {
            return;
        };
        if !self.first_told(id, peer, tone < 0) {
            return;
        }
        let people = &world.people;
        let (name, other) = (people[id].name(id), people[peer].name(peer));
        let event = self.event_add(
            EventKind::Bond,
            Some(people[id].town),
            &[id, peer],
            cause,
            format!("{name} y {other} {bond}."),
        );
        self.psyche_tone(event, tone);
    }
}

/// An act in words.
pub(super) fn told(world: &World, id: usize, peer: usize, act: Act) -> String {
    rules().acts[act as usize]
        .told
        .replace("{name}", &world.people[id].name(id))
        .replace("{other}", &world.people[peer].name(peer))
}
