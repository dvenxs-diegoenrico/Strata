//! The moment of a first trade. On coming of age everyone takes the one their character suggests;
//! the followed life has it too, and may still change it before the next day for the trade of the
//! home or for another.
use super::*;

/// The option that keeps what character took.
const USUAL: usize = 0;
const HOME: usize = 1;
const OTHER: usize = 2;

impl Campaign {
    /// Whether the player is asked about the first trade of `person`.
    pub(in super::super) fn asks_first_trade(&self, person: usize) -> bool {
        self.childhood_enabled() && self.is_asked(person, MomentKind::FirstTrade)
    }

    /// Asks the player about the trade `person` has just taken. `closed` are those with no room or
    /// that the town's land does not feed.
    /// `noise` is the luck of the choice, whose first roll is also the skill to begin with.
    pub(in super::super) fn ask_first_trade(
        &mut self,
        world: &World,
        person: usize,
        noise: &[u32],
        shares: [u32; 5],
        mut closed: Vec<bool>,
    ) {
        let usual = usize::from(self.jobs[&person].track);
        closed[usual] = true;
        let home = self
            .home_trade(&world.people, person)
            .filter(|&track| !closed[track]);
        if let Some(home) = home {
            closed[home] = true;
        }
        let life = &self.lives[person];
        let pulled = self.pulled(person, noise);
        let other = closed
            .contains(&false)
            .then(|| Self::best_track(life, &pulled, None, closed.len(), shares, &closed));
        self.moments.totals.trades += 1;
        self.moments.waiting.push(Moment {
            person,
            usual: USUAL,
            about: About::Trade {
                taken: usual,
                home,
                other,
                skill: noise[0] as u16,
            },
        });
    }

    /// They are still beginning, and in the trade they took.
    pub(super) fn trade_waits(&self, person: usize, taken: usize) -> bool {
        let job = self.jobs.get(&person);
        job.is_some_and(|job| job.rank == 1 && usize::from(job.track) == taken)
    }

    /// Changes the trade to `track`, or keeps the one they have. Their childhood ends here.
    pub(super) fn act_trade(
        &mut self,
        world: &World,
        person: usize,
        track: Option<usize>,
        skill: u16,
        chosen: bool,
    ) {
        let skill = track.map(|track| skill + self.head_start(person, track));
        let job = self.jobs.get_mut(&person).expect("it still stands");
        if let Some((track, skill)) = track.zip(skill) {
            job.track = track as u8;
            job.skill = skill;
        }
        let track = usize::from(job.track);
        self.end_childhood(person);
        if chosen {
            let text = format!(
                "{} eligió oficio: {} ({}).",
                world.people[person].name(person),
                rank_title(track, 1),
                track_name(track)
            );
            self.told(world, &[person], None, text);
        }
    }

    pub(super) fn trade_face(
        &self,
        world: &World,
        person: usize,
        home: Option<usize>,
        other: Option<usize>,
        skill: u16,
    ) -> Face {
        let texts = &rules().first_trade;
        let town = world.people[person].town;
        let usual = usize::from(self.jobs[&person].track);
        let tell = |track: usize| {
            let group = self.group(world, town, track as u8);
            let others = group.iter().filter(|(id, _)| *id != person);
            let master = others
                .clone()
                .max_by_key(|(id, job)| (job.rank, job.skill, std::cmp::Reverse(*id)));
            let teacher = match master {
                Some(&(id, job)) => texts
                    .teacher
                    .replace("{master}", &world.people[id].name(id))
                    .replace("{title}", rank_title(track, usize::from(job.rank)))
                    .replace("{count}", &(others.count() + 1).to_string()),
                None => texts.nobody.replace("{town}", TOWN_NAMES[town]),
            };
            let mut line = texts
                .trade
                .replace("{trade}", track_name(track))
                .replace("{teacher}", &teacher);
            let practised = self.head_start(person, track);
            if practised > 0 {
                line += &texts
                    .practised
                    .replace("{skill}", &(skill + practised).to_string());
            }
            line + &self.famed_trade(world, person, track)
        };
        let line = |track: Option<usize>| track.map_or_else(String::new, tell);
        let mut blocked = vec![None; texts.options.len()];
        if home.is_none() {
            let why = match self.home_trade(&world.people, person) {
                Some(track) if track == usual => &texts.same_home,
                Some(_) => &texts.no_room,
                None => &texts.no_home,
            };
            blocked[HOME] = Some(why.as_str());
        }
        if other.is_none() {
            blocked[OTHER] = Some(texts.no_other.as_str());
        }
        Face {
            choices: &texts.options,
            situation: texts
                .situation
                .replace("{name}", &world.people[person].name(person)),
            costs: vec![line(Some(usual)), line(home), line(other)],
            risk: vec![],
            blocked,
        }
    }
}
