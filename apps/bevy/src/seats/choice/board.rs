//! A scene of a decision while it is being laid out: whoever is already in it or has died is not
//! put down again, and those the card is about carry their name.
use crate::kit::figures::Trade;
use crate::scenery::{Home, Point};
use crate::seats::furniture::Thing;
use crate::seats::ground::Ground;
use crate::seats::life::props::{indoors_eye, outdoors, thing, walls};
use crate::seats::life::Seen;
use crate::seats::room::Use;
use crate::seats::set::{round, toward, Actor, Eye, Gesture, Prop, Set};
use strata_sim::campaign::track_name;

pub struct Board<'a, 'w> {
    pub seen: &'a Seen<'w>,
    pub props: Vec<Prop>,
    actors: Vec<Actor>,
    names: Vec<(Point, String)>,
    room: Option<Use>,
}

impl<'a, 'w> Board<'a, 'w> {
    pub fn outdoors(seen: &'a Seen<'w>, ground: Ground) -> Self {
        Self::with(seen, outdoors(seen, ground, true), None)
    }

    pub fn room(seen: &'a Seen<'w>, usage: Use) -> Self {
        Self::with(seen, walls(seen, usage), Some(usage))
    }

    fn with(seen: &'a Seen<'w>, props: Vec<Prop>, room: Option<Use>) -> Self {
        Self {
            seen,
            props,
            actors: Vec::new(),
            names: Vec::new(),
            room,
        }
    }

    pub fn put(&mut self, prop: Prop) {
        self.props.push(prop);
    }

    pub fn thing(&mut self, what: Thing, at: Point, yaw: f32) {
        self.props.push(thing(self.seen, what, at, yaw));
    }

    /// A house of the era.
    pub fn house(&mut self, at: Point, yaw: f32) {
        let model = Home::House.in_look(self.seen.look).model();
        self.put(Prop::kit(model, at, yaw));
    }

    /// Someone doing something. False when they cannot be there.
    pub fn who(&mut self, id: usize, gesture: Gesture, at: Point, yaw: f32) -> bool {
        self.own(self.seen.plain(id, gesture, at, yaw))
    }

    /// The same, for whoever looks or holds something of their own.
    pub fn own(&mut self, actor: Actor) -> bool {
        let there = self.actors.iter().any(|other| other.id == actor.id);
        let fits = !there && self.seen.alive(actor.id);
        if fits {
            self.actors.push(actor);
        }
        fits
    }

    /// Someone who goes from one place to another and stays there.
    pub fn goes(&mut self, id: usize, how: Gesture, from: Point, to: Point, then: (Gesture, f32)) {
        let actor = self.seen.plain(id, how, from, 0.0);
        self.own(actor.going(to, then.0, then.1));
    }

    /// A name under a place, with a line below it if there is something to say.
    pub fn name(&mut self, id: usize, at: Point, line: &str) {
        if !self.actors.iter().any(|actor| actor.id == id) {
            return;
        }
        let name = self.seen.world.person(id).name(id);
        let words = if line.is_empty() {
            name
        } else {
            format!("{name}\n{line}")
        };
        self.sign(at, words);
    }

    pub fn sign(&mut self, at: Point, words: String) {
        self.names.push(([at[0], 0.0, at[2] + 0.022], words));
    }

    /// Whoever of these can stand, up to as many as there are places, all looking at a point.
    pub fn group(&mut self, ids: &[usize], places: &[Point], look: Point, gestures: &[Gesture]) {
        let mut places = places.iter().enumerate();
        let grown: Vec<usize> = ids
            .iter()
            .copied()
            .filter(|&id| self.seen.age(id) >= 3)
            .collect();
        for id in grown {
            if self.actors.iter().any(|actor| actor.id == id) || !self.seen.alive(id) {
                continue;
            }
            let Some((n, &at)) = places.next() else {
                return;
            };
            let gesture = gestures[n % gestures.len()];
            self.who(id, gesture, at, toward(at, look));
        }
    }

    /// Others of the town in a half ring behind a point, watching what happens there.
    pub fn onlookers(&mut self, count: usize, centre: Point, radius: [f32; 2]) {
        let here: Vec<usize> = self.actors.iter().map(|actor| actor.id).collect();
        let mut others = self.seen.others(count + here.len(), |age| age >= 14);
        others.retain(|id| !here.contains(id));
        others.truncate(count);
        for (n, id) in others.into_iter().enumerate() {
            // From one side of the ring to the other, a little uneven.
            let part = (n as f32 + 0.5) / count as f32;
            let turn = 0.27 + 0.46 * part;
            let far = 1.0 + 0.09 * (n % 2) as f32;
            let at = round(centre, [radius[0] * far, radius[1] * far], turn);
            let gesture = if n % 3 == 1 {
                Gesture::Talk
            } else {
                Gesture::Listen
            };
            self.who(id, gesture, at, toward(at, centre));
        }
    }

    pub fn finish(self, wide: f32) -> Set {
        let eye = self.room.map_or(
            Eye {
                at: [0.0, 0.112, -0.03],
                wide,
                tall: wide * 0.5,
                pitch: 0.23,
                yaw: 0.0,
            },
            indoors_eye,
        );
        Set {
            props: self.props,
            actors: self.actors,
            eye,
            indoors: self.room.is_some(),
            names: self.names,
        }
    }
}

pub fn trade_of(track: usize) -> Trade {
    Trade::of_track(track_name(track))
}

/// Who lives with someone else, themselves left out.
pub fn home_of(seen: &Seen, id: usize) -> Vec<usize> {
    let home = seen.campaign.life(id).map(|life| life.household);
    let home = home.and_then(|home| seen.campaign.household(home));
    let mut members = home.map(|home| home.members.clone()).unwrap_or_default();
    members.retain(|&other| other != id);
    members
}

/// Whoever ranks highest in a trade in this town, but the person and those named.
pub fn master(seen: &Seen, track: usize, but: &[usize]) -> Option<usize> {
    let town = seen.town();
    seen.world
        .residents(town)
        .filter(|id| *id != seen.id && !but.contains(id))
        .filter_map(|id| Some((seen.campaign.job(id)?, id)))
        .filter(|(job, _)| usize::from(job.track) == track)
        .max_by_key(|&(job, id)| (job.rank, job.skill, std::cmp::Reverse(id)))
        .map(|(_, id)| id)
}
