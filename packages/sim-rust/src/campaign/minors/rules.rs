//! The data of the layer (`data/world/minors.json`), checked when it is first read.
use super::*;
use serde::Deserialize;
use std::sync::OnceLock;

/// What the weekly chances are out of.
pub(in super::super) const CHANCE_OF: u32 = 100_000;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct MinorRules {
    note: String,
    pub from_age: u32,
    /// From here on they steal as adults do (`laws.json`), whatever the town's full age.
    pub adult_theft_age: u32,
    pub half_from_age: u32,
    pub full_age: u32,
    /// The most coins a child carries off, and how many for each year of age.
    pub take_cap: u64,
    pub coins_per_year: u64,
    /// From here on hunger, theirs or a small one's, is a reason.
    pub hunger_from: u8,
    /// How long a hunger that was told can be what led to a theft.
    pub hunger_told_days: u32,
    pub chances: Chances,
    /// Under this age somebody at home is small enough to be fed by another child.
    pub sibling_under_age: u32,
    /// How long somebody's sentence is an example at home.
    pub example_weeks: u32,
    pub dare_ages_apart: u32,
    pub dare_opinion: i8,
    /// How bold (trait 0) a friend is who dares others; they are `from_age` too.
    pub dare_trait: u8,
    pub upset_from: u8,
    pub warning: Cost,
    pub public: Cost,
    pub r#return: Cost,
    pub half: Half,
    pub judge: Judge,
    pub gossip: Gossip,
}

/// By reason, out of [`CHANCE_OF`] each week for somebody without scruples.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in super::super) struct Chances {
    pub hunger: u32,
    pub sibling: u32,
    pub example: u32,
    pub upset: u32,
    pub dare: u32,
    pub wanting: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Cost {
    pub family_standing: i8,
    pub town_standing: i8,
}

/// Who judges and how much each thing weighs: a positive weight is hard on the child.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Judge {
    /// The rank of the ladder of judges from which somebody judges.
    pub from_rank: u8,
    pub usual: i32,
    /// How much of what a judge is by nature counts.
    pub character_percent: i32,
    pub need: i32,
    /// For the child who owns up, and again for a friend who does.
    pub truth: i32,
    /// How honest (the mean of a trait and a value) somebody is who owns up.
    pub truth_from: u32,
    /// For each earlier sentence of the last weeks, up to a most.
    pub again: i32,
    pub again_most: i32,
    pub again_weeks: u32,
    pub denied: i32,
    /// A sum of this or less is a pardon, and from `hard_from` on the hard sentence, save the first
    /// time that need led to it: that is never judged hard, whatever the sum.
    pub pardon_to: i32,
    pub hard_from: i32,
    /// How much better the child thinks of who pardoned them.
    pub pardoned_opinion: i8,
    /// For so long a sentence is held against others alike.
    pub unjust_days: u32,
    /// What the grown of the home, and others who think at least so well of the family, think of
    /// a judge who was harder than with another.
    pub unjust_home: i8,
    pub unjust_friends: i8,
    pub friend_from: i8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Half {
    /// Percent of an adult's fine that the home pays.
    pub fine_percent: u64,
    /// The fewest and the most weeks of work of a child whose home cannot pay.
    pub weeks_from: u32,
    pub weeks_to: u32,
    pub coins_per_week: u64,
    /// How much better the owner thinks of them for each week worked.
    pub opinion_per_week: i8,
    pub family_standing: i8,
    pub town_standing: i8,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(in super::super) struct Gossip {
    pub told_from_age: u32,
    pub strength_percent: u32,
}

impl MinorRules {
    /// The most coins a child of this age carries off.
    pub fn takes_at(&self, age: u32) -> u64 {
        (u64::from(age) * self.coins_per_year).min(self.take_cap)
    }
}

impl Chances {
    /// In the order the reasons are looked for.
    pub fn all(&self) -> [u32; 6] {
        [
            self.hunger,
            self.sibling,
            self.example,
            self.upset,
            self.dare,
            self.wanting,
        ]
    }
}

fn parse(text: &str) -> Result<MinorRules, String> {
    let rules: MinorRules = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let half = &rules.half;
    let costs = [&rules.warning, &rules.public, &rules.r#return];
    let judge = &rules.judge;
    let gossip = &rules.gossip;
    let checks = [
        (!rules.note.is_empty(), "note"),
        (
            rules.from_age <= rules.half_from_age
                && rules.half_from_age <= rules.full_age
                && rules.half_from_age <= rules.adult_theft_age,
            "ages in order",
        ),
        // With a gap between them somebody would steal by neither rule, or by both.
        (
            rules.adult_theft_age == justice::adult_age(),
            "adultTheftAge is the age of laws.json",
        ),
        (
            (1..=rules.from_age).contains(&rules.sibling_under_age),
            "siblingUnderAge",
        ),
        (rules.take_cap > 0, "takeCap"),
        (rules.coins_per_year > 0, "coinsPerYear"),
        ((1..=100).contains(&rules.hunger_from), "hungerFrom"),
        (rules.hunger_told_days > 0, "hungerToldDays"),
        (
            rules.chances.all().iter().all(|&part| part <= CHANCE_OF),
            "chances",
        ),
        (rules.example_weeks > 0, "exampleWeeks"),
        (rules.dare_ages_apart > 0, "dareAgesApart"),
        ((1..=100).contains(&rules.dare_opinion), "dareOpinion"),
        (rules.dare_trait <= 100, "dareTrait"),
        (rules.upset_from > 0, "upsetFrom"),
        (
            costs
                .iter()
                .flat_map(|cost| [cost.family_standing, cost.town_standing])
                .chain([half.family_standing, half.town_standing])
                .all(|standing| (-100..=0).contains(&standing)),
            "standing",
        ),
        (half.fine_percent <= 100, "finePercent"),
        (
            (1..=half.weeks_to).contains(&half.weeks_from),
            "weeksFrom and weeksTo",
        ),
        (half.coins_per_week > 0, "coinsPerWeek"),
        ((0..=100).contains(&half.opinion_per_week), "opinionPerWeek"),
        (
            (1..=careers::RANKS).contains(&usize::from(judge.from_rank)),
            "fromRank",
        ),
        // Nothing may weigh against its name, or what is told of why would be false.
        (
            [-judge.need, -judge.truth, judge.usual, judge.denied]
                .iter()
                .chain([&judge.again, &judge.again_most])
                .all(|points| (0..=1_000).contains(points)),
            "weights of the judge",
        ),
        (
            (0..=100).contains(&judge.character_percent),
            "characterPercent",
        ),
        (judge.truth_from <= 100, "truthFrom"),
        (judge.again_weeks > 0, "againWeeks"),
        (judge.pardon_to < judge.hard_from, "pardonTo and hardFrom"),
        (
            (0..=100).contains(&judge.pardoned_opinion)
                && (-100..=0).contains(&judge.unjust_home)
                && (-100..=0).contains(&judge.unjust_friends)
                && (1..=100).contains(&judge.friend_from),
            "opinions of the judge",
        ),
        (judge.unjust_days > 0, "unjustDays"),
        (gossip.told_from_age <= rules.full_age, "toldFromAge"),
        (gossip.strength_percent <= 100, "strengthPercent"),
    ];
    match checks.iter().find(|(good, _)| !good) {
        Some((_, what)) => Err(format!("minors: {what}")),
        None => Ok(rules),
    }
}

pub(in super::super) fn minors() -> &'static MinorRules {
    static RULES: OnceLock<MinorRules> = OnceLock::new();
    RULES.get_or_init(|| {
        parse(include_str!("../../../../../data/world/minors.json"))
            .expect("Strata data of children and the law")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_data_is_refused() {
        let text = include_str!("../../../../../data/world/minors.json");
        assert!(parse(text).is_ok());
        for (good, bad, what) in [
            (r#""fromAge": 7"#, r#""fromAge": 13"#, "ages in order"),
            (r#""weeksFrom": 2"#, r#""weeksFrom": 7"#, "weeksFrom"),
            (r#""takeCap": 60"#, r#""takeCap": 0"#, "takeCap"),
            (
                r#""adultTheftAge": 16"#,
                r#""adultTheftAge": 17"#,
                "laws.json",
            ),
            (
                r#""coinsPerYear": 4"#,
                r#""coinsPerYear": 0"#,
                "coinsPerYear",
            ),
            (r#""hungerFrom": 10"#, r#""hungerFrom": 0"#, "hungerFrom"),
            (
                r#""hungerToldDays": 28"#,
                r#""hungerToldDays": 0"#,
                "hungerToldDays",
            ),
            (r#""hunger": 200"#, r#""hunger": 100001"#, "chances"),
            (r#""need": -45"#, r#""need": 30"#, "weights of the judge"),
            (r#""pardonTo": -55"#, r#""pardonTo": 15"#, "pardonTo"),
            (r#""fromRank": 4"#, r#""fromRank": 0"#, "fromRank"),
            (r#""note""#, r#""notes""#, "notes"),
        ] {
            assert!(text.contains(good), "{good}");
            let error = parse(&text.replacen(good, bad, 1)).unwrap_err();
            assert!(error.contains(what), "{bad}: {error}");
        }
    }
}
