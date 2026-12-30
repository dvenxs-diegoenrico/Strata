//! Who children play with, and what comes of it.
use super::*;
use crate::rng::Rng;

/// Where agreeableness stands among the traits.
const AGREEABLENESS: usize = 3;

impl Campaign {
    /// A child's week of play: with whom, and whether they part as friends or fighting. Its dice
    /// are its own, so no grown person's change. `near` is whoever of the town can be a
    /// playmate, in id order, with their age.
    pub(in super::super) fn play(
        &mut self,
        people: &[Person],
        rng: &mut Rng,
        id: usize,
        near: &[(usize, u32)],
    ) {
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        debug_assert!(people[id].age(month) <= rule.to_age, "someone grown plays");
        if people[id].age(month) < rule.from_age {
            return;
        }
        let Some(mate) = self.playmate(people, rng, id, near) else {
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
        self.onlooker.saw_play(PlaySeen {
            day: self.day,
            child: id,
            mate,
            fought,
        });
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
                format!("{MADE_FRIENDS} jugando")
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
        near: &[(usize, u32)],
    ) -> Option<usize> {
        let rule = rules();
        let month = self.day / DAYS_PER_MONTH;
        let age = people[id].age(month);
        let fits = |peer: usize, theirs: u32| {
            peer != id && theirs >= rule.from_age && theirs.abs_diff(age) <= rule.ages_apart
        };
        let mut mates = near.iter().filter(|mate| fits(mate.0, mate.1));
        let count = mates.clone().count();
        if count == 0 {
            return None;
        }
        let familiar = roll(rng, 100) < rule.familiar_percent;
        let about = mates.clone().nth(roll(rng, count as u64) as usize);
        let about = about.map(|&(peer, _)| peer);
        if !familiar {
            return about;
        }
        let life = &self.lives[id];
        let here = |peer: usize| {
            let place = near.binary_search_by_key(&peer, |&(id, _)| id);
            place.is_ok_and(|place| fits(peer, near[place].1))
        };
        let known = life.opinions.iter();
        let best = known
            .filter(|&&(peer, opinion)| opinion > 0 && here(peer))
            .max_by_key(|&&(peer, opinion)| (opinion, std::cmp::Reverse(peer)))
            .map(|&(peer, _)| peer);
        let home = |mate: &&(usize, u32)| self.lives[mate.0].household == life.household;
        best.or_else(|| mates.find(home).map(|&(peer, _)| peer))
            .or(about)
    }
}
