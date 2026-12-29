//! Someone the followed person knows, on the stage while the page of its people is open: how the
//! two are with each other, and each thing that can be done with them. The page says how they look
//! at the life and what each thing takes; nobody knows how it would be taken, so no scene shows it
//! before it is done, and then the words are those of the chronicle.
use strata_panels::{Action, Command, View};
use strata_sim::campaign::{Acquaintance, Act as Deed};

use super::choice::board::{home_of, Board};
use super::furniture::Thing;
use super::ground::Ground;
use super::life::props::form;
use super::life::{care, furnished, in_bed, Seen, COT, COT_YAW};
use super::room::Use;
use super::set::{toward, Gesture, Prop, Set};
use super::{put_on, Act, Stage, TURN};
use crate::library::Library;
use crate::scenery::Point;

/// How the two are, or something done with that person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scene(pub Option<Deed>);

impl std::hash::Hash for Scene {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.map(|deed| deed as usize).hash(state);
    }
}

/// What the scene is worked out for, beside the day and the person.
const OPEN: u8 = 202;
const DONE: u8 = 203;

impl Scene {
    pub fn all() -> impl Iterator<Item = Self> {
        std::iter::once(None).chain(Deed::ALL.map(Some)).map(Self)
    }

    /// What the button says: for a deed, what the page calls it.
    pub fn title(self) -> &'static str {
        self.0.map_or("Cómo os lleváis", Deed::label)
    }

    /// The name on the command line (`--escena`).
    pub fn key(self) -> &'static str {
        match self.0 {
            None => "trato",
            Some(Deed::Talk) => "trato:hablar",
            Some(Deed::Confide) => "trato:confiar",
            Some(Deed::Comfort) => "trato:consolar",
            Some(Deed::Gift) => "trato:regalar",
            Some(Deed::AskCoin) => "trato:pedir",
            Some(Deed::Court) => "trato:cortejar",
            Some(Deed::Propose) => "trato:casarse",
            Some(Deed::Argue) => "trato:discutir",
            Some(Deed::Gossip) => "trato:rumor",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::all().find(|scene| scene.key() == key)
    }
}

/// How warmly someone looks at the followed life, as the page's words say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Air {
    Close,
    Kind,
    Cool,
    Hostile,
}

fn air(seen: &Seen, peer: usize) -> Air {
    let life = seen.campaign.life(peer);
    let thinks = life.and_then(|life| life.opinions.iter().find(|(about, _)| *about == seen.id));
    match thinks.map_or(0, |(_, opinion)| *opinion) {
        50.. => Air::Close,
        10..=49 => Air::Kind,
        -49..=9 => Air::Cool,
        _ => Air::Hostile,
    }
}

fn at_home(seen: &Seen, peer: usize) -> bool {
    seen.household().contains(&peer)
}

/// The front of the other's house, with whoever lives there behind.
fn at_their_door<'a, 'w>(seen: &'a Seen<'w>) -> Board<'a, 'w> {
    let mut board = Board::outdoors(seen, Ground::Yard);
    board.house([-0.14, 0.0, -0.17], 0.3);
    board.put(Prop::kit(
        form(seen, "prop_logpile"),
        [0.2, 0.0, -0.14],
        -0.4,
    ));
    board
}

/// Where the two stand when they are on their feet.
const MINE: Point = [0.035, 0.0, 0.015];
const THEIRS: Point = [-0.035, 0.0, 0.01];
const FAMILY: [Point; 2] = [[-0.13, 0.0, -0.03], [-0.165, 0.0, 0.015]];

/// Looking at somebody, and a little at us: what they hold and their face are seen.
fn open(at: Point, other: Point) -> f32 {
    0.62 * toward(at, other)
}

/// The two of them face to face, doing something each, with their names.
fn pair(board: &mut Board, peer: usize, [mine, theirs]: [Point; 2], [me, them]: [Gesture; 2]) {
    let own = board.seen.id;
    board.who(own, me, mine, open(mine, theirs));
    board.who(peer, them, theirs, open(theirs, mine));
    named(board, peer, [mine, theirs]);
}

fn named(board: &mut Board, peer: usize, [mine, theirs]: [Point; 2]) {
    // Apart, so that two long names do not meet.
    let aside = |at: Point, other: Point| {
        let way = if at[0] < other[0] { -0.03 } else { 0.03 };
        [at[0] + way, 0.0, at[2].min(0.012)]
    };
    board.name(board.seen.id, aside(mine, theirs), "");
    board.name(peer, aside(theirs, mine), "");
}

pub fn set(seen: &Seen, peer: usize, scene: Scene) -> Set {
    match scene.0 {
        None => met(seen, peer),
        Some(Deed::Talk) => talk(seen, peer),
        Some(Deed::Confide) => confide(seen, peer),
        Some(Deed::Comfort) => comfort(seen, peer),
        Some(Deed::Gift) => gift(seen, peer),
        Some(Deed::AskCoin) => ask(seen, peer),
        Some(Deed::Court) => court(seen, peer),
        Some(Deed::Propose) => propose(seen, peer),
        Some(Deed::Argue) => argue(seen, peer),
        Some(Deed::Gossip) => gossip(seen, peer),
    }
}

/// How they look at each other: at the table those of one home, near a friend, far from whoever
/// has nothing to say, and with their back turned whoever cannot stand them.
fn met(seen: &Seen, peer: usize) -> Set {
    if at_home(seen, peer) {
        return table(seen, peer);
    }
    let mut board = at_their_door(seen);
    match air(seen, peer) {
        Air::Close => pair(
            &mut board,
            peer,
            [[0.026, 0.0, 0.015], [-0.026, 0.0, 0.012]],
            [Gesture::Talk, Gesture::Reach],
        ),
        Air::Kind => pair(
            &mut board,
            peer,
            [MINE, THEIRS],
            [Gesture::Talk, Gesture::Listen],
        ),
        Air::Cool => pair(
            &mut board,
            peer,
            [[0.08, 0.0, 0.03], [-0.06, 0.0, -0.005]],
            [Gesture::Idle, Gesture::Idle],
        ),
        Air::Hostile => {
            let (mine, theirs) = ([0.08, 0.0, 0.03], [-0.06, 0.0, -0.005]);
            board.who(seen.id, Gesture::Idle, mine, toward(mine, theirs));
            board.who(peer, Gesture::Sulk, theirs, toward(mine, theirs) + 0.5);
            named(&mut board, peer, [mine, theirs]);
        }
    }
    board.group(&home_of(seen, peer), &FAMILY, MINE, &[Gesture::Listen]);
    board.finish(0.44)
}

/// Those of one home, side by side at the table with the rest.
fn table(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(seen);
    let (mine, theirs) = ([0.055, 0.0, 0.0], [-0.055, 0.0, 0.0]);
    board.thing(Thing::Table(seen.food()), [0.0; 3], 0.0);
    for at in [mine, theirs] {
        board.thing(Thing::Stool, at, 0.0);
    }
    pair(
        &mut board,
        peer,
        [mine, theirs],
        [Gesture::SitTalk, Gesture::Sit],
    );
    let rest = [[0.13, 0.0, -0.05], [-0.13, 0.0, -0.05]];
    board.group(&seen.household(), &rest, [0.0; 3], &[Gesture::Listen]);
    board.finish(0.46)
}

/// Both on a bench in the square, or down on the grass with something to play with.
fn talk(seen: &Seen, peer: usize) -> Set {
    let (mine, theirs) = ([0.024, 0.0, 0.0], [-0.024, 0.0, 0.0]);
    if seen.age(seen.id) < 13 && seen.age(peer) < 13 {
        let mut board = Board::outdoors(seen, Ground::Meadow);
        board.thing(Thing::Toys, [0.0, 0.0, 0.045], 0.3);
        board.put(Prop::kit("animal_dog", [0.12, 0.0, -0.01], -1.0));
        let spots = [[0.05, 0.0, 0.015], [-0.05, 0.0, 0.015]];
        pair(&mut board, peer, spots, [Gesture::Rest, Gesture::Rest]);
        return board.finish(0.38);
    }
    let mut board = Board::outdoors(seen, Ground::Plaza);
    board.put(Prop::kit(
        form(seen, "prop_fountain"),
        [-0.2, 0.0, -0.13],
        0.0,
    ));
    board.put(Prop::kit(form(seen, "prop_lamp"), [0.13, 0.0, -0.07], 0.0));
    board.put(Prop::kit("animal_hen", [0.1, 0.0, 0.05], -1.2));
    board.thing(Thing::Form, [0.0; 3], 0.0);
    // On one bench both look ahead and a little at each other.
    board.who(seen.id, Gesture::SitTalk, mine, -0.6);
    board.who(peer, Gesture::Sit, theirs, 0.6);
    named(&mut board, peer, [mine, theirs]);
    board.finish(0.38)
}

/// By the water, where nobody hears.
fn confide(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::outdoors(seen, Ground::Shore);
    board.put(Prop::kit(
        form(seen, "prop_rowboat"),
        [-0.19, 0.0, 0.0],
        0.7,
    ));
    board.put(Prop::kit("nature_boulders", [0.17, 0.0, -0.05], 0.4));
    board.put(Prop::kit("nature_reeds", [0.24, 0.0, 0.05], 0.0));
    let (mine, theirs) = ([0.021, 0.0, 0.01], [-0.021, 0.0, 0.012]);
    board.who(seen.id, Gesture::Whisper, mine, open(mine, theirs));
    board.who(peer, Gesture::Listen, theirs, 0.75);
    named(&mut board, peer, [mine, theirs]);
    board.finish(0.38)
}

/// In the other's home: by the bed of whoever is ill, before an empty table, or beside whoever
/// weeps.
fn comfort(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::room(seen, Use::Home);
    board.props = furnished(seen);
    let life = seen.campaign.life(peer);
    let home = home_of(seen, peer);
    if life.is_some_and(|life| life.condition.is_some()) {
        for prop in care(seen, peer) {
            board.put(prop);
        }
        board.thing(Thing::Bed, COT, COT_YAW);
        board.own(in_bed(seen, peer, COT, COT_YAW));
        let mine = [0.0, 0.0, -0.055];
        board.who(seen.id, Gesture::Reach, mine, toward(mine, COT));
        board.name(seen.id, [0.07, 0.0, -0.03], "");
        board.name(peer, [-0.03, 0.0, 0.05], "");
        let by = [[-0.12, 0.0, 0.05], [0.13, 0.0, -0.05]];
        board.group(&home, &by, COT, &[Gesture::Listen, Gesture::Grieve]);
        return board.finish(0.46);
    }
    let theirs = [-0.022, 0.0, 0.03];
    let mine = [0.024, 0.0, 0.026];
    let hungry = life.is_some_and(|life| life.hunger >= 40);
    let how = if hungry {
        board.thing(Thing::Table(0), [-0.075, 0.0, 0.03], 1.57);
        Gesture::SitHungry
    } else {
        board.thing(Thing::Candle, [-0.085, 0.0, 0.03], 0.0);
        Gesture::SitGrieve
    };
    board.thing(Thing::Stool, theirs, 0.0);
    board.who(peer, how, theirs, if hungry { -1.2 } else { 0.0 });
    board.who(seen.id, Gesture::Reach, mine, open(mine, theirs));
    named(&mut board, peer, [mine, theirs]);
    let by = [[-0.14, 0.0, -0.05], [0.13, 0.0, -0.05]];
    board.group(&home, &by, theirs, &[Gesture::Listen]);
    board.finish(0.46)
}

/// Some coins held out at their door.
fn gift(seen: &Seen, peer: usize) -> Set {
    let mut board = at_their_door(seen);
    let own = seen.id;
    let mine = [0.026, 0.0, 0.014];
    let from = [0.15, 0.0, 0.05];
    board.goes(
        own,
        Gesture::Walk,
        from,
        mine,
        (Gesture::Buy, open(mine, THEIRS)),
    );
    board.who(peer, Gesture::Listen, THEIRS, toward(THEIRS, mine));
    named(&mut board, peer, [mine, THEIRS]);
    board.group(&home_of(seen, peer), &FAMILY, mine, &[Gesture::Idle]);
    board.finish(0.44)
}

/// Asking for bread money, with an empty basket on the ground.
fn ask(seen: &Seen, peer: usize) -> Set {
    let mut board = at_their_door(seen);
    board.thing(Thing::Pail, [0.066, 0.0, 0.034], 0.2);
    pair(
        &mut board,
        peer,
        [MINE, THEIRS],
        [Gesture::Plead, Gesture::Listen],
    );
    board.group(&home_of(seen, peer), &FAMILY, MINE, &[Gesture::Idle]);
    board.finish(0.44)
}

/// Out in the meadow among the flowers, and a few of them in the hand.
fn court(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::outdoors(seen, Ground::Meadow);
    meadow(&mut board);
    let spots = [[0.027, 0.0, 0.015], [-0.027, 0.0, 0.012]];
    pair(&mut board, peer, spots, [Gesture::Woo, Gesture::Listen]);
    board.finish(0.38)
}

fn meadow(board: &mut Board) {
    board.put(Prop::kit("nature_oak", [-0.2, 0.0, -0.17], 0.4).sized(1.1));
    for (n, (x, z)) in [
        (0.12, -0.02),
        (-0.13, 0.03),
        (0.16, 0.06),
        (-0.08, -0.07),
        (0.07, -0.09),
    ]
    .into_iter()
    .enumerate()
    {
        let turn = n as f32 * 1.3;
        board.put(Prop::kit("nature_flowers", [x, 0.0, z], turn).sized(0.8));
    }
}

/// On the knees with a ring, among the flowers where they courted.
fn propose(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::outdoors(seen, Ground::Meadow);
    meadow(&mut board);
    board.put(Prop::kit(form(seen, "prop_bench"), [0.02, 0.0, -0.09], 0.0));
    let spots = [[0.03, 0.0, 0.015], [-0.03, 0.0, 0.01]];
    pair(&mut board, peer, spots, [Gesture::Propose, Gesture::Idle]);
    board.finish(0.38)
}

/// Out in the street, with the neighbours looking.
fn argue(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    board.put(Prop::kit(form(seen, "prop_well"), [-0.2, 0.0, -0.1], 0.2));
    board.put(Prop::kit(form(seen, "prop_lamp"), [0.21, 0.0, -0.1], 0.0));
    pair(
        &mut board,
        peer,
        [MINE, THEIRS],
        [Gesture::Argue, Gesture::Listen],
    );
    board.onlookers(4, [0.0, 0.0, 0.005], [0.15, 0.1]);
    board.finish(0.4)
}

/// Behind a stall of the market, with a hand at the mouth. Whom it is about is not in sight.
fn gossip(seen: &Seen, peer: usize) -> Set {
    let mut board = Board::outdoors(seen, Ground::Plaza);
    board.put(Prop::kit(
        form(seen, "prop_stall"),
        [0.14, 0.0, -0.09],
        -0.3,
    ));
    board.put(Prop::kit(
        form(seen, "prop_barrel"),
        [-0.12, 0.0, -0.05],
        0.0,
    ));
    board.put(Prop::kit("prop_crate", [-0.16, 0.0, -0.015], 0.4));
    let (mine, theirs) = ([0.02, 0.0, 0.012], [-0.022, 0.0, 0.012]);
    board.who(seen.id, Gesture::Whisper, mine, open(mine, theirs));
    // The ear to whoever tells, and the eyes on the street.
    board.who(peer, Gesture::Listen, theirs, 0.35);
    named(&mut board, peer, [mine, theirs]);
    let mut others = seen.others(6, |age| age >= 14);
    others.retain(|&id| id != peer);
    if let Some(&id) = others.first() {
        board.who(id, Gesture::Buy, [0.13, 0.0, -0.03], 2.8);
    }
    board.finish(0.38)
}

/// What the page says of them, or what the deed is.
pub fn caption(seen: &Seen, one: &Acquaintance, scene: Scene) -> String {
    let name = |id: usize| seen.world.person(id).name(id);
    let (me, other) = (name(seen.id), name(one.id));
    let Some(deed) = scene.0 else {
        return format!("{other}, {} de {me}. {}", one.bond, one.regard);
    };
    let does = match deed {
        Deed::Talk => format!("Pasar un rato con {other}"),
        Deed::Confide => format!("Contarle a {other} lo que no se cuenta a nadie"),
        Deed::Comfort => format!("Consolar a {other}"),
        Deed::Gift => format!("Llevarle unas monedas a {other}"),
        Deed::AskCoin => format!("Pedirle a {other} dinero para pan"),
        Deed::Court => format!("Cortejar a {other}"),
        Deed::Propose => format!("Pedirle matrimonio a {other}"),
        Deed::Argue => format!("Discutir con {other}"),
        Deed::Gossip => format!("Contarle a {other} lo que se dice"),
    };
    format!("{does}. Lleva una semana.")
}

/// The deed under the cursor, to know it once it is done, and what was done and came of it.
#[derive(Default)]
pub(super) struct Company {
    tried: Option<(u32, usize, Deed)>,
    done: Option<Done>,
}

struct Done {
    day: u32,
    peer: usize,
    deed: Deed,
    set: Set,
    told: String,
}

/// Whom the page is on: the one opened, or the first.
fn chosen(known: &[Acquaintance], open: Option<usize>) -> Option<&Acquaintance> {
    let opened = known.iter().find(|one| Some(one.id) == open);
    opened.or(known.first())
}

/// Shows whom the page of the life's people is on. False when it is not open or knows nobody.
pub(super) fn direct(
    stage: &mut Stage,
    seen: &Seen,
    view: Option<&View>,
    pointed: Option<Action>,
    passed: f32,
    library: &mut Library,
) -> bool {
    let asked = match stage.only {
        None => None,
        Some(Act::Company(scene, _)) => Some(scene),
        Some(_) => return false,
    };
    let page = view.filter(|view| view.draft.people && !view.draft.card);
    let Some(view) = page.filter(|_| stage.billed.is_none()) else {
        stage.company = Company::default();
        return false;
    };
    let known = seen.world.people_known(seen.id);
    let Some(one) = chosen(&known, view.draft.person) else {
        return false;
    };
    let (day, peer) = (seen.campaign.day(), one.id);
    let free = |deed: Deed| one.acts.contains(&(deed, None));
    if let Some((_, _, deed)) = stage
        .company
        .tried
        .take_if(|(on, who, deed)| (*on, *who) == (day, peer) && !free(*deed))
    {
        // It could be done a moment ago, and today it no longer can: it has just been done.
        let told = seen.campaign.talk_outcome(peer);
        stage.company.done = told.map(|told| Done {
            day,
            peer,
            deed,
            set: set(seen, peer, Scene(Some(deed))),
            told: told.to_owned(),
        });
        stage.since = 0.0;
        stage.held = false;
    }
    let done = stage
        .company
        .done
        .take_if(|done| done.peer != peer || done.day != day || stage.since > TURN);
    drop(done);
    if let Some(done) = &stage.company.done {
        let on = Act::Company(Scene(Some(done.deed)), peer);
        let (set, told) = (done.set.clone(), done.told.clone());
        stage.since += passed;
        stage.on = Some(on);
        stage.reel = vec![on];
        let key = Some((day, on, Some(DONE)));
        if stage.seen != key {
            put_on(stage, key, set, told, seen.season, library);
        }
        return true;
    }
    let mut acts: Vec<Act> = Scene::all()
        .filter(|scene| scene.0.is_none_or(free))
        .map(|scene| Act::Company(scene, peer))
        .collect();
    let over = match pointed {
        Some(Action::Run(Command::Talk(id, who, deed))) if (id, who) == (seen.id, peer) => {
            Some(deed)
        }
        _ => None,
    };
    if let Some(deed) = over.filter(|&deed| free(deed)) {
        stage.company.tried = Some((day, peer, deed));
    }
    if let Some(scene) = asked {
        acts = vec![Act::Company(scene, peer)];
    } else if let Some(act) = over
        .map(|deed| Act::Company(Scene(Some(deed)), peer))
        .filter(|act| acts.contains(act))
    {
        // It stays under the cursor and moves on once the cursor has left.
        if stage.on != Some(act) {
            stage.on = Some(act);
            stage.since = 0.0;
            stage.held = false;
        }
        stage.since = stage.since.min(TURN - 2.0);
    }
    stage.direct(acts, passed);
    let Some(on @ Act::Company(scene, _)) = stage.on else {
        return false;
    };
    let key = Some((day, on, Some(OPEN)));
    if stage.seen != key {
        let words = caption(seen, one, scene);
        put_on(
            stage,
            key,
            set(seen, peer, scene),
            words,
            seen.season,
            library,
        );
    }
    true
}

#[cfg(test)]
mod tests;
