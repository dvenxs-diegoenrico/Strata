use strata_panels::pictures::Picture;

use super::{cast, Cover, Tale};
use crate::seats::life::Seen;
use crate::seats::rule::Reign;
use crate::seats::{Act, Seat};
use crate::sim::Sim;

fn grown() -> Tale {
    let mut tale = Tale::default();
    while !tale.grow() {}
    tale
}

/// Runs the cover with nothing in play until `done`, a twentieth of a second at a time.
fn until(cover: &mut Cover, sim: &Sim, done: impl Fn(&Cover) -> bool) -> f32 {
    let mut seconds = 0.0;
    while !done(cover) {
        cover.direct(sim, false, 0.05);
        seconds += 0.05;
        assert!(seconds < 120.0, "it never comes");
    }
    seconds
}

#[test]
fn the_island_of_the_menu_has_someone_for_every_picture() {
    let tale = grown();
    for picture in [Picture::Life, Picture::Line, Picture::Rule] {
        let mut acts: Vec<Act> = Vec::new();
        for turn in 0..8 {
            let (seat, act) = cast::pick(tale.world(), picture, turn).expect("somebody");
            match seat {
                Seat::Life(id) => {
                    let seen = Seen::of(tale.world(), id).unwrap();
                    assert!(
                        seen.life.death.is_none(),
                        "the menu does not open on a grave"
                    );
                }
                Seat::Line(id) => assert!(tale.world().try_person(id).is_some()),
                Seat::Town(town) => {
                    assert!(Reign::of(tale.world(), town).unwrap().ruler.is_some());
                }
                Seat::Tales(_) | Seat::End => panic!("{seat:?} is not a way to play"),
            }
            if !acts.contains(&act) {
                acts.push(act);
            }
        }
        assert!(
            acts.len() >= 4,
            "{picture:?} always shows the same: {acts:?}"
        );
    }
}

#[test]
fn a_game_of_ones_own_is_shown_before_the_sample() {
    let mut sim = Sim::new(42);
    sim.skip_days(60);
    sim.founded();
    let followed = sim.world().campaign().unwrap().followed().unwrap();
    let mut cover = Cover {
        tale: Some(grown()),
        ..Cover::default()
    };
    assert!(cover.cast(Picture::Life, &sim, true));
    let subject = cover.subject.unwrap();
    assert_eq!((subject.seat, subject.tale), (Seat::Life(followed), false));
    // Nobody has a family yet: the sample lends one.
    assert!(cover.cast(Picture::Line, &sim, true));
    assert!(cover.subject.unwrap().tale);
    assert!(std::ptr::eq(
        cover.world(&sim),
        cover.tale.as_ref().unwrap().world()
    ));
}

#[test]
fn the_pictures_take_turns_behind_a_curtain() {
    let sim = Sim::new(42);
    let mut cover = Cover {
        open: true,
        on: Some(Picture::Island),
        tale: Some(grown()),
        ..Cover::default()
    };
    for expected in [
        Picture::Life,
        Picture::Line,
        Picture::Rule,
        Picture::Lab,
        Picture::Island,
    ] {
        until(&mut cover, &sim, |cover| cover.on.is_none());
        assert_eq!(cover.dark, 1.0, "the change is not seen");
        assert!(cover.subject().is_none(), "the camera goes back first");
        until(&mut cover, &sim, |cover| cover.on.is_some());
        assert_eq!(cover.on(), Some(expected));
        until(&mut cover, &sim, |cover| cover.dark == 0.0);
    }
}

#[test]
fn a_chosen_picture_stays_and_shows_another_scene() {
    let sim = Sim::new(42);
    let mut cover = Cover {
        open: true,
        on: Some(Picture::Island),
        tale: Some(grown()),
        ..Cover::default()
    };
    cover.choose(Picture::Rule);
    let mut seen = Vec::new();
    for _ in 0..3 {
        until(&mut cover, &sim, |cover| cover.on.is_none());
        until(&mut cover, &sim, |cover| cover.on.is_some());
        assert_eq!(cover.on(), Some(Picture::Rule));
        seen.push(cover.subject().unwrap());
    }
    assert!(seen[0] != seen[1] && seen[1] != seen[2]);
    // The island and the bench have nothing else to show: no curtain falls on them.
    cover.press(Picture::Lab);
    until(&mut cover, &sim, |cover| cover.on() == Some(Picture::Lab));
    for _ in 0..1_000 {
        cover.direct(&sim, false, 0.05);
        assert_eq!(cover.on(), Some(Picture::Lab));
    }
    // Pressed once more, they do.
    let before = cover.round(Picture::Lab);
    cover.press(Picture::Lab);
    until(&mut cover, &sim, |cover| cover.round(Picture::Lab) > before);
}
