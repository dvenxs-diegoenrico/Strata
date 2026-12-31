//! Rumors (DESIGN §4.4 and §6.6), first slice. A crime leaves a belief behind: the victim
//! suspects someone. When the watch saw the thief the belief is true; when it did not, the victim
//! may suspect the wrong neighbour, so a false belief starts. People pass their strongest belief
//! to someone they have an opinion of; the listener believes it with the teller's confidence,
//! holds it a little less firmly, and thinks worse of the person it names. A belief fades each
//! week unless it is retold.
//!
//! No money moves here. Its own stream (`campaign.rumor`) is drawn only when the rule set is on,
//! so games created before it replay exactly as they did.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Rules {
    suspect_permille: u64,
    mistake_permille: u64,
    noticed_strength: u8,
    unseen_strength: u8,
    retain_percent: u32,
    min_strength: u8,
    weekly_fade: u8,
    opinion_divisor: u8,
    max_held: usize,
    town_standing: i8,
    town_talk_believers: u32,
}

fn rules() -> &'static Rules {
    static RULES: OnceLock<Rules> = OnceLock::new();
    RULES.get_or_init(|| {
        let rules: Rules = serde_json::from_str(include_str!("../../../../data/world/rumors.json"))
            .expect("Strata rumor data");
        assert!(rules.suspect_permille <= 1_000 && rules.mistake_permille <= 1_000);
        assert!(rules.retain_percent <= 100 && rules.opinion_divisor > 0 && rules.max_held > 0);
        rules
    })
}

/// A crime as the watch and the victim saw it, handed to the rumor system at the week's end.
#[derive(Debug, Clone, Copy)]
pub(super) struct Offence {
    pub thief: usize,
    pub victim: usize,
    pub crime: usize,
    pub town: usize,
    pub noticed: bool,
    /// Coins gone from the victim's home: none when the thief was seen.
    pub taken: u64,
}

/// One suspicion going around: whom it names and whether it is true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tale {
    pub subject: usize,
    pub culprit: usize,
    pub origin: usize,
    pub believers: u32,
    pub(super) event: usize,
    /// Coins missed from the home robbed: none when the thief was seen.
    pub(super) taken: u64,
}

impl Tale {
    pub fn is_false(&self) -> bool {
        self.subject != self.culprit
    }
}

/// What one person believes about a tale, from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hearsay {
    pub(super) tale: usize,
    pub(super) strength: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RumorTotals {
    pub started: u32,
    pub false_started: u32,
    pub retold: u32,
    pub believed: u32,
    pub false_believed: u32,
    /// False tales a reader checked against the gazette and did not believe (letters ladder).
    pub checked: u32,
}

/// How firmly a listener holds what they are told this firmly.
pub(super) fn left_to_listener(firmly: u32) -> u8 {
    (firmly * rules().retain_percent / 100) as u8
}

/// Whether anybody still holds a tale this loosely.
pub(super) fn is_kept(strength: u8) -> bool {
    strength >= rules().min_strength
}

impl Campaign {
    pub fn rumors_enabled(&self) -> bool {
        self.rumors
    }

    pub fn rumor_totals(&self) -> RumorTotals {
        self.rumor_totals
    }

    pub fn tales(&self) -> &[Tale] {
        &self.tales
    }

    /// How firmly a person believes a tale, 0 when they have not heard it.
    pub fn belief(&self, person: usize, tale: usize) -> u8 {
        self.hearsay
            .get(&person)
            .and_then(|held| held.iter().find(|h| h.tale == tale))
            .map_or(0, |h| h.strength)
    }

    pub(super) fn learn(&mut self, person: usize, tale: usize, strength: u8) -> bool {
        let max = rules().max_held;
        let held = self.hearsay.entry(person).or_default();
        if let Some(known) = held.iter_mut().find(|h| h.tale == tale) {
            known.strength = known.strength.max(strength);
            return false;
        }
        if held.len() >= max {
            return false;
        }
        held.push(Hearsay { tale, strength });
        self.tales[tale].believers += 1;
        true
    }

    /// The firmest tale someone could tell this person: not about either, and new to them.
    pub(super) fn news_for(
        &self,
        people: &[Person],
        teller: usize,
        peer: usize,
    ) -> Option<Hearsay> {
        let held = self.hearsay.get(&teller)?.iter();
        held.filter(|told| self.worth_telling(people, teller, **told))
            .filter(|told| ![teller, peer].contains(&self.tales[told.tale].subject))
            .filter(|told| self.belief(peer, told.tale) == 0)
            .max_by_key(|told| told.strength)
            .copied()
    }

    /// `teller` tells `peer` a tale. With this throw of a hundred they believe it or not, a little less firmly
    /// than the teller, and then think worse of whom it names. Whether they came to believe it.
    pub(super) fn retell(
        &mut self,
        people: &[Person],
        [teller, peer]: [usize; 2],
        told: Hearsay,
        dice: u32,
    ) -> bool {
        let rule = rules();
        let town = people[peer].town;
        let subject = self.tales[told.tale].subject;
        self.rumor_totals.retold += 1;
        if dice >= u32::from(told.strength) {
            return false;
        }
        let firmly = self.told_firmly(people, teller, told);
        let strength = left_to_listener(firmly);
        // A reader who finds the gazette says otherwise does not take a false tale in.
        if self.tales[told.tale].is_false() && self.checks_tale(town, peer, told.tale) {
            self.rumor_totals.checked += 1;
            return false;
        }
        if !is_kept(strength) || !self.learn(peer, told.tale, strength) {
            return false;
        }
        self.rumor_totals.believed += 1;
        let tale = &self.tales[told.tale];
        self.rumor_totals.false_believed += u32::from(tale.is_false());
        let (believers, event) = (tale.believers, tale.event);
        let thinks = -((firmly / u32::from(rule.opinion_divisor)) as i8);
        self.move_opinion(peer, subject, thinks);
        self.shift_standing(subject, [0, rule.town_standing]);
        if believers == rule.town_talk_believers {
            let named = people[subject].name(subject);
            self.event_add(
                EventKind::Rumor,
                Some(town),
                &[subject],
                Some(event),
                format!("En {} se habla de {named} y de un hurto.", TOWN_NAMES[town]),
            );
        }
        true
    }

    /// Start a tale in the victim's head for each offence, let the week's gossip run, and then hear
    /// whoever those tales, or those enough people believe by now, name (`moments/accusation.rs`).
    pub(super) fn weekly_rumors(&mut self, world: &mut World, offences: Vec<Offence>) {
        if !self.rumors {
            return;
        }
        let rule = rules();
        let rng = world.rng.stream("campaign.rumor").expect("rumor stream");
        let mut accusations = Vec::new();
        for offence in offences {
            let (culprit, strength) = if offence.noticed {
                (offence.thief, rule.noticed_strength)
            } else if u64::from(roll(rng, 1_000)) < rule.suspect_permille {
                (offence.thief, rule.unseen_strength)
            } else {
                continue;
            };
            let mut subject = culprit;
            if !offence.noticed && u64::from(roll(rng, 1_000)) < rule.mistake_permille {
                for _ in 0..12 {
                    let pick = world.living[roll(rng, world.living.len() as u64) as usize];
                    if pick != offence.thief
                        && pick != offence.victim
                        && world.people[pick].town == offence.town
                    {
                        subject = pick;
                        break;
                    }
                }
            }
            let name = world.people[offence.victim].name(offence.victim);
            let named = world.people[subject].name(subject);
            let event = self.event_add(
                EventKind::Rumor,
                Some(offence.town),
                &[offence.victim, subject],
                Some(offence.crime),
                format!("{name} sospecha de {named} por el hurto."),
            );
            self.tales.push(Tale {
                subject,
                culprit: offence.thief,
                origin: offence.crime,
                believers: 0,
                event,
                taken: offence.taken,
            });
            self.rumor_totals.started += 1;
            self.rumor_totals.false_started += u32::from(subject != offence.thief);
            let tale = self.tales.len() - 1;
            self.learn(offence.victim, tale, strength);
            if !offence.noticed {
                accusations.push((tale, offence.victim));
            }
        }
        let weekday = self.day % DAYS_PER_WEEK;
        let holders: Vec<usize> = self.hearsay.keys().copied().collect();
        for holder in holders {
            if world.people[holder].died.is_some() {
                self.hearsay.remove(&holder);
                continue;
            }
            if self.lives[holder].offset != weekday {
                continue;
            }
            let held = self.hearsay[&holder].iter();
            let held = held.filter(|h| self.worth_telling(&world.people, holder, **h));
            let Some(&told) = held.max_by_key(|h| h.strength) else {
                continue;
            };
            let subject = self.tales[told.tale].subject;
            let town = world.people[holder].town;
            let peers: Vec<usize> = self.lives[holder]
                .opinions
                .iter()
                .map(|&(peer, _)| peer)
                .filter(|&peer| {
                    peer != subject
                        && world.people[peer].died.is_none()
                        && world.people[peer].town == town
                })
                .collect();
            if peers.is_empty() {
                continue;
            }
            let peer = peers[roll(rng, peers.len() as u64) as usize];
            let dice = roll(rng, 100);
            let believed = self.retell(&world.people, [holder, peer], told, dice);
            self.onlooker.saw_tale(TaleSeen {
                day: self.day,
                teller: holder,
                listener: peer,
                tale: self.tales[told.tale].event,
                believed,
            });
            if believed
                && self.believer_asks(told.tale)
                && world.people[peer].age(world.month) >= 16
            {
                accusations.push((told.tale, peer));
            }
        }
        if weekday == 0 {
            for held in self.hearsay.values_mut() {
                for h in held.iter_mut() {
                    h.strength = h.strength.saturating_sub(rule.weekly_fade);
                }
                held.retain(|h| h.strength >= rule.min_strength);
            }
            self.hearsay.retain(|_, held| !held.is_empty());
        }
        // After the gossip, as whoever is asked answers.
        self.ask_the_accused(world, accusations);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twelve neighbours who all know the first one; the first believes a false tale about the last.
    fn gossip() -> (World, Campaign, Vec<usize>) {
        let options = CampaignOptions {
            state: true,
            justice: true,
            rumors: true,
            ..CampaignOptions::NONE
        };
        let mut world = World::new_campaign_with_options(42, 1_100, Difficulty::Gentle, options);
        let mut campaign = world.campaign.take().unwrap();
        let town = world.people[world.living[0]].town;
        let folk: Vec<usize> = world
            .living
            .iter()
            .copied()
            .filter(|&id| world.people[id].town == town)
            .take(12)
            .collect();
        for &id in &folk {
            campaign.lives[id].opinions = folk
                .iter()
                .filter(|&&peer| peer != id)
                .map(|&peer| (peer, 5))
                .collect();
        }
        let (teller, subject) = (folk[0], folk[11]);
        campaign.tales.push(Tale {
            subject,
            culprit: folk[5],
            origin: 0,
            believers: 0,
            event: 0,
            taken: 0,
        });
        campaign.learn(teller, 0, 100);
        (world, campaign, folk)
    }

    fn weeks(world: &mut World, campaign: &mut Campaign, weeks: u32) {
        for _ in 0..weeks * DAYS_PER_WEEK {
            campaign.day += 1;
            campaign.weekly_rumors(world, Vec::new());
        }
    }

    #[test]
    fn a_false_tale_spreads_and_darkens_the_name_it_carries() {
        let (mut world, mut campaign, folk) = gossip();
        let subject = folk[11];
        let before = campaign.standing(subject);
        weeks(&mut world, &mut campaign, 6);
        assert!(campaign.tales[0].is_false());
        assert!(campaign.tales[0].believers >= 3, "{:?}", campaign.tales[0]);
        let totals = campaign.rumor_totals();
        assert!(totals.false_believed >= 2 && totals.believed == totals.false_believed);
        assert!(campaign.standing(subject)[1] < before[1]);
        let thinkers = folk
            .iter()
            .filter(|&&id| {
                campaign.lives[id]
                    .opinions
                    .iter()
                    .any(|&(peer, opinion)| peer == subject && opinion < 5)
            })
            .count();
        assert!(thinkers >= 2);
    }

    #[test]
    fn listeners_hold_a_tale_less_firmly_than_the_teller_and_it_fades() {
        let (mut world, mut campaign, folk) = gossip();
        weeks(&mut world, &mut campaign, 1);
        for &id in &folk[1..] {
            let held = campaign.belief(id, 0);
            assert!(held == 0 || held <= 70, "{held}");
        }
        // With nobody to retell it, it dies out.
        for &id in &folk {
            campaign.lives[id].opinions.clear();
        }
        weeks(&mut world, &mut campaign, 40);
        assert!(folk.iter().all(|&id| campaign.belief(id, 0) == 0));
    }

    #[test]
    fn a_true_crime_in_the_watch_log_starts_a_true_tale() {
        let (mut world, mut campaign, folk) = gossip();
        let offence = Offence {
            thief: folk[2],
            victim: folk[3],
            crime: 0,
            town: world.people[folk[2]].town,
            noticed: true,
            taken: 0,
        };
        campaign.day = 1; // not a fading day
        campaign.weekly_rumors(&mut world, vec![offence]);
        let tale = campaign.tales().last().unwrap();
        assert!(!tale.is_false() && tale.subject == folk[2]);
        assert_eq!(campaign.belief(folk[3], campaign.tales().len() - 1), 100);
    }
}
