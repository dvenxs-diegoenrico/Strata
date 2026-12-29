//! Who children play with, and what comes of it.
use super::*;
use crate::rng::Rng;

/// Where agreeableness stands among the traits.
const AGREEABLENESS: usize = 3;

impl Campaign {
    /// A child's week of play: with whom, and whether they part as friends or fighting. Its dice
    /// are its own, so no grown person's change.
    pub(in super::super) fn play(
        &mut self,
        people: &[Person],
        rng: &mut Rng,
        id: usize,
        town: &[usize],
    ) {
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        if people[id].age(month) < rule.from_age {
            return;
        }
        let Some(mate) = self.playmate(people, rng, id, town) else {
            return;
        };
        let kind = [id, mate].map(|child| i32::from(self.lives[child].traits[AGREEABLENESS]));
        let missing = (50 - (kind[0] + kind[1]) / 2).max(0);
        let risk = (rule.fight_permille + missing * rule.fight_per_point).min(rule.fight_limit);
        let fought = (roll(rng, 1_000) as i32) < risk;
        let change = if fought {
            rule.fight_opinion
        } else {
            rule.opinion
        };
        self.young_played(id, mate, fought);
        let mut crossed = false;
        for (child, other) in [(id, mate), (mate, id)] {
            let (old, now) = self.move_opinion(child, other, change);
            crossed |= if fought {
                old > -50 && now <= -50
            } else {
                old < 50 && now >= 50
            };
        }
        if crossed && self.first_told(id, mate, fought) {
            let names = [id, mate].map(|child| people[child].name(child));
            let bond = if fought {
                "se volvieron rivales a fuerza de peleas".to_owned()
            } else {
                format!("se {MADE_FRIENDS} jugando")
            };
            let text = format!("{} y {} {bond}.", names[0], names[1]);
            let place = people[id].town;
            let event = self.event_add(EventKind::Bond, Some(place), &[id, mate], None, text);
            self.psyche_tone(event, if fought { -1 } else { 1 });
        }
    }

    /// Whether the chronicle has yet to tell that these two are friends, or rivals. Without the
    /// layer it always tells it.
    pub(in super::super) fn first_told(&mut self, a: usize, b: usize, rivals: bool) -> bool {
        let pair = [a.min(b), a.max(b)];
        !self.childhood.on || self.childhood.told[usize::from(rivals)].insert(pair)
    }

    /// The one they get on with best, a sibling while they have nobody, or whoever is about.
    fn playmate(
        &self,
        people: &[Person],
        rng: &mut Rng,
        id: usize,
        town: &[usize],
    ) -> Option<usize> {
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        let age = people[id].age(month);
        let mates: Vec<usize> = town
            .iter()
            .copied()
            .filter(|&peer| {
                let theirs = people[peer].age(month);
                peer != id && theirs >= rule.from_age && theirs.abs_diff(age) <= rule.ages_apart
            })
            .collect();
        if mates.is_empty() {
            return None;
        }
        let familiar = roll(rng, 100) < rule.familiar_percent;
        let about = mates[roll(rng, mates.len() as u64) as usize];
        if !familiar {
            return Some(about);
        }
        let life = &self.lives[id];
        let known = life.opinions.iter();
        let best = known
            .filter(|(peer, opinion)| *opinion > 0 && mates.contains(peer))
            .max_by_key(|&&(peer, opinion)| (opinion, std::cmp::Reverse(peer)))
            .map(|&(peer, _)| peer);
        let home = |&&peer: &&usize| self.lives[peer].household == life.household;
        best.or_else(|| mates.iter().find(home).copied())
            .or(Some(about))
    }
}
