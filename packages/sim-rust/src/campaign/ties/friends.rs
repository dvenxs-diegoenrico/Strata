//! Whom people turn to, and how long they stay fond of each other.
use super::{people::is_neighbour, rules::rules, *};

impl Campaign {
    /// Whom this person turns to among those they know in town. For a visit or a hand, whoever
    /// thinks best of them until that is enough, and then the next; with nobody left to win over,
    /// whoever is cooling. For a quarrel, whoever they like least. Ties go to the lowest id.
    pub(in super::super) fn closest(
        &self,
        people: &[Person],
        id: usize,
        activity: Activity,
    ) -> Option<usize> {
        let (town, home) = (people[id].town, self.lives[id].household);
        let known = self.lives[id]
            .opinions
            .iter()
            .filter(|(peer, _)| is_neighbour(people, &self.lives, *peer, town, home));
        if activity == Activity::Quarrel {
            let disliked = known.filter(|(_, own)| *own < 0);
            return disliked.map(|&(peer, own)| (own, peer)).min().map(|x| x.1);
        }
        let liked = known
            .filter(|(peer, _)| !self.at_odds(id, *peer))
            .map(|&(peer, _)| (self.opinion_of(peer, id), peer));
        let enough = rules().enough;
        let next = liked.clone().filter(|(theirs, _)| *theirs < enough);
        next.max_by_key(|&(theirs, peer)| (theirs, std::cmp::Reverse(peer)))
            .or_else(|| liked.min())
            .map(|(_, peer)| peer)
    }

    /// With nobody to visit, the week is spent with whoever of the home thinks best of them.
    pub(in super::super) fn at_home(&self, people: &[Person], id: usize) -> Option<usize> {
        let month = self.day / DAYS_PER_MONTH;
        let members = self.homes[self.lives[id].household].members.iter().copied();
        members
            .filter(|&peer| peer != id && people[peer].died.is_none())
            .filter(|&peer| people[peer].age(month) >= 16)
            .max_by_key(|&peer| (self.opinion_of(peer, id), std::cmp::Reverse(peer)))
    }

    /// The bride with whom a groom is friends, by her place among those free this month.
    pub(in super::super) fn sweetheart(
        &self,
        groom: usize,
        women: &[usize],
        fits: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        if !self.ties.on {
            return None;
        }
        let friend = rules().friend_opinion;
        self.lives[groom]
            .opinions
            .iter()
            .filter(|&&(bride, own)| own >= friend && self.opinion_of(bride, groom) >= friend)
            .filter_map(|&(bride, own)| {
                let place = women.iter().position(|&id| id == bride)?;
                fits(bride).then_some((own, std::cmp::Reverse(bride), place))
            })
            .max()
            .map(|(_, _, place)| place)
    }

    /// What a person thinks of others wears away with their week, but what they remember (`psyche`)
    /// does not. With the layer warmth lasts longer than a grudge.
    pub(in super::super) fn fade_opinions(&mut self, id: usize) {
        let week = self.day / DAYS_PER_WEEK;
        let warm = !self.ties.on || week.is_multiple_of(rules().warm_fade_weeks);
        for (peer, opinion) in &mut self.lives[id].opinions {
            if (warm || *opinion < 0) && self.psyche.opinion_fades(id, *peer) {
                *opinion -= opinion.signum();
            }
        }
    }

    /// Whether either holds the other for a rival.
    pub(in super::super) fn at_odds(&self, id: usize, peer: usize) -> bool {
        let rival = rules().rival_opinion;
        self.opinion_of(id, peer) <= rival || self.opinion_of(peer, id) <= rival
    }

    /// How many times in a hundred someone goes to a familiar face.
    pub(in super::super) fn familiar_percent(&self) -> u32 {
        if self.ties.on {
            rules().familiar_percent
        } else {
            70
        }
    }
}
