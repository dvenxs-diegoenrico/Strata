//! Rumors (DESIGN §4.4 and §6.6), first slice. A crime leaves a belief behind: the victim
//! suspects someone. When the watch saw the thief the belief is true; when it did not, the victim
//! may suspect the wrong neighbour, so a false belief starts. People pass their strongest belief
//! to someone they have an opinion of; the listener believes it with the teller's confidence,
//! holds it a little less firmly, and thinks worse of the person it names. A belief fades each
//! week unless it is retold.
//!
//! No money moves here. Its own stream (`campaign.rumor`) is drawn only when the rule set is on,
//! so games created before it replay exactly as they did.
use super::people::change_opinion;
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
}

/// One suspicion going around: whom it names and whether it is true.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tale {
    pub subject: usize,
    pub culprit: usize,
    pub origin: usize,
    pub believers: u32,
    event: usize,
}

impl Tale {
    pub fn is_false(&self) -> bool {
        self.subject != self.culprit
    }
}

/// What one person believes about a tale, from 0 to 100.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Hearsay {
    tale: usize,
    strength: u8,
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

    fn learn(&mut self, person: usize, tale: usize, strength: u8) -> bool {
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

    /// Start a tale in the victim's head for each offence, then let the week's gossip run.
    pub(super) fn weekly_rumors(&mut self, world: &mut World, offences: Vec<Offence>) {
        if !self.rumors {
            return;
        }
        let rule = rules();
        let rng = world.rng.stream("campaign.rumor").expect("rumor stream");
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
            });
            self.rumor_totals.started += 1;
            self.rumor_totals.false_started += u32::from(subject != offence.thief);
            let tale = self.tales.len() - 1;
            self.learn(offence.victim, tale, strength);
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
            let Some(&told) = self.hearsay[&holder].iter().max_by_key(|h| h.strength) else {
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
            self.rumor_totals.retold += 1;
            if u32::from(roll(rng, 100) as u8) >= u32::from(told.strength) {
                continue;
            }
            let strength = (u32::from(told.strength) * rule.retain_percent / 100) as u8;
            // A reader who finds the gazette says otherwise does not take a false tale in.
            if self.tales[told.tale].is_false() && self.checks_tale(town, peer, told.tale) {
                self.rumor_totals.checked += 1;
                continue;
            }
            if strength < rule.min_strength || !self.learn(peer, told.tale, strength) {
                continue;
            }
            self.rumor_totals.believed += 1;
            let tale = &self.tales[told.tale];
            self.rumor_totals.false_believed += u32::from(tale.is_false());
            let (origin, believers, event) = (tale.origin, tale.believers, tale.event);
            change_opinion(
                &mut self.lives[peer].opinions,
                subject,
                -((told.strength / rule.opinion_divisor) as i8),
            );
            self.shift_standing(subject, [0, rule.town_standing]);
            if believers == rule.town_talk_believers {
                let named = world.people[subject].name(subject);
                self.event_add(
                    EventKind::Rumor,
                    Some(town),
                    &[subject],
                    Some(event),
                    format!(
                        "En {} se habla de {named} y del hurto ({origin}).",
                        TOWN_NAMES[town]
                    ),
                );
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Twelve neighbours who all know the first one; the first believes a false tale about the last.
    fn gossip() -> (World, Campaign, Vec<usize>) {
        let options = CampaignOptions {
            careers: false,
            trade: false,
            state: true,
            justice: true,
            rumors: true,
            unrest: false,
            polity: false,
            council: false,
            rebellion: false,
            diplomacy: false,
            migration: false,
            funerals: false,
            floods: false,
            spoilage: false,
            epidemics: false,
            volcano: false,
            fire: false,
            damage: false,
            aftermath: false,
            economy: false,
            traits: false,
            era_rules: false,
            discoveries: false,
            land: false,
            offices: false,
            later_eras: false,
            letters: false,
            politics: false,
            learned_health: false,
            treasury: false,
            posito: false,
            hamlets: false,
            building: false,
            husbandry: false,
            wounds: false,
            largesse: false,
            charters: false,
            districts: false,
            empty_hamlets: false,
            indexation: false,
            ecology: false,
            mint: false,
            price_signal: false,
            diseases: false,
            climate: false,
            diet: false,
            credit: false,
            choices: false,
            necessity: false,
            psyche: false,
            codes: false,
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
        };
        campaign.day = 1; // not a fading day
        campaign.weekly_rumors(&mut world, vec![offence]);
        let tale = campaign.tales().last().unwrap();
        assert!(!tale.is_false() && tale.subject == folk[2]);
        assert_eq!(campaign.belief(folk[3], campaign.tales().len() - 1), 100);
    }
}
