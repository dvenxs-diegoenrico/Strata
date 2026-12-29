//! What a long mourning comes to in a few, a year or more after the death, by who they are and whom
//! they blame: they are consumed by whoever they hold guilty, bury themselves in work, or shut
//! themselves away. It ends with the mourning, by what lifts it (`mourning.rs`), and that is told.
use super::crises::{Crisis, Over};
use super::mourning::Grief;
use super::rules::rules;
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extreme {
    /// They live for whoever they hold guilty: a person, the ruler or God.
    Blame,
    /// They work without rest, and what they carry never drains.
    Toil,
    /// They stay at home and see nobody.
    Shut,
}

impl Extreme {
    pub const ALL: [Self; 3] = [Self::Blame, Self::Toil, Self::Shut];

    /// Its id in the data.
    pub fn key(self) -> &'static str {
        ["blame", "toil", "shut"][self as usize]
    }
}

/// Whom somebody holds guilty of a death.
enum Guilty {
    Person(usize),
    Ruler(usize),
    God,
}

impl Campaign {
    /// Those in a long mourning for a year come to what their character leads them to, if anywhere:
    /// once for each loss, and one at a time.
    pub(super) fn go_to_extremes(&mut self, world: &World, person: usize) {
        let rule = &rules().mourning;
        let mind = &self.psyche.minds[person];
        if mind.extreme().is_some()
            || world.people[person].age(self.day / DAYS_PER_MONTH) < rule.extreme_age
        {
            return;
        }
        let ripe = |grief: &&Grief| grief.is_long() && self.day >= grief.day + rule.extreme_after;
        let Some(&grief) = mind.griefs.iter().find(ripe) else {
            return;
        };
        let suits = |extreme: Extreme| rule.extremes[extreme as usize].suits(&mind.character);
        let guilty = self.guilty(world, person, &grief);
        if let Some(guilty) = guilty.filter(|_| suits(Extreme::Blame)) {
            self.be_consumed(world, person, &grief, &guilty);
        } else if let Some(extreme) = [Extreme::Toil, Extreme::Shut]
            .into_iter()
            .find(|e| suits(*e))
        {
            let text = &rule.extremes[extreme as usize].text;
            let told = self.tell_of_mourning(world, text, &grief, person, grief.event);
            self.enter(person, &grief, extreme, told);
            if extreme == Extreme::Shut {
                self.cool_towards_others(person, told);
            }
        }
    }

    fn enter(&mut self, person: usize, grief: &Grief, extreme: Extreme, told: usize) {
        self.psyche.mourning.extremes[extreme as usize] += 1;
        let mut griefs = self.psyche.minds[person].griefs.iter_mut();
        let theirs = griefs.find(|of| of.event == grief.event);
        theirs.expect("they mourn them").extreme = Some((extreme, told));
    }

    /// Whom this person can hold guilty of a death: somebody alive whom they know to be behind it,
    /// or the ruler or God, when that is whom they have blamed since. Nobody else.
    fn guilty(&self, world: &World, person: usize, grief: &Grief) -> Option<Guilty> {
        let rule = &rules().mourning;
        let next = |event: &&Event| event.cause.map(|cause| &self.events[cause]);
        let chain = std::iter::successors(Some(&self.events[grief.event]), next)
            .skip(1)
            .take(rules().appraisal.cause_steps);
        let mut behind = chain
            .filter(|event| rule.culprits.contains(&event.kind))
            .filter(|event| self.known(person, event.id).is_some())
            .flat_map(|event| event.actors.iter().copied());
        let someone = behind.find(|&who| {
            who != person
                && who != grief.dead
                && world.people[who].died.is_none()
                && self.lives[who].household != self.lives[person].household
                && !self.psyche.minds[person].has_sworn(who)
        });
        if let Some(who) = someone {
            return Some(Guilty::Person(who));
        }
        let (_, memory) = self.death_memory(person, grief)?;
        match memory.latest.blame {
            // Whoever had no faith has none to lose.
            Blame::God
                if memory.feeling == Feeling::Anger
                    && self.psyche.minds[person].character[Disposition::Devotion as usize]
                        >= rule.faith_from =>
            {
                Some(Guilty::God)
            }
            Blame::Ruler => {
                let town = self.events[grief.event].town?;
                let ruler = self.seat(town)?.ruler;
                (ruler != person && world.people[ruler].died.is_none())
                    .then_some(Guilty::Ruler(ruler))
            }
            _ => None,
        }
    }

    /// Their memory of that death, or the one it renewed.
    fn death_memory(&self, person: usize, grief: &Grief) -> Option<(usize, &Memory)> {
        let memories = self.psyche.minds[person].memories.iter().enumerate();
        let mut deaths = memories.filter(|(_, memory)| memory.kind == EventKind::Death);
        deaths.find(|(_, of)| of.event == grief.event || of.latest.event == grief.event)
    }

    /// Consumed by it: a vow against somebody, the loss of a faith, or an anger at whoever rules.
    fn be_consumed(&mut self, world: &World, person: usize, grief: &Grief, guilty: &Guilty) {
        let memory = self.death_memory(person, grief).map(|(place, _)| place);
        let over = |other: Option<usize>| Over {
            memory,
            event: grief.event,
            other,
        };
        let told = match *guilty {
            Guilty::Person(who) => {
                if let Some(memory) = memory {
                    // From now on it is theirs.
                    let mind = &mut self.psyche.minds[person];
                    mind.memories[memory].blame = Blame::Person(who);
                    mind.tally();
                }
                self.go_through(world, person, Crisis::Vow, &over(Some(who)))
            }
            Guilty::God => self.go_through(world, person, Crisis::LossOfFaith, &over(None)),
            Guilty::Ruler(ruler) => {
                let text = &rules().mourning.extremes[Extreme::Blame as usize].text;
                let told = self.tell_of_mourning(world, text, grief, person, grief.event);
                let change = -rules().mourning.cools;
                self.move_opinion(person, ruler, change);
                self.give_reason(person, ruler, told, change);
                told
            }
        };
        self.enter(person, grief, Extreme::Blame, told);
    }

    /// Whoever sees nobody grows cold towards all but their own home, and this is why.
    fn cool_towards_others(&mut self, person: usize, told: usize) {
        let home = self.lives[person].household;
        let others = self.lives[person].opinions.iter();
        let others = others.filter(|&&(peer, by)| by > 0 && self.lives[peer].household != home);
        let others: Vec<(usize, i8)> = others.copied().collect();
        for (peer, by) in others {
            // They grow cold: they do not begin to hate.
            let change = -rules().mourning.cools.min(by);
            self.move_opinion(person, peer, change);
            if self.opinion(person, peer).is_some() {
                self.give_reason(person, peer, told, change);
            }
        }
    }

    pub(super) fn end_extreme(
        &mut self,
        world: &World,
        person: usize,
        grief: &Grief,
        extreme: Extreme,
        why: usize,
    ) {
        let text = &rules().mourning.extremes[extreme as usize].end;
        self.tell_of_mourning(world, text, grief, person, why);
    }

    pub(super) fn tell_of_mourning(
        &mut self,
        world: &World,
        text: &str,
        grief: &Grief,
        person: usize,
        why: usize,
    ) -> usize {
        let name = |id: usize| world.people[id].name(id);
        let text = text.replace("{nombre}", &name(person));
        let text = text.replace("{otro}", &name(grief.dead));
        let (town, actors) = (world.people[person].town, [person, grief.dead]);
        self.event_add(EventKind::Feeling, Some(town), &actors, Some(why), text)
    }
}

impl Mind {
    /// The extreme they are in, with the grief that brought them to it and when it was told.
    pub(super) fn extreme(&self) -> Option<(Extreme, &Grief, usize)> {
        let mut griefs = self.griefs.iter().filter(|grief| grief.is_long());
        griefs.find_map(|grief| grief.extreme.map(|(extreme, told)| (extreme, grief, told)))
    }

    /// Whoever lives for their blame is never less angry than this.
    pub(super) fn hold_on(&mut self) {
        if matches!(self.extreme(), Some((Extreme::Blame, ..))) {
            let felt = &mut self.feelings[Feeling::Anger as usize];
            *felt = (*felt).max(rules().mourning.anger);
        }
    }
}
