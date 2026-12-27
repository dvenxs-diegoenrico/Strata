//! Naming and dismissing, what each costs, the monthly wage and how a post ends by itself.
use super::*;

/// Why a post ended without anyone ordering it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum End {
    Dead,
    Moved,
    Old,
    Rules,
}

impl Campaign {
    /// Puts a person at the head of a post; whoever held it is dismissed first.
    pub(in super::super) fn take_post(
        &mut self,
        world: &World,
        town: usize,
        post: Post,
        person: usize,
    ) {
        if self.holder(town, post).is_some() {
            self.leave_post(world, town, post);
        }
        let ruler = self.seat(town).map(|seat| seat.ruler);
        // Everyone else who could have had it, judged before the choice is made.
        let better = self
            .eligible(world, town)
            .into_iter()
            .filter(|&id| id != person)
            .map(|id| (self.knack(id, post), std::cmp::Reverse(id)))
            .max();
        let name = world.people[person].name(person);
        let actors: Vec<usize> = std::iter::once(person).chain(ruler).collect();
        let text = format!(
            "{name} queda al frente de {} en {}.",
            post.name(),
            TOWN_NAMES[town]
        );
        let event = self.event_add(EventKind::Politics, Some(town), &actors, None, text);
        self.posts[town][post as usize] = Some(Holder {
            person,
            since: self.day,
            owed: 0,
            event,
        });
        let Some(ruler) = ruler else {
            return;
        };
        let rule = &rules().feelings;
        people::change_opinion(&mut self.lives[person].opinions, ruler, rule.named);
        let Some(tie) = self.kinship(world, ruler, person) else {
            return;
        };
        let Some((ability, std::cmp::Reverse(passed))) = better else {
            return;
        };
        if ability < self.knack(person, post) + rule.passed_over_gap {
            return;
        }
        people::change_opinion(&mut self.lives[passed].opinions, ruler, rule.passed_over);
        let friends: Vec<usize> = self.lives[passed]
            .opinions
            .iter()
            .filter(|&&(id, value)| value >= rule.friend_from && id != ruler && id != person)
            .map(|&(id, _)| id)
            .filter(|&id| world.people[id].died.is_none())
            .collect();
        for friend in friends {
            people::change_opinion(
                &mut self.lives[friend].opinions,
                ruler,
                rule.friend_of_passed,
            );
        }
        let text = format!(
            "{} sabía más y se quedó sin el cargo: era para {name}, {tie} de quien gobierna.",
            world.people[passed].name(passed)
        );
        self.event_add(
            EventKind::Politics,
            Some(town),
            &[passed, person, ruler],
            Some(event),
            text,
        );
    }

    /// The ruler takes a post back.
    pub(in super::super) fn leave_post(&mut self, world: &World, town: usize, post: Post) {
        let Some(holder) = self.posts[town][post as usize].take() else {
            return;
        };
        self.settle(town, holder);
        let ruler = self.seat(town).map(|seat| seat.ruler);
        let text = format!(
            "{} deja de estar al frente de {} en {}: se le retira el cargo.",
            world.people[holder.person].name(holder.person),
            post.name(),
            TOWN_NAMES[town]
        );
        let actors: Vec<usize> = std::iter::once(holder.person).chain(ruler).collect();
        let cause = Some(holder.event);
        self.event_add(EventKind::Politics, Some(town), &actors, cause, text);
        if let Some(ruler) = ruler {
            people::change_opinion(
                &mut self.lives[holder.person].opinions,
                ruler,
                rules().feelings.dismissed,
            );
        }
    }

    /// Posts whose holder died, left, grew old or came to rule are empty the same day.
    pub(in super::super) fn end_posts(&mut self, world: &World) {
        if !self.posts_on {
            return;
        }
        for town in 0..self.town_count {
            for post in Post::ALL {
                let Some(holder) = self.holder(town, post) else {
                    continue;
                };
                if let Some(end) = self.end_of(world, town, holder.person) {
                    self.posts[town][post as usize] = None;
                    self.settle(town, holder);
                    self.tell_end(world, town, post, holder, end);
                }
            }
        }
    }

    fn end_of(&self, world: &World, town: usize, person: usize) -> Option<End> {
        let resident = &world.people[person];
        if resident.died.is_some() {
            Some(End::Dead)
        } else if resident.town != town {
            Some(End::Moved)
        } else if self.seat(town).is_some_and(|seat| seat.ruler == person) {
            Some(End::Rules)
        } else if resident.age(self.day / DAYS_PER_MONTH) >= rules().retire_age {
            Some(End::Old)
        } else {
            None
        }
    }

    fn tell_end(&mut self, world: &World, town: usize, post: Post, holder: Holder, end: End) {
        let person = holder.person;
        let (why, kind) = match end {
            End::Dead => ("tras su muerte", Some(EventKind::Death)),
            End::Moved => ("al irse del pueblo", Some(EventKind::Relocation)),
            End::Old => ("por la edad", None),
            End::Rules => ("al tomar el gobierno", Some(EventKind::Politics)),
        };
        // What ended it is in the person's own history; age has no event, so the naming stands in.
        let since = holder.since;
        let own = kind.and_then(|kind| {
            self.lives[person]
                .history
                .iter()
                .rev()
                .copied()
                .find(|&event| self.events[event].kind == kind && self.events[event].day >= since)
        });
        // A charter moves people without a line in each one's history.
        let charter = || {
            let home = world.people[person].town;
            self.charters
                .iter()
                .find(|one| end == End::Moved && one.town == home && one.day >= since)
                .map(|one| one.event)
        };
        let cause = own.or_else(charter).unwrap_or(holder.event);
        let text = format!(
            "Nadie está al frente de {} en {}: {} deja el cargo {why}.",
            post.name(),
            TOWN_NAMES[town],
            world.people[person].name(person)
        );
        self.event_add(
            EventKind::Politics,
            Some(town),
            &[person],
            Some(cause),
            text,
        );
    }

    /// Month's end: each post's wage, or as much of it and of what is owed as the treasury holds.
    pub(in super::super) fn monthly_posts(&mut self, world: &World) {
        if !self.posts_on {
            return;
        }
        self.end_posts(world);
        for town in 0..self.town_count {
            let wage = self.post_wage(town);
            let ruler = self.seat(town).map(|seat| seat.ruler);
            for post in Post::ALL {
                if let Some(mut holder) = self.holder(town, post) {
                    holder.owed = (holder.owed + wage).min(wage * rules().owed_months);
                    let paid = self.settle(town, holder);
                    holder.owed -= paid;
                    self.posts[town][post as usize] = Some(holder);
                    let kin = ruler.and_then(|r| self.kinship(world, r, holder.person));
                    self.post_totals.held += 1;
                    self.post_totals.kin += u32::from(kin.is_some());
                    self.post_totals.paid += paid;
                } else if ruler.is_some() && self.has_place_for(town, post) {
                    self.post_totals.empty += 1;
                }
            }
        }
    }

    /// A post's wage for a month at today's bread.
    pub fn post_wage(&self, town: usize) -> u64 {
        rules().wage_bread_days * u64::from(self.markets[town].price)
    }

    /// Pays what a holder is owed as far as the treasury goes; what is left of it is theirs to
    /// wait for, and is lost when the post ends.
    fn settle(&mut self, town: usize, holder: Holder) -> u64 {
        let home = self.lives[holder.person].household;
        if self.homes[home].members.is_empty() {
            return 0;
        }
        let paid = holder.owed.min(self.treasury[town]);
        self.treasury[town] -= paid;
        self.homes[home].coins += paid;
        paid
    }
}

impl World {
    /// The campaign, when this town's ruler can give and take posts.
    fn ruled_posts(&self, town: usize) -> Result<&Campaign, &'static str> {
        let campaign = self
            .campaign()
            .filter(|campaign| campaign.posts_enabled())
            .ok_or("En esta partida no hay cargos.")?;
        let place = self.towns().get(town).ok_or("Pueblo inválido.")?;
        if self.finished() || place.population == 0 {
            return Err("En este pueblo ya no hay a quién mandar.");
        }
        if campaign.seat(town).is_none() {
            return Err("Nadie gobierna este pueblo todavía.");
        }
        if campaign.inputs.len() >= MAX_INPUTS {
            return Err("Se alcanzó el límite de órdenes.");
        }
        Ok(campaign)
    }

    /// Whether a person can be put at the head of a post now.
    pub fn can_name_to_post(
        &self,
        town: usize,
        post: Post,
        person: usize,
    ) -> Result<(), &'static str> {
        let campaign = self.ruled_posts(town)?;
        campaign.fit_for_office(self, town, person)?;
        if Post::ALL
            .iter()
            .filter_map(|&post| campaign.holder(town, post))
            .any(|holder| holder.person == person)
        {
            return Err("Esa persona ya tiene un cargo.");
        }
        if !campaign.has_place_for(town, post) {
            return Err("Este pueblo no tiene mar donde pescar.");
        }
        Ok(())
    }

    /// Puts a resident at the head of a post, in place of whoever held it.
    pub fn name_to_post(
        &mut self,
        town: usize,
        post: Post,
        person: usize,
    ) -> Result<(), &'static str> {
        self.can_name_to_post(town, post, person)?;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated post");
        campaign.take_post(self, town, post, person);
        campaign.note_player_order(town);
        campaign.inputs.push(Input::Name {
            tick,
            town,
            post,
            person,
        });
        self.campaign = Some(campaign);
        Ok(())
    }

    /// Whether a post can be taken back now.
    pub fn can_dismiss(&self, town: usize, post: Post) -> Result<(), &'static str> {
        if self.ruled_posts(town)?.holder(town, post).is_none() {
            return Err("Nadie tiene ese cargo.");
        }
        Ok(())
    }

    /// Takes a post back from whoever holds it.
    pub fn dismiss(&mut self, town: usize, post: Post) -> Result<(), &'static str> {
        self.can_dismiss(town, post)?;
        let tick = self.tick();
        let mut campaign = self.campaign.take().expect("validated post");
        campaign.leave_post(self, town, post);
        campaign.note_player_order(town);
        campaign.inputs.push(Input::Dismiss { tick, town, post });
        self.campaign = Some(campaign);
        Ok(())
    }
}
