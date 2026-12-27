//! Qué se mira en la mesa y a qué paso va el tiempo. La cámara puede ir sola a ver cada noticia:
//! mientras la enseña el tiempo va despacio, y luego vuelve a donde estaba.
use super::news::News;
use super::Lab;

/// How fast the islands live.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Speed {
    #[default]
    Slow,
    Normal,
    Fast,
    /// As fast as the machine goes, to the end.
    Skip,
}

impl Speed {
    pub const ALL: [Speed; 4] = [Speed::Slow, Speed::Normal, Speed::Fast, Speed::Skip];

    pub fn label(self) -> &'static str {
        match self {
            Speed::Slow => "Lento",
            Speed::Normal => "Normal",
            Speed::Fast => "Rápido",
            Speed::Skip => "Saltar",
        }
    }

    /// Days of the islands in one second: half a minute for a year, twelve seconds or three.
    /// `None` is without waiting.
    pub fn days_a_second(self) -> Option<f32> {
        match self {
            Speed::Slow => Some(11.2),
            Speed::Normal => Some(28.0),
            Speed::Fast => Some(112.0),
            Speed::Skip => None,
        }
    }
}

/// What the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum View {
    /// Every island.
    #[default]
    All,
    /// The island of the question on screen beside the usual one.
    Pair,
    /// One island.
    One(usize),
    /// The same town in those two islands, up close.
    Town(usize),
}

impl Lab {
    /// The islands on show, in the order they are laid.
    pub fn on_show(&self) -> Vec<usize> {
        match self.view {
            View::All => (0..=self.asked.len()).collect(),
            View::Pair | View::Town(_) => vec![0, self.shown + 1],
            View::One(island) => vec![island],
        }
    }

    /// Whether time runs, and how fast, while the camera is or is not away on a piece of news.
    pub fn pace(&self, on_a_shot: bool) -> Speed {
        if on_a_shot && self.speed != Speed::Skip {
            Speed::Slow
        } else {
            self.speed
        }
    }
}

/// Seconds a piece of news stays before the camera, and the least between two of them.
const SHOT: f64 = 8.0;
const REST: f64 = 14.0;

/// Takes the camera to the news and back.
#[derive(Clone, Debug, Default)]
pub struct Director {
    shot: Option<Shot>,
    last: Option<f64>,
}

#[derive(Clone, Debug)]
struct Shot {
    news: News,
    until: f64,
    /// What was on show before, and what the shot shows: if the player looks elsewhere
    /// meanwhile, the camera stays with the player.
    back: (View, usize),
    here: (View, usize),
}

impl Director {
    /// The news on show now.
    pub fn news(&self) -> Option<&News> {
        self.shot.as_ref().map(|shot| &shot.news)
    }

    /// Ends the shot when its time is over, and starts one if something is worth it.
    pub fn direct(&mut self, lab: &mut Lab, fresh: &[News], now: f64) {
        if let Some(shot) = &self.shot {
            let moved = (lab.view, lab.shown) != shot.here;
            if moved || now >= shot.until || !lab.follow {
                if !moved {
                    (lab.view, lab.shown) = shot.back;
                }
                self.shot = None;
                self.last = Some(now);
            }
            return;
        }
        let rested = self.last.is_none_or(|last| now - last >= REST);
        if !lab.follow || lab.paused || lab.speed == Speed::Skip || !rested {
            return;
        }
        // In a slow year a smaller piece of news is worth a look too.
        let worth = |news: &&News| news.town.is_some() && (news.big || lab.speed == Speed::Slow);
        let Some(news) = fresh.iter().filter(worth).max_by_key(|news| news.big) else {
            return;
        };
        let Some(town) = news.town else { return };
        let back = (lab.view, lab.shown);
        if news.island > 0 {
            lab.shown = news.island - 1;
        }
        lab.view = View::Town(town);
        self.shot = Some(Shot {
            news: news.clone(),
            until: now + SHOT,
            back,
            here: (lab.view, lab.shown),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::news::Sign;
    use super::super::{Press, Question};
    use super::*;
    use strata_sim::campaign::Difficulty;

    fn lab() -> Lab {
        let mut lab = Lab::new(42, Difficulty::Gentle, false);
        for question in &Question::all()[..3] {
            lab.press(Press::Ask(*question), 0);
        }
        lab.press(Press::Start, 0);
        lab
    }

    fn news(island: usize, big: bool) -> News {
        News {
            island,
            day: 1,
            town: Some(2),
            sign: Sign::War,
            title: "Guerra".into(),
            detail: String::new(),
            big,
        }
    }

    #[test]
    fn the_camera_goes_to_the_news_and_comes_back() {
        let (mut lab, mut director) = (lab(), Director::default());
        lab.speed = Speed::Fast;
        director.direct(&mut lab, &[news(1, false)], 0.0);
        assert_eq!(lab.view, View::All, "small news does not stop a fast year");
        director.direct(&mut lab, &[news(1, false), news(3, true)], 1.0);
        assert_eq!((lab.view, lab.shown), (View::Town(2), 2));
        assert_eq!(lab.on_show(), [0, 3]);
        assert_eq!(lab.pace(director.news().is_some()), Speed::Slow);
        director.direct(&mut lab, &[news(1, true)], 2.0);
        assert_eq!(lab.shown, 2, "one at a time");
        director.direct(&mut lab, &[], 1.0 + SHOT);
        assert_eq!((lab.view, lab.shown), (View::All, 0));
        assert!(director.news().is_none());
        director.direct(&mut lab, &[news(1, true)], 2.0 + SHOT);
        assert_eq!(lab.view, View::All, "it rests between two");
        director.direct(&mut lab, &[news(1, true)], 2.0 + SHOT + REST);
        assert_eq!(lab.view, View::Town(2));
    }

    #[test]
    fn whoever_looks_elsewhere_keeps_looking_there() {
        let (mut lab, mut director) = (lab(), Director::default());
        director.direct(&mut lab, &[news(1, true)], 0.0);
        lab.press(Press::Look(View::One(2)), 0);
        director.direct(&mut lab, &[], 1.0);
        assert_eq!(lab.view, View::One(2));
        assert!(director.news().is_none());
    }

    #[test]
    fn nobody_is_taken_anywhere_without_wanting_it() {
        for change in [
            |lab: &mut Lab| lab.follow = false,
            |lab: &mut Lab| lab.paused = true,
            |lab: &mut Lab| lab.speed = Speed::Skip,
        ] {
            let (mut lab, mut director) = (lab(), Director::default());
            change(&mut lab);
            director.direct(&mut lab, &[news(1, true)], 0.0);
            assert_eq!(lab.view, View::All);
        }
    }
}
