//! What a child does about each surprise, and the card the player sees.
use super::super::super::wording::{self, *};
use super::*;

/// Answers, in the order of each card.
pub(super) const CARE: usize = 0;
pub(super) const TELL: usize = 0;
pub(super) const QUIET: usize = 1;
pub(super) const ACCEPT: usize = 0;
pub(super) const FACE: usize = 0;
pub(super) const TELL_HOME: usize = 1;
pub(super) const WRITE: usize = 1;
pub(super) const BYE: usize = 0;

/// What each answer is to whoever it is news for (`Campaign::psyche_tone`): done for the other one,
/// a friend seen off, something dared, the other one let down, and the truth told of them.
const KINDNESS: i8 = 1;
const GOODBYE: i8 = 2;
const DARED: i8 = 3;
const FAILED: i8 = -3;
const TOLD_ON: i8 = -4;

/// Places of the needs.
const ENERGY: usize = 1;
const COMPANY: usize = 2;

impl Campaign {
    pub(in super::super) fn act_young(
        &mut self,
        world: &World,
        child: usize,
        what: Young,
        option: usize,
    ) {
        let name = world.people[child].name(child);
        let other = what.other();
        let its = world.people[other].name(other);
        let option = match self.young_blocked(world, child, what)[option] {
            // Only character can come here: what it would do cannot be done.
            Some(_) => match what {
                Young::Goodbye { .. } => BYE,
                _ => young().of(what.kind()).3.len() - 1,
            },
            None => option,
        };
        match what {
            Young::SickParent { parent } => {
                let rule = &young().sick_parent;
                let cause = self.lives[parent].illness_event();
                if option != CARE {
                    self.move_opinion(parent, child, rule.neglect_opinion);
                    let text = format!("{name}{WENT_ON}{its} estaba en cama.");
                    let event = self.told(world, &[child, parent], cause, text);
                    self.psyche_tone(event, FAILED);
                    return;
                }
                let life = &mut self.lives[parent];
                // Never past tomorrow, nor any later than it was.
                let sooner = life.illness_until.saturating_sub(rule.care_days);
                life.illness_until = sooner.max(self.day + 1).min(life.illness_until);
                self.move_opinion(parent, child, rule.care_opinion);
                self.move_need(child, ENERGY, rule.care_energy);
                self.move_need(child, COMPANY, rule.care_company);
                let text = format!("{name}{CARED}{its}.");
                let event = self.told(world, &[child, parent], cause, text);
                self.psyche_tone(event, KINDNESS);
            }
            Young::Blamed {
                sibling,
                mate,
                parent,
            } => {
                let rule = &young().blamed;
                let mate = world.people[mate].name(mate);
                let text = match option {
                    TELL => {
                        self.move_opinion(sibling, child, rule.tell_sibling);
                        self.move_opinion(parent, sibling, rule.tell_parent);
                        format!("{name}{TOLD}{mate} fue {its}.")
                    }
                    QUIET => {
                        self.move_opinion(parent, child, rule.quiet_parent);
                        format!("{name}{KEPT_QUIET}{its} con {mate}.")
                    }
                    _ => {
                        self.move_opinion(sibling, child, rule.take_sibling);
                        self.move_opinion(parent, child, rule.take_parent);
                        format!("{name}{TOOK_IT}{its} con {mate}.")
                    }
                };
                let event = self.told(world, &[child, sibling], None, text);
                match option {
                    TELL => self.psyche_tone(event, TOLD_ON),
                    QUIET => {}
                    _ => self.psyche_tone(event, KINDNESS),
                }
            }
            Young::Dare { mate, hurt } => {
                let rule = &young().dare;
                if option != ACCEPT {
                    self.move_opinion(mate, child, rule.laugh_opinion);
                    let text = format!("{name}{LAUGHED}{its}.");
                    self.told(world, &[child, mate], None, text);
                    return;
                }
                self.move_opinion(mate, child, rule.accept_opinion);
                let text = format!("{name}{ACCEPTED}{its}.");
                let event = self.told(world, &[child, mate], None, text);
                self.psyche_tone(event, DARED);
                self.hurt_child(world, child, hurt, event, "en el reto");
            }
            Young::Bully { rival, hurt } => self.act_bully(world, child, [rival, option], hurt),
            Young::Goodbye { friend, to, .. } => {
                let rule = &young().goodbye;
                let town = TOWN_NAMES[to];
                let text = match option {
                    BYE | WRITE => {
                        let more = if option == WRITE {
                            self.move_need(child, ENERGY, rule.write_energy);
                            rule.write_opinion
                        } else {
                            rule.bye_opinion
                        };
                        self.move_need(child, COMPANY, rule.bye_company);
                        self.move_opinion(child, friend, more);
                        self.move_opinion(friend, child, more);
                        if option == WRITE {
                            format!("{name} y {its}, que se va a {town}, prometieron escribirse.")
                        } else {
                            format!("{name} salió a despedir a {its}, que se va a {town}.")
                        }
                    }
                    _ => {
                        self.move_opinion(friend, child, rule.away_opinion);
                        format!("{name} no salió a despedir a {its}, que se va a {town}.")
                    }
                };
                let cause = self.leaving_event(friend);
                let event = self.told(world, &[child, friend], cause, text);
                let went = matches!(option, BYE | WRITE);
                self.psyche_tone(event, if went { GOODBYE } else { FAILED });
            }
        }
    }

    fn act_bully(
        &mut self,
        world: &World,
        child: usize,
        [rival, option]: [usize; 2],
        hurt: Option<u32>,
    ) {
        let rule = &young().bully;
        let [name, its] = [child, rival].map(|id| world.people[id].name(id));
        let who = [child, rival];
        match option {
            FACE if hurt.is_none() => {
                self.move_opinion(rival, child, rule.face_opinion);
                let text = format!("{name} plantó cara a {its}, que se lo respeta.");
                let event = self.told(world, &who, None, text);
                self.psyche_tone(event, DARED);
            }
            FACE => {
                self.move_opinion(rival, child, rule.lose_opinion);
                let text = format!("{name} plantó cara a {its} y salió perdiendo.");
                let event = self.told(world, &who, None, text);
                self.psyche_tone(event, DARED);
                self.hurt_child(world, child, hurt, event, "en la pelea");
            }
            TELL_HOME => {
                self.move_opinion(rival, child, rule.tell_opinion);
                self.move_need(child, COMPANY, rule.tell_company);
                let peers = self.lives[child].opinions.iter();
                let friends: Vec<usize> = peers
                    .filter(|&&(peer, opinion)| opinion >= 50 && self.is_young(world, peer))
                    .map(|&(peer, _)| peer)
                    .collect();
                for friend in friends {
                    self.move_opinion(friend, child, rule.tell_friends);
                }
                let text = format!("{name} contó en casa que {its} se mete con quien puede.");
                self.told(world, &who, None, text);
            }
            _ => {
                self.move_need(child, COMPANY, rule.away_company);
                let text = format!("{name} evita cruzarse con {its}.");
                self.told(world, &who, None, text);
            }
        }
    }

    fn move_need(&mut self, id: usize, need: usize, change: i32) {
        let need = &mut self.lives[id].needs[need];
        *need = (i32::from(*need) + change).clamp(0, 255) as u8;
    }

    /// A wound, unless they carry some illness already.
    fn hurt_child(
        &mut self,
        world: &World,
        child: usize,
        days: Option<u32>,
        cause: usize,
        how: &str,
    ) {
        let Some(days) = days.filter(|_| self.lives[child].condition.is_none()) else {
            return;
        };
        let person = &world.people[child];
        let text = format!("{} se hizo una herida {how}.", person.name(child));
        let town = Some(person.town);
        let event = self.event_add(EventKind::Illness, town, &[child], Some(cause), text);
        self.injure(child, self.day + days, event);
        self.moments.young.totals.hurt += 1;
    }

    /// The event that tells of this person's last move.
    fn leaving_event(&self, person: usize) -> Option<usize> {
        let told = self.lives[person].history.iter().rev().copied();
        told.take(20)
            .find(|&event| self.events[event].kind == EventKind::Relocation)
    }

    /// Whether someone in this person's home can write.
    fn letters_at_home(&self, person: usize) -> bool {
        let home = &self.homes[self.lives[person].household];
        home.members.iter().any(|&id| self.reads(id))
    }

    /// Why each answer cannot be given now; the third is not there on the cards of two.
    fn young_blocked(&self, world: &World, child: usize, what: Young) -> [Option<&'static str>; 3] {
        let mut blocked = [None; 3];
        match what {
            Young::Goodbye { friend, .. }
                if !(self.letters_at_home(child) && self.letters_at_home(friend)) =>
            {
                blocked[WRITE] = Some(young().goodbye.no_letters.as_str());
            }
            Young::Bully { .. } => {
                let mut home = self.homes[self.lives[child].household].members.iter();
                if !home.any(|&id| world.people[id].age(world.month) >= 16) {
                    blocked[TELL_HOME] = Some(young().bully.nobody.as_str());
                }
            }
            _ => {}
        }
        blocked
    }

    pub(in super::super) fn young_face(&self, world: &World, child: usize, what: Young) -> Face {
        let rule = young();
        let name = |id: usize| world.people[id].name(id);
        // The mother comes first among the parents.
        let called = |parent: usize| {
            let parents = world.people[child].parents;
            let word = if parents.is_some_and(|parents| parents[0] == parent) {
                "su madre"
            } else {
                "su padre"
            };
            format!("{word}, {},", name(parent))
        };
        let mut words = vec![("{name}", name(child))];
        let ways = wording::wordings();
        let situation = match what {
            Young::SickParent { parent } => {
                let ill = self.lives[parent].condition;
                let ill = ill.map_or("", |ill| ill.told()).to_owned();
                words.extend([
                    ("{parent}", capital(&called(parent))),
                    ("{illness}", ill),
                    ("{days}", rule.sick_parent.care_days.to_string()),
                ]);
                let before = self.answered_before(child, Some(parent), &[CARED, WENT_ON]);
                words.push(("{last}", ways.sick_parent.ending(before).into()));
                ways.sick_parent
                    .pick(&rule.sick_parent.situation, child, before)
            }
            Young::Blamed {
                sibling,
                mate,
                parent,
            } => {
                words.extend([
                    ("{sibling}", name(sibling)),
                    ("{mate}", name(mate)),
                    ("{parent}", called(parent)),
                ]);
                let answers = [TOLD, KEPT_QUIET, TOOK_IT];
                let before = self.answered_before(child, Some(sibling), &answers);
                words.push(("{last}", ways.blamed.ending(before).into()));
                ways.blamed.pick(&rule.blamed.situation, child, before)
            }
            Young::Dare { mate, .. } => {
                words.push(("{mate}", name(mate)));
                // Whoever dared them before, it is another dare.
                let before = self.answered_before(child, None, &[ACCEPTED, LAUGHED]);
                ways.dare.pick(&rule.dare.situation, child, before)
            }
            Young::Bully { rival, .. } => {
                words.push(("{rival}", name(rival)));
                rule.bully.situation.as_str()
            }
            Young::Goodbye { friend, to, .. } => {
                words.extend([
                    ("{friend}", name(friend)),
                    ("{town}", TOWN_NAMES[to].into()),
                ]);
                rule.goodbye.situation.as_str()
            }
        };
        let fill = |text: &str| wording::fill(text, &words);
        let (_, _, _, choices) = rule.of(what.kind());
        let risk = self.young_risk(world, child, what);
        Face {
            choices,
            situation: fill(situation),
            costs: choices.iter().map(|choice| fill(&choice.cost)).collect(),
            blocked: self.young_blocked(world, child, what)[..choices.len()].to_vec(),
            risk: match what {
                Young::Dare { .. } | Young::Bully { .. } => {
                    vec![(0, super::super::rules::rules().risk(u64::from(risk)))]
                }
                _ => vec![],
            },
        }
    }
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}
