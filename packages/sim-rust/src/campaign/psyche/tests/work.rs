//! What work under the boss of a family's workshop leaves in people, told as that layer tells it
//! (`goods/workshops/bosses`).
use super::stress::feel;
use super::view::{name, view};
use super::*;

pub(super) const HARD: u8 = 90;
pub(super) const KIND: u8 = 10;

/// The mill of a home of the first town, where two of other homes work, with nobody thinking anything
/// of anybody.
#[derive(Clone)]
pub(super) struct Mill {
    pub(super) world: World,
    pub(super) boss: usize,
    first: usize,
    /// The last who came.
    pub(super) worker: usize,
}

pub(super) fn mill(greed: u8) -> Mill {
    mill_in(island(1_100), greed)
}

fn mill_in(mut world: World, greed: u8) -> Mill {
    let people = neighbours(&world, 0, 3);
    let (first, worker) = (people[1], people[2]);
    let home = world.campaign().unwrap().lives[people[0]].household;
    campaign(&mut world).homes[home].coins += 10_000;
    let boss = with(&mut world, |campaign, world| {
        campaign.test_family_mill(world, home, &[first, worker])
    });
    let campaign = campaign(&mut world);
    let life = &mut campaign.lives[boss];
    (life.values[0], life.values[6], life.traits[3]) = (greed, 100 - greed, 100 - greed);
    for id in [first, worker] {
        campaign.lives[id].condition = None;
    }
    campaign.psyche.seen = campaign.events.len();
    Mill {
        world,
        boss,
        first,
        worker,
    }
}

impl Mill {
    /// Somebody follows the boss: they are asked.
    fn followed(mut self) -> Self {
        campaign(&mut self.world).followed = Some(self.boss);
        self
    }

    /// Runs what the layer does; whoever is followed and asked answers this. The day is judged and
    /// the last event told of work is returned.
    pub(super) fn lives(
        &mut self,
        answer: Option<usize>,
        act: impl FnOnce(&mut Campaign, &mut World),
    ) -> usize {
        let boss = self.boss;
        with(&mut self.world, |campaign, world| {
            act(campaign, world);
            let asks = campaign.take_shop_asks();
            assert_eq!(asks.len(), usize::from(answer.is_some()));
            for ask in asks {
                campaign.run_shop(world, boss, &ask, answer.unwrap(), true);
            }
        });
        day_ends(&mut self.world);
        let mut events = self.world.campaign().unwrap().events.iter();
        let told = events.rfind(|event| event.kind == EventKind::Work);
        told.expect("told").id
    }

    /// The worker has been in bed as long as a boss waits.
    pub(super) fn ill(&mut self, answer: Option<usize>) -> usize {
        let worker = self.worker;
        campaign(&mut self.world).lives[worker].condition = Some(Condition::Fever);
        self.lives(answer, |campaign, world| {
            campaign.test_long_away(world, worker)
        })
    }

    /// Somebody of the worker's home dies, and they are away as long as a boss waits.
    pub(super) fn mourning(&mut self) -> usize {
        let worker = self.worker;
        let members = {
            let campaign = self.world.campaign().unwrap();
            &campaign.homes[campaign.lives[worker].household].members
        };
        let dead = *members.iter().rfind(|&&id| id != worker).unwrap();
        dies(&mut self.world, dead, DeathCause::OldAge, None);
        day_ends(&mut self.world);
        self.lives(None, |campaign, world| {
            campaign.test_long_away(world, worker)
        })
    }

    pub(super) fn cut(&mut self) -> usize {
        self.lives(None, |campaign, world| campaign.test_cuts(world, 0))
    }

    fn lean(&mut self, answer: Option<usize>) -> usize {
        self.lives(answer, |campaign, world| campaign.test_lean(world, 0))
    }

    pub(super) fn month(&mut self) -> usize {
        self.lives(None, |campaign, world| campaign.test_work_month(world, 0))
    }

    /// Everything somebody feels.
    pub(super) fn heart(&self, person: usize) -> Vec<(Feeling, u8)> {
        let all = Feeling::ALL.into_iter();
        all.map(|feeling| (feeling, feels(&self.world, person, feeling)))
            .filter(|&(_, level)| level > 0)
            .collect()
    }

    pub(super) fn thinks(&self, person: usize, of: usize) -> i8 {
        let opinion = self.world.campaign().unwrap().opinion(person, of);
        opinion.unwrap_or(0)
    }

    pub(super) fn reason(&self, person: usize, of: usize) -> Option<usize> {
        self.world.campaign().unwrap().opinion_reason(person, of)
    }

    fn text(&self, event: usize) -> &str {
        &self.world.campaign().unwrap().events[event].text
    }

    /// The words of the page for a feeling somebody has, made strong enough to say why.
    pub(super) fn about(&mut self, person: usize, feeling: Feeling) -> String {
        feel(&mut self.world, person, feeling, 200);
        self.said(person, feeling)
    }

    pub(super) fn said(&self, person: usize, feeling: Feeling) -> String {
        let page = view(&self.world, person);
        let mut lines = page.feelings.iter();
        let line = lines.find(|line| line.feeling == feeling);
        line.unwrap().about.clone()
    }
}

/// A wrong, whoever they are: they had done nothing. The boss did what they hold to be fair, as an
/// owner who puts a tenant out, and thinks no more of it.
#[test]
fn whoever_is_replaced_while_ill_is_angry_with_the_boss() {
    let mut mill = mill(HARD);
    let (boss, worker) = (mill.boss, mill.worker);
    let told = mill.ill(None);
    assert!(mill.text(told).contains(" busca a otra persona "));
    assert_eq!(mill.heart(worker), [(Feeling::Anger, 42)]);
    let memory = &mind(&mill.world, worker).memories[0];
    assert_eq!((memory.event, memory.blame), (told, Blame::Person(boss)));
    assert_eq!((memory.dear, memory.formative), (None, false));
    assert_eq!(mill.heart(boss), []);
    let mate = housemate(&mill.world, worker);
    assert_eq!(mill.heart(mate), [(Feeling::Fear, 20)]);
    let about = format!(
        "contra {}, por haberle quitado el puesto durante su enfermedad",
        name(&mill.world, boss)
    );
    assert_eq!(mill.about(worker, Feeling::Anger), about);
}

#[test]
fn it_is_worse_while_they_mourn() {
    let mut mill = mill(HARD);
    let (boss, worker) = (mill.boss, mill.worker);
    let dead = housemate(&mill.world, worker);
    dies(&mut mill.world, dead, DeathCause::OldAge, None);
    day_ends(&mut mill.world);
    let before = feels(&mill.world, worker, Feeling::Anger);
    let told = mill.lives(None, |campaign, world| {
        campaign.test_long_away(world, worker)
    });
    assert!(mill.text(told).ends_with("está de duelo."));
    assert_eq!(feels(&mill.world, worker, Feeling::Anger) - before, 49);
    let about = format!(
        "contra {}, por haberle quitado el puesto en pleno duelo",
        name(&mill.world, boss)
    );
    assert_eq!(mill.about(worker, Feeling::Anger), about);
}

#[test]
fn a_place_kept_is_owed_to_the_boss() {
    let mut mill = mill(KIND);
    let (boss, worker) = (mill.boss, mill.worker);
    let told = mill.ill(None);
    assert!(mill.text(told).contains(" guarda a "));
    assert_eq!(mill.heart(worker), [(Feeling::Gratitude, 60)]);
    assert_eq!(mill.heart(boss), []);
    let about = format!(
        "hacia {}, por haberle guardado el puesto",
        name(&mill.world, boss)
    );
    assert_eq!(mill.about(worker, Feeling::Gratitude), about);
    // At home they owe it to the boss too. The layer moved the worker's opinion, and nobody else's.
    let mate = housemate(&mill.world, worker);
    assert_eq!(mill.heart(mate), [(Feeling::Gratitude, 20)]);
    assert_eq!(
        (mill.thinks(worker, boss), mill.thinks(mate, boss)),
        (10, 2)
    );
    assert_eq!(mill.reason(mate, boss), Some(told));
}

/// There was a reason: it is fear for the living, and only the proud lay it at the boss's door, for
/// less than a place lost in bed and never as a betrayal.
#[test]
fn a_bad_month_frightens_whoever_goes_and_their_home_and_weighs_on_the_boss() {
    for proud in [false, true] {
        let mut mill = mill(HARD);
        let (boss, worker) = (mill.boss, mill.worker);
        campaign(&mut mill.world).lives[worker].opinions = vec![(boss, 70)];
        if proud {
            make(&mut mill.world, worker, Disposition::Pride, 200);
        }
        let told = mill.cut();
        assert!(mill.text(told).contains(" despide a "));
        let feeling = [Feeling::Fear, Feeling::Anger][usize::from(proud)];
        assert_eq!(mill.heart(worker), [(feeling, 35)]);
        let memory = &mind(&mill.world, worker).memories[0];
        assert_eq!((memory.weight, memory.dear), (40, None));
        assert_eq!(mill.thinks(worker, boss), 58);
        let mate = housemate(&mill.world, worker);
        assert_eq!(mill.heart(mate), [(Feeling::Fear, 20)]);
        assert_eq!(mill.heart(boss), [(Feeling::Guilt, 20)]);
        assert_eq!(mill.heart(mill.first), []);
        let said = mill.about(worker, feeling);
        assert!(said.ends_with("por el despido"), "{said}");
    }
}

/// Whoever goes is glad to; whoever is left takes it as they are.
#[test]
fn leaving_a_hard_boss_is_a_relief_and_being_left_stings() {
    for proud in [false, true] {
        let mut mill = mill(HARD);
        let (boss, worker) = (mill.boss, mill.worker);
        campaign(&mut mill.world).lives[worker].opinions = vec![(boss, -40)];
        let pride = [60, 200][usize::from(proud)];
        make(&mut mill.world, boss, Disposition::Pride, pride);
        // Somebody may begin to learn on the same day.
        let told = mill.month();
        let events = &mill.world.campaign().unwrap().events;
        let left = events[..=told].iter().rfind(|event| {
            event.kind == EventKind::Work && event.text.contains(" no aguanta más a ")
        });
        assert!(left.is_some());
        assert_eq!(mill.heart(worker), [(Feeling::Hope, 30)]);
        let feeling = [Feeling::Shame, Feeling::Anger][usize::from(proud)];
        assert_eq!(feels(&mill.world, boss, feeling), 25);
        assert_eq!(mill.thinks(boss, worker), [0, -3][usize::from(proud)]);
        assert_eq!(
            mill.thinks(worker, boss),
            -48,
            "as hard bosses are thought of"
        );
    }
}

/// From the first day to the last with a master who is no family.
#[test]
fn an_apprentice_begins_in_hope_and_ends_in_joy() {
    let mut mill = mill(50);
    let told = mill.month();
    let boss = mill.boss;
    let learner = *mill.world.campaign().unwrap().events[told]
        .actors
        .last()
        .unwrap();
    assert!(mill.text(told).contains(" entra de aprendiz "));
    assert_eq!(mill.heart(learner), [(Feeling::Hope, 30)]);
    let mate = housemate(&mill.world, learner);
    if mate != boss {
        assert_eq!(mill.heart(mate), [(Feeling::Joy, 15)]);
    }
    assert_eq!(mill.heart(boss), [(Feeling::Joy, 10)]);
    for thankful in [false, true] {
        let mut mill = mill.clone();
        let side = [Disposition::SelfEsteem, Disposition::Pride][usize::from(thankful)];
        make(
            &mut mill.world,
            learner,
            side,
            [0, 200][usize::from(thankful)],
        );
        aged(&mut mill.world, learner, 18);
        let told = mill.month();
        assert!(mill.text(told).contains(" termina su aprendizaje "));
        assert_eq!(feels(&mill.world, learner, Feeling::Joy), 60);
        assert_eq!(mill.thinks(learner, boss), [0, 7][usize::from(thankful)]);
        assert_eq!(feels(&mill.world, boss, Feeling::Joy), 35);
        let said = mill.about(learner, Feeling::Joy);
        assert_eq!(said, "por haber terminado el aprendizaje");
    }
}

/// The chronicle names the owner alone; those who are paid know who did it, and those of the house
/// owe themselves nothing.
#[test]
fn wages_paid_from_the_owners_purse_are_thanked_by_those_who_get_them() {
    let mut mill = mill(KIND);
    let (boss, worker, first) = (mill.boss, mill.worker, mill.first);
    let mate = housemate(&mill.world, boss);
    campaign(&mut mill.world).test_also_works(0, mate);
    let told = mill.lean(None);
    assert_eq!(mill.world.campaign().unwrap().events[told].actors, [boss]);
    for paid in [first, worker] {
        assert_eq!(mill.heart(paid), [(Feeling::Gratitude, 30)]);
        assert_eq!(mill.thinks(paid, boss), 3);
        assert_eq!(mill.reason(paid, boss), Some(told));
    }
    assert_eq!((mill.heart(boss), mill.heart(mate)), (vec![], vec![]));
    let paid = name(&mill.world, boss);
    // Of an ordinary temper it is too little to be remembered.
    campaign(&mut mill.world).lives[worker].traits[4] = 250;
    mill.lean(None);
    let about = format!("hacia {paid}, por los sueldos que pagó con dinero propio");
    assert_eq!(mill.about(worker, Feeling::Gratitude), about);
}

/// The layer moves what a worker thinks of the boss: judging it says why and moves nothing.
#[test]
fn an_opinion_is_moved_once_and_has_its_reason() {
    let mut hard = mill(HARD);
    let told = hard.ill(None);
    assert_eq!(hard.thinks(hard.worker, hard.boss), -25);
    assert_eq!(hard.reason(hard.worker, hard.boss), Some(told));
    let mut kind = mill(KIND);
    let told = kind.ill(None);
    assert_eq!(kind.thinks(kind.worker, kind.boss), 10);
    assert_eq!(kind.reason(kind.worker, kind.boss), Some(told));
    let mut cut = mill(HARD);
    make(&mut cut.world, cut.worker, Disposition::Pride, 200);
    let told = cut.cut();
    assert_eq!(cut.thinks(cut.worker, cut.boss), -12);
    assert_eq!(cut.reason(cut.worker, cut.boss), Some(told));
}

/// What a followed boss answers is what anybody else does by themselves.
#[test]
fn a_followed_boss_is_felt_as_a_resident_is() {
    type Lives = fn(&mut Mill, Option<usize>) -> usize;
    let cases: [(u8, usize, Lives); 4] = [
        (HARD, 2, Mill::ill),
        (KIND, 0, Mill::ill),
        (KIND, 0, Mill::lean),
        (HARD, 2, |mill, answer| match answer {
            // A hard one sends somebody home at the month's end.
            None => mill.cut(),
            Some(_) => mill.lean(answer),
        }),
    ];
    for (i, (greed, option, act)) in cases.into_iter().enumerate() {
        let after = |mut mill: Mill, answer: Option<usize>| {
            let told = act(&mut mill, answer);
            let (boss, worker) = (mill.boss, mill.worker);
            let mate = housemate(&mill.world, worker);
            (
                [boss, worker, mate].map(|id| mill.heart(id)),
                [mill.thinks(worker, boss), mill.thinks(boss, worker)],
                [(worker, boss), (boss, worker)]
                    .map(|(who, of)| mill.reason(who, of) == Some(told)),
                mill.text(told).to_owned(),
            )
        };
        let resident = after(mill(greed), None);
        assert_ne!(resident.0[1], [], "{i}");
        assert!(resident.2[0], "{i}");
        assert_eq!(after(mill(greed).followed(), Some(option)), resident, "{i}");
    }
}

/// With the layer off nothing is noted, and the opinions and the words are the same.
#[test]
fn without_the_layer_the_history_is_the_same() {
    let plain = || {
        let mut world = island(1_100);
        campaign(&mut world).psyche = Psyche::default();
        world
    };
    for (greed, option) in [(HARD, false), (KIND, false), (HARD, true)] {
        let act = |mut mill: Mill| {
            let told = if option { mill.cut() } else { mill.ill(None) };
            let thinks = mill.thinks(mill.worker, mill.boss);
            let campaign = mill.world.campaign().unwrap();
            let psyche = &campaign.psyche;
            assert!(psyche.tones.is_empty() && psyche.unnamed.is_empty());
            assert!(psyche.opined.is_empty());
            (campaign.events[told].clone(), thinks)
        };
        assert_eq!(act(mill_in(plain(), greed)), act(mill(greed)));
    }
}
