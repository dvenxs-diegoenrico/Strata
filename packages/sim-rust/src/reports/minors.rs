//! What children took and how the law answered (`campaign/minors.rs`): each case, and how often it
//! happens in an island.
use super::DAYS_PER_YEAR;
use crate::campaign::{CaseFile, CaseStep, EventKind, Sentence, TheftReason};
use crate::demo_world::World;

const DAYS_PER_MONTH: u32 = 28;
const MONTHS_PER_YEAR: u32 = 12;
/// From here on they steal as adults do.
const GROWN: u32 = 16;
/// Whoever was younger than this at the founding has their whole time of taking things in the game.
const FROM: u32 = 7;

/// A theft by a child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Case {
    /// The theft.
    pub event: usize,
    pub child: usize,
    pub age: u32,
    pub reason: TheftReason,
    pub owner: usize,
    /// How it was judged, and the event of the sentence: nobody is judged for what nobody saw.
    pub sentence: Option<(usize, Sentence)>,
}

/// Every theft by a child, ascending by event.
pub fn cases(world: &World) -> Vec<Case> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let case = |(event, file): (usize, &CaseFile)| {
        let day = campaign.event(event)?.day;
        let judged = file
            .steps
            .iter()
            .find(|(_, step)| *step == CaseStep::Judged);
        let sentence = judged.and_then(|&(id, _)| Some((id, campaign.young_sentence(id)?)));
        Some(Case {
            event,
            child: file.child,
            age: world.person(file.child).age(day / DAYS_PER_MONTH),
            reason: file.reason,
            owner: file.owner,
            sentence,
        })
    };
    campaign.case_files().filter_map(case).collect()
}

/// How often it happens. Without the layer the thefts are all of adults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HowOften {
    /// Who reached 16 in the game having been under 7 at the founding or born later, and how many
    /// of them had taken something before.
    pub grown: u32,
    pub had_stolen: u32,
    /// Cases judged, and the years lived by everybody.
    pub judged: u32,
    pub person_years: u32,
    pub by_adults: u32,
    pub riots: u32,
}

pub fn how_often(world: &World) -> HowOften {
    let mut out = HowOften::default();
    let Some(campaign) = world.campaign() else {
        return out;
    };
    let cases = cases(world);
    let mut thieves: Vec<usize> = cases.iter().map(|case| case.child).collect();
    thieves.sort_unstable();
    thieves.dedup();
    let mut months = 0;
    for (id, person) in world.people() {
        let until = person.died.unwrap_or(world.month());
        months += until.saturating_sub(person.born.max(0) as u32);
        let whole = person.born > -((FROM * MONTHS_PER_YEAR) as i32);
        if whole && person.age(world.month()) >= GROWN {
            out.grown += 1;
            out.had_stolen += u32::from(thieves.binary_search(&id).is_ok());
        }
    }
    out.person_years = months / MONTHS_PER_YEAR;
    out.judged = cases.iter().filter(|case| case.sentence.is_some()).count() as u32;
    out.by_adults = campaign.justice_totals().thefts - cases.len() as u32;
    out.riots = (0..world.town_count())
        .map(|town| campaign.town_riots(town))
        .sum();
    out
}

/// The cases as a player reads them, and how often they happen.
pub fn lines(world: &World) -> Vec<String> {
    let mut out = Vec::new();
    let Some(campaign) = world.campaign() else {
        return out;
    };
    let mut reasons = [0; 6];
    let mut sentences = [0; 8];
    let mut unjust = 0;
    let when = |event: usize| {
        campaign.event(event).map_or(String::new(), |event| {
            let month = event.day / DAYS_PER_MONTH % MONTHS_PER_YEAR + 1;
            format!(
                "año {}, mes {month}: {}",
                event.day / DAYS_PER_YEAR + 1,
                event.text
            )
        })
    };
    for case in cases(world) {
        reasons[case.reason.place()] += 1;
        out.push(format!("  {}", when(case.event)));
        if let Some((event, sentence)) = case.sentence {
            let how = match sentence {
                Sentence::Warning => 0,
                Sentence::Half { .. } => 1,
                Sentence::Work { .. } => 2,
                Sentence::Full { .. } => 3,
                Sentence::Pardon => 4,
                Sentence::Public => 5,
                Sentence::Return => 6,
                Sentence::Placed { .. } => 7,
            };
            sentences[how] += 1;
            let judged = campaign
                .case_file(case.event)
                .and_then(|f| f.judged.as_ref());
            unjust += u32::from(judged.is_some_and(|judged| judged.unjust));
            out.push(format!("      {}", when(event)));
            let follows = campaign
                .events()
                .filter(|e| e.kind == EventKind::Justice && e.cause == Some(event));
            for after in follows {
                out.push(format!("      {}", when(after.id)));
            }
        }
    }
    let often = how_often(world);
    out.push(format!(
        "Menores que robaron antes de los 16 · {} de {}",
        often.had_stolen, often.grown
    ));
    let [hunger, small, example, upset, dare, wanting] = reasons;
    out.push(format!(
        "Motivos · hambre {hunger}, hambre de un pequeño {small}, ejemplo {example}, mal momento {upset}, reto {dare}, porque sí {wanting}"
    ));
    let [warnings, halves, works, full, pardons, public, returns, placed] = sentences;
    out.push(format!(
        "Casos juzgados · {} en {} años vividos · {pardons} perdones, {warnings} advertencias, {public} ante el pueblo, {returns} sin más que devolverlo o pedir perdón, {halves} medias multas, {works} a trabajar, {placed} a vivir en otra casa, {full} multas enteras",
        often.judged, often.person_years
    ));
    out.push(format!("Más duros que otros por lo mismo · {unjust}"));
    out.push(format!(
        "Hurtos de adultos · {} · motines {}",
        often.by_adults, often.riots
    ));
    out
}
