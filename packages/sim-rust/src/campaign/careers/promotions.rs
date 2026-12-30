//! Promotions (`data/world/promotions.json`, option `promotions`): who gives each free seat of a
//! trade, and why. Without the layer the most skilled candidate rises. With it the seat is given by
//! whoever ranks highest in the trade in that town. They weigh each candidate's merit (skill and
//! recent study) with what they think of them, and the workmates have a say; with nobody above,
//! the workmates decide. How far a judge lets feelings count is their own fairness.
//!
//! The gates of `careers.rs` (age, skill, capital, letters...) come first and stay the same. There
//! are no dice, and no coin moves. Bit 6 of the save's second flag word.
//!
//! [`Campaign::views`] is the one place that says what a judge thinks of a candidate: the inner
//! life (envy, gratitude, remembered reasons) belongs there when it is on.
use super::*;
use std::cmp::Reverse;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Rules {
    #[serde(default)]
    note: String,
    study_bonus: i32,
    study_memory: u32,
    opinion_weight: i32,
    likeness_from: i32,
    likeness_percent: i32,
    likeness_limit: i32,
    kin_bonus: i32,
    threat_percent: i32,
    threat_margin: i32,
    calm_from: i32,
    peer_weight: i32,
    peer_weight_alone: i32,
    peer_limit: i32,
    refuse_below: i32,
    refuse_days: u32,
    notice_from: i32,
    ask_from: usize,
    decline_days: u32,
    decline_opinion: i8,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules =
            serde_json::from_str(include_str!("../../../../../data/world/promotions.json"))
                .expect("Strata promotion data");
        assert!(rules.note.len() < 2_000 && (1..=1_000).contains(&rules.study_memory));
        // Scores stay far from the limits of an `i32`.
        for weight in [
            rules.study_bonus,
            rules.opinion_weight,
            rules.likeness_from,
            rules.likeness_percent,
            rules.likeness_limit,
            rules.kin_bonus,
            rules.threat_percent,
            rules.threat_margin,
            rules.peer_weight,
            rules.peer_weight_alone,
            rules.peer_limit,
        ] {
            assert!((0..=1_000).contains(&weight), "promotion weight");
        }
        rules
    })
}

#[derive(Clone, Debug, Default)]
pub(in super::super) struct Promotions {
    pub on: bool,
    /// How much each person has studied lately, 0 to 1000; nobody who never did.
    pub(super) study: BTreeMap<usize, u32>,
    /// Until what day a judge will not hear of someone: (judge, candidate).
    refused: BTreeMap<(usize, usize), u32>,
    /// Until what day someone who turned a seat down is offered none.
    declined: BTreeMap<usize, u32>,
}

/// A free seat and who gives it: a judge, or the workmates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) struct Seat {
    pub town: usize,
    pub track: usize,
    pub target: usize,
    pub judge: Option<usize>,
}

impl Seat {
    pub(in super::super) fn title(&self) -> &'static str {
        rank_title(self.track, self.target)
    }
}

/// What a judge thinks of a candidate, in points of skill and before fairness.
#[derive(Clone, Copy, Default)]
struct Views {
    opinion: i32,
    kin: i32,
    /// Fear of being outshone, 0 or more.
    threat: i32,
    /// The percent of all this that the judge lets count.
    share: i32,
}

impl Views {
    fn total(&self) -> i32 {
        (self.opinion + self.kin - self.threat) * self.share / 100
    }
}

#[derive(Clone, Copy)]
struct Candidate {
    id: usize,
    merit: i32,
    views: Views,
    peers: i32,
}

impl Candidate {
    fn score(&self) -> i32 {
        self.merit + self.views.total() + self.peers
    }
}

/// Where someone stands in a trade, whose members are in id order.
fn place_of(group: &[(usize, Job)], id: usize) -> Option<usize> {
    group.binary_search_by_key(&id, |&(member, _)| member).ok()
}

impl Campaign {
    pub fn promotions_enabled(&self) -> bool {
        self.promotions.on
    }

    /// How `judge` regards `candidate` for a seat, in points of skill: what they would add to the
    /// candidate's merit, or take from it. No dice.
    pub fn regard(&self, world: &World, judge: usize, candidate: usize) -> i32 {
        self.views(world, judge, candidate).total()
    }

    fn views(&self, world: &World, judge: usize, candidate: usize) -> Views {
        let rules = rules();
        let life = &self.lives[judge];
        let skill = |id: usize| self.jobs.get(&id).map_or(0, |job| i32::from(job.skill));
        let near = (skill(candidate) + rules.threat_margin - skill(judge)).max(0);
        // Nervousness and love of status, over what a calm person has.
        let insecure = (i32::from(life.traits[4]) + i32::from(life.values[1])) / 2;
        let insecure = (insecure - rules.calm_from).max(0);
        let kin = self.is_kin(world, judge, candidate);
        Views {
            opinion: self.impression(judge, candidate) * rules.opinion_weight,
            kin: i32::from(kin) * rules.kin_bonus * i32::from(life.values[2]) / 100,
            threat: near * rules.threat_percent / 100 * insecure / 100,
            share: (100 - i32::from(life.values[6])).max(0),
        }
    }

    /// The judge's opinion of a candidate (-100 to 100). Of a stranger they have only a first
    /// impression: people take to those who value the same things.
    fn impression(&self, judge: usize, candidate: usize) -> i32 {
        let life = &self.lives[judge];
        if let Some((_, known)) = life.opinions.iter().find(|(peer, _)| *peer == candidate) {
            return i32::from(*known);
        }
        let theirs = &self.lives[candidate].values;
        let apart: i32 = (life.values.iter().zip(theirs))
            .map(|(mine, theirs)| i32::from(mine.abs_diff(*theirs)))
            .sum();
        let rules = rules();
        let limit = rules.likeness_limit.min(100);
        ((rules.likeness_from - apart) * rules.likeness_percent / 100).clamp(-limit, limit)
    }

    fn knows(&self, judge: usize, candidate: usize) -> bool {
        let mut opinions = self.lives[judge].opinions.iter();
        opinions.any(|(peer, _)| *peer == candidate)
    }

    /// Spouses, parents, children, siblings and whoever shares a home.
    fn is_kin(&self, world: &World, a: usize, b: usize) -> bool {
        let parents = |id: usize| world.people[id].parents;
        self.lives[a].household == self.lives[b].household
            || world.people[a].partner == Some(b)
            || self.lives[a].children.contains(&b)
            || self.lives[b].children.contains(&a)
            || parents(a).is_some_and(|mine| {
                parents(b).is_some_and(|theirs| mine.iter().any(|id| theirs.contains(id)))
            })
    }

    /// One more month, studied or not.
    pub(super) fn remember_study(&mut self, person: usize, studying: bool) {
        let memory = rules().study_memory;
        let old = self.promotions.study.get(&person).copied().unwrap_or(0);
        let new = old * (memory - 1) / memory + if studying { 1_000 / memory } else { 0 };
        if new > 0 {
            self.promotions.study.insert(person, new);
        } else if old > 0 {
            self.promotions.study.remove(&person);
        }
    }

    fn study_points(&self, person: usize) -> i32 {
        let study = self.promotions.study.get(&person).copied().unwrap_or(0);
        study as i32 * rules().study_bonus / 1_000
    }

    fn merit(&self, person: usize) -> i32 {
        let skill = self.jobs.get(&person).map_or(0, |job| job.skill);
        i32::from(skill) + self.study_points(person)
    }

    /// Who gives the seats of a rank: the same senior the gates ask to vouch.
    fn judge(group: &[(usize, Job)], target: usize) -> Option<usize> {
        group
            .iter()
            .filter(|(_, job)| usize::from(job.rank) >= target)
            .max_by_key(|(id, job)| (job.rank, Reverse(*id)))
            .map(|&(id, _)| id)
    }

    /// What the workmates think of each member of a trade, the judge apart, in
    /// the order of the group.
    fn peer_points(&self, group: &[(usize, Job)], judge: Option<usize>) -> Vec<i32> {
        let mut points = vec![0; group.len()];
        for &(mate, _) in group.iter().filter(|(id, _)| Some(*id) != judge) {
            for (peer, value) in &self.lives[mate].opinions {
                if let Some(place) = place_of(group, *peer) {
                    points[place] += i32::from(*value);
                }
            }
        }
        let rules = rules();
        let weight = if judge.is_some() {
            rules.peer_weight
        } else {
            rules.peer_weight_alone
        };
        for sum in &mut points {
            *sum = (*sum).clamp(-rules.peer_limit, rules.peer_limit) * weight;
        }
        points
    }

    /// Fills up to `free` seats of a rank from the rank below. `group` is everyone in that town and
    /// track, and takes the new ranks: giving a seat changes nothing else.
    pub(super) fn fill_seats(
        &mut self,
        world: &mut World,
        seat: Seat,
        free: usize,
        group: &mut [(usize, Job)],
    ) {
        let target = seat.target;
        let rules = rules();
        // Whoever was offered a seat this month is thinking it over.
        let mut busy: Vec<usize> = Vec::new();
        for _ in 0..free {
            let judge = Self::judge(group, target);
            let seat = Seat { judge, ..seat };
            let mut candidates = self.seat_candidates(world, group, seat);
            candidates.retain(|candidate| !busy.contains(&candidate.id));
            // Gates look at the whole trade, so they are asked only of those who could matter.
            let fits = |id: usize| {
                self.gate_failures(world, id, self.jobs[&id], target, group)
                    .iter()
                    .all(|reason| reason.starts_with("No hay plaza"))
            };
            candidates.sort_by_key(|one| (Reverse(one.merit), one.id));
            let Some(best) = candidates.iter().find(|one| fits(one.id)).copied() else {
                return;
            };
            candidates.sort_by_key(|one| (Reverse(one.score()), one.id));
            let accepted =
                |one: &&Candidate| judge.is_none() || one.views.total() >= -rules.refuse_below;
            let mut line = candidates
                .iter()
                .filter(accepted)
                .filter(|one| fits(one.id))
                .map(|one| one.id);
            let (pick, next) = (line.next(), line.next());
            if let Some(judge) = judge.filter(|&judge| self.asks_judge(judge, target)) {
                let other = pick.filter(|&id| id != best.id).or_else(|| {
                    let mut rest = candidates.iter().map(|one| one.id);
                    rest.find(|&id| id != best.id && fits(id))
                });
                let usual = match pick {
                    Some(id) if id == best.id => 0,
                    Some(_) => 1,
                    None => 2,
                };
                self.ask_judge(judge, seat, best.id, other, usual);
                return;
            }
            if let Some(judge) = judge {
                self.judged_alone(judge, target);
            }
            let Some(pick) = pick else {
                self.refuse(world, seat, best.id);
                return;
            };
            let passed = Some(best.id).filter(|&id| id != pick);
            if self.ask_candidate(pick, seat, next, passed) {
                busy.push(pick);
            } else {
                self.rise(world, seat, pick, passed);
                for (id, job) in group.iter_mut() {
                    *job = self.jobs[id];
                }
            }
        }
    }

    fn seat_candidates(&self, world: &World, group: &[(usize, Job)], seat: Seat) -> Vec<Candidate> {
        let rung = careers().ladder[seat.target - 1];
        let state = &self.promotions;
        let waits = |until: Option<&u32>| until.is_some_and(|&until| self.day < until);
        let could = |&(id, job): &(usize, Job)| {
            usize::from(job.rank) == seat.target - 1
                && u32::from(job.skill) >= rung.min_skill
                && !waits(state.declined.get(&id))
                && !seat
                    .judge
                    .is_some_and(|judge| waits(state.refused.get(&(judge, id))))
        };
        let able: Vec<usize> = group
            .iter()
            .filter(|one| could(one))
            .map(|one| one.0)
            .collect();
        if able.is_empty() {
            return Vec::new();
        }
        let peers = self.peer_points(group, seat.judge);
        let said = |id: usize| place_of(group, id).map_or(0, |place| peers[place]);
        able.into_iter()
            .map(|id| Candidate {
                id,
                merit: self.merit(id),
                views: seat
                    .judge
                    .map_or_else(Views::default, |judge| self.views(world, judge, id)),
                peers: said(id),
            })
            .collect()
    }

    pub(in super::super) fn asks_from(target: usize) -> bool {
        target >= rules().ask_from
    }

    /// Whether someone still waits for the seat, and whoever gives it still can.
    pub(in super::super) fn seat_stands(&self, world: &World, seat: Seat, id: usize) -> bool {
        let there = |id: usize| {
            self.jobs.get(&id).filter(|job| {
                usize::from(job.track) == seat.track
                    && world.people[id].town == seat.town
                    && world.people[id].died.is_none()
            })
        };
        there(id).is_some_and(|job| usize::from(job.rank) == seat.target - 1)
            && seat.judge.is_none_or(|judge| {
                there(judge).is_some_and(|job| usize::from(job.rank) >= seat.target)
            })
    }

    /// Someone takes the seat. `passed` had more merit.
    pub(in super::super) fn rise(
        &mut self,
        world: &World,
        seat: Seat,
        id: usize,
        passed: Option<usize>,
    ) {
        let passed = passed
            .filter(|&better| self.merit(better) - self.merit(id) >= rules().notice_from)
            .map(|better| self.pass_over(world, seat, id, better));
        let who = seat.judge.map_or_else(
            || "sus compañeros de oficio".to_owned(),
            |judge| world.people[judge].name(judge),
        );
        let why = if passed.is_some() {
            ""
        } else if self.study_points(id) * 2 >= rules().study_bonus {
            ", por su habilidad y lo que ha estudiado"
        } else {
            ", por su habilidad"
        };
        let tail = format!(" Fue decisión de {who}{why}.");
        self.set_rank(world, id, seat.target as u8, "ascendió", passed, &tail);
        // A promotion earns the town's respect.
        self.shift_standing(id, [0, 2]);
        self.falls.remove(&id);
    }

    /// Tells that the seat went to someone with less merit, and what weighed most.
    fn pass_over(&mut self, world: &World, seat: Seat, id: usize, better: usize) -> usize {
        let name = |id: usize| world.people[id].name(id);
        let group = self.group(world, seat.town, seat.track as u8);
        let peers = self.peer_points(&group, seat.judge);
        let said = |id: usize| place_of(&group, id).map_or(0, |place| peers[place]);
        let peers = said(id) - said(better);
        let title = seat.title();
        let text = match seat.judge {
            Some(judge) => {
                let (mine, theirs) = (
                    self.views(world, judge, id),
                    self.views(world, judge, better),
                );
                let share = |points: i32| points * mine.share / 100;
                let reasons = [
                    (share(mine.kin - theirs.kin), "es de su familia"),
                    (
                        share(mine.opinion - theirs.opinion),
                        "le merece más confianza",
                    ),
                    (
                        share(theirs.threat - mine.threat),
                        "no quería a nadie que le hiciera sombra",
                    ),
                    (peers, "lo preferían los compañeros"),
                ];
                let (points, why) = reasons
                    .into_iter()
                    .rev()
                    .max_by_key(|(points, _)| *points)
                    .expect("four reasons");
                let why = if points > 0 { why } else { "así lo quiso" };
                format!(
                    "{} tenía más mérito para ser {title}, pero {} eligió a {}: {why}.",
                    name(better),
                    name(judge),
                    name(id)
                )
            }
            None => format!(
                "{} tenía más mérito para ser {title}, pero sus compañeros prefirieron a {}.",
                name(better),
                name(id)
            ),
        };
        let actors: Vec<usize> = [Some(better), seat.judge].into_iter().flatten().collect();
        let passed = self.event_add(EventKind::Career, Some(seat.town), &actors, None, text);
        self.psyche_tone(passed, -2);
        passed
    }

    /// The judge leaves the seat free, and hears no more of `id` for a while.
    pub(in super::super) fn refuse(&mut self, world: &World, seat: Seat, id: usize) {
        let Some(judge) = seat.judge else { return };
        let until = self.day + rules().refuse_days;
        self.promotions.refused.insert((judge, id), until);
        let text = format!(
            "{} no quiso que {} fuera {}, y la plaza quedó libre.",
            world.people[judge].name(judge),
            world.people[id].name(id),
            seat.title()
        );
        let refused = self.event_add(EventKind::Career, Some(seat.town), &[id, judge], None, text);
        self.psyche_tone(refused, -2);
    }

    /// Someone turned the seat down for whoever came next, who will not forget it.
    pub(in super::super) fn decline(
        &mut self,
        world: &World,
        seat: Seat,
        id: usize,
        next: Option<usize>,
    ) {
        let until = self.day + rules().decline_days;
        self.promotions.declined.insert(id, until);
        if let Some(next) = next {
            let points = rules().decline_opinion;
            self.move_opinion(next, id, points);
            self.rise(world, seat, next, None);
        }
    }

    pub(in super::super) fn decline_months() -> u32 {
        rules().decline_days / DAYS_PER_MONTH
    }

    /// Forgets what no longer binds anyone.
    pub(super) fn tidy_promotions(&mut self) {
        let day = self.day;
        let jobs = &self.jobs;
        let state = &mut self.promotions;
        state.refused.retain(|_, until| day < *until);
        state.declined.retain(|_, until| day < *until);
        state.study.retain(|id, _| jobs.contains_key(id));
    }

    /// Who would decide this person's next step and what they think, in plain words.
    pub fn promotion_outlook(&self, world: &World, person: usize) -> Option<String> {
        let job = self.job(person).filter(|_| self.promotions.on)?;
        let target = usize::from(job.rank) + 1;
        if target > RANKS {
            return None;
        }
        let group = self.group(world, world.people[person].town, job.track);
        let name = world.people[person].name(person);
        let Some(judge) = Self::judge(&group, target) else {
            let points = self.peer_points(&group, None);
            let points = place_of(&group, person).map_or(0, |place| points[place]);
            let mood = match points {
                1.. => ", que le aprecian",
                0 => "",
                _ => ", que no se fían",
            };
            return Some(format!(
                "Su ascenso lo deciden sus compañeros de oficio{mood}."
            ));
        };
        let views = self.views(world, judge, person);
        let thought = if views.threat > 0 && views.threat >= views.opinion.abs().max(views.kin) {
            format!("teme que {name} le haga sombra")
        } else if views.kin > views.opinion.abs() {
            "es de su familia".to_owned()
        } else if !self.knows(judge, person) {
            if views.opinion > 0 {
                "apenas le conoce, pero le ve con buenos ojos".to_owned()
            } else {
                "apenas le conoce".to_owned()
            }
        } else if views.opinion > 0 {
            "le aprecia".to_owned()
        } else if views.opinion < 0 {
            format!("no se fía de {name}")
        } else {
            "aún duda".to_owned()
        };
        Some(format!(
            "Su ascenso lo decide {}, que {thought}.",
            world.people[judge].name(judge)
        ))
    }
}
