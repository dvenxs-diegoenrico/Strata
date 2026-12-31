//! How long a walk takes. The view knows the real ground and says so through [`Ground`]; without
//! it [`Paces`] gives round figures by the kind of place.
use super::rules::rules;
use super::Place;

/// Minutes to walk from one place to another. Places are of the town the day is planned for.
/// It must be the same both ways, and nothing for a place to itself.
pub trait Ground {
    fn minutes(&self, from: Place, to: Place) -> u16;
}

/// Round figures (`walks` in `routines.json`), for when nobody measured.
#[derive(Debug, Clone, Copy, Default)]
pub struct Paces;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plaza,
    Home,
    Shop,
    Land,
    Sea,
    Hamlet,
    Away,
}

fn kind(place: Place) -> Kind {
    match place {
        Place::Hall
        | Place::Plaza
        | Place::Well
        | Place::Bench
        | Place::Stall(_)
        | Place::Bier(_)
        | Place::Rounds => Kind::Plaza,
        Place::Home(_) => Kind::Home,
        Place::Granary
        | Place::Library
        | Place::School
        | Place::Chapel
        | Place::Smithy
        | Place::Mill
        | Place::Bakery
        | Place::Brewery
        | Place::Bank
        | Place::Works(_)
        | Place::Graveyard => Kind::Shop,
        Place::Field(_)
        | Place::Shore
        | Place::Dock
        | Place::Woods
        | Place::Rock
        | Place::Pasture
        // Where the road leaves the town: as far as its fields.
        | Place::Road { .. } => Kind::Land,
        Place::Sea => Kind::Sea,
        Place::Hamlet(_) => Kind::Hamlet,
        Place::Away(_) => Kind::Away,
    }
}

impl Ground for Paces {
    fn minutes(&self, from: Place, to: Place) -> u16 {
        if from == to {
            return 0;
        }
        let walks = rules().walks;
        let (a, b) = (kind(from), kind(to));
        let far = |kind| match kind {
            Kind::Plaza => 0,
            Kind::Home => walks.home_plaza,
            Kind::Shop => walks.shop,
            Kind::Land => walks.land,
            Kind::Sea => walks.land + walks.sea,
            Kind::Hamlet => walks.hamlet,
            Kind::Away => walks.away,
        };
        match (a, b) {
            (Kind::Plaza, Kind::Plaza) => walks.plaza,
            (Kind::Home, Kind::Home) => walks.home_home,
            // Only those who live at a hamlet go to its well.
            (Kind::Home, Kind::Hamlet) | (Kind::Hamlet, Kind::Home) => walks.plaza,
            // The boat is at the shore: the row out is all there is between them.
            (Kind::Land, Kind::Sea) | (Kind::Sea, Kind::Land) => walks.sea,
            (Kind::Land, Kind::Land) => walks.shop,
            // By way of the plaza.
            _ => (far(a) + far(b)).max(walks.plaza),
        }
    }
}
