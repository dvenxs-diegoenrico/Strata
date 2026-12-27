//! Drawing the land, its woods and its towns again when the season or the houses change. It is
//! millions of vertices, so it is done behind the scenes, and what was there stays on screen
//! until the new is ready; the level of detail in view goes first. In the browser, which has no
//! threads to spare, the same steps are taken one at a time with frames between them.
use std::collections::VecDeque;
use std::sync::{Arc, OnceLock};

use bevy::prelude::*;
use bevy::tasks::{block_on, poll_once, AsyncComputeTaskPool, Task};
use strata_sim::terrain::Terrain;

use crate::atlas::Atlas;
use crate::palette::Palette;
use crate::parcels::{self, sheets, InView, Parcel, Parcelled, Sheet};
use crate::relief::{self, ReliefMesh};
use crate::scenery;
use crate::Shown;

/// Frames between one step and the next.
const REST: u32 = if cfg!(target_arch = "wasm32") { 12 } else { 0 };

/// What is drawn again as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    /// The land and, as a second sheet, its water.
    Land,
    Woods,
    Towns,
}

pub const ALL: [What; 3] = [What::Land, What::Towns, What::Woods];

/// Everything a drawing is made from, as it was when it was asked for.
pub struct Subject {
    terrain: Terrain,
    palette: Palette,
    atlas: Arc<Atlas>,
    shown: Shown,
    lay: Arc<OnceLock<relief::Lay>>,
    // Both levels of detail are cut from the same mesh, which is built once.
    relief: OnceLock<ReliefMesh>,
    woods: OnceLock<(ReliefMesh, Vec<[f32; 2]>)>,
    towns: OnceLock<ReliefMesh>,
}

impl Subject {
    /// `lay` is the lie of this very terrain, or is still to be worked out.
    pub fn new(
        terrain: &Terrain,
        palette: &Palette,
        atlas: &Arc<Atlas>,
        shown: Shown,
        lay: &Arc<OnceLock<relief::Lay>>,
    ) -> Self {
        Self {
            terrain: terrain.clone(),
            palette: palette.clone(),
            atlas: atlas.clone(),
            shown,
            lay: lay.clone(),
            relief: OnceLock::new(),
            woods: OnceLock::new(),
            towns: OnceLock::new(),
        }
    }

    /// The parcels of one thing at one level of detail: a list for each sheet it is made of.
    pub fn draw(&self, what: What, coarse: bool) -> Drawn {
        let (terrain, palette) = (&self.terrain, &self.palette);
        let from_afar = |mesh: &ReliefMesh, cell| vec![sheets(&parcels::coarse(mesh, cell), None)];
        match what {
            What::Land => {
                let whole = self.relief.get_or_init(|| {
                    let lay = self.lay.get_or_init(|| relief::Lay::of(terrain));
                    relief::build_on(lay, terrain, palette, &self.atlas, &self.shown.climate)
                });
                // Made coarse while still whole: apart, land and water would draw their common
                // shore differently, and the dark would show between them.
                let (land, sea) = if coarse {
                    relief::part_sea(&parcels::coarse(whole, parcels::LAND))
                } else {
                    relief::part_sea(whole)
                };
                vec![sheets(&land, None), sheets(&sea, None)]
            }
            What::Woods => {
                let (trees, bends) = self
                    .woods
                    .get_or_init(|| scenery::trees_sway(terrain, palette, &self.shown.climate));
                if coarse {
                    from_afar(trees, parcels::TREES)
                } else {
                    vec![sheets(trees, Some(bends))]
                }
            }
            What::Towns => {
                let houses = self.towns.get_or_init(|| {
                    scenery::towns(terrain, palette, &self.shown.climate, &self.shown.houses)
                });
                if coarse {
                    from_afar(houses, parcels::HOUSES)
                } else {
                    vec![sheets(houses, None)]
                }
            }
        }
    }
}

/// Something to draw, at which level of detail (coarse or not), from what.
type Order = (What, bool, Arc<Subject>);
/// A list of parcels for each sheet.
type Drawn = Vec<Vec<Sheet>>;

/// The drawings asked for and not yet on screen.
#[derive(Resource, Default)]
pub struct Backlog {
    orders: VecDeque<Order>,
    at_work: Option<(What, bool, Task<Drawn>)>,
    rest: u32,
    /// What of this island has been drawn as built, at least once.
    near: Vec<What>,
    /// The lie of this island's land.
    pub lay: Arc<OnceLock<relief::Lay>>,
}

impl Backlog {
    /// Asks for new drawings of these. One already waiting keeps its turn and is drawn from the
    /// newer subject: at full speed something changes every moment, and whatever went back to
    /// the end of the line each time would never be drawn.
    pub fn ask(&mut self, whats: &[What], levels: &[bool], subject: Subject) {
        let subject = Arc::new(subject);
        for &level in levels {
            for &what in whats {
                let waiting = self
                    .orders
                    .iter_mut()
                    .find(|(w, coarse, _)| (*w, *coarse) == (what, level));
                match waiting {
                    Some(order) => order.2 = subject.clone(),
                    None => self.orders.push_back((what, level, subject.clone())),
                }
            }
        }
    }

    /// Whether everything asked for is on screen.
    pub fn is_done(&self) -> bool {
        self.orders.is_empty() && self.at_work.is_none()
    }
}

/// Puts a finished drawing on screen in place of the last, and starts on the next.
pub fn work_off(
    mut commands: Commands,
    mut backlog: ResMut<Backlog>,
    mut view: ResMut<InView>,
    mut meshes: ResMut<Assets<Mesh>>,
    roots: Query<(Entity, &Parcelled)>,
    parcels: Query<(Entity, &Parcel, &ChildOf)>,
) {
    if backlog.is_done() {
        return;
    }
    if let Some((what, coarse, task)) = &mut backlog.at_work {
        let Some(mut drawn) = block_on(poll_once(task)) else {
            return;
        };
        let (what, coarse) = (*what, *coarse);
        backlog.at_work = None;
        backlog.rest = REST;
        for (root, how) in roots.iter().filter(|(_, how)| how.what == what) {
            for (old, parcel, of) in &parcels {
                if of.parent() == root && parcel.coarse == coarse {
                    commands.entity(old).despawn();
                }
            }
            let sheets = std::mem::take(&mut drawn[how.sheet]);
            parcels::lay(&mut commands, &mut meshes, root, how, coarse, sheets);
        }
        if !coarse && !backlog.near.contains(&what) {
            backlog.near.push(what);
            view.near_is_ready = backlog.near.len() == ALL.len();
        }
    }
    if backlog.rest > 0 {
        backlog.rest -= 1;
        return;
    }
    if let Some((what, coarse, subject)) = backlog.orders.pop_front() {
        let task = AsyncComputeTaskPool::get().spawn(async move { subject.draw(what, coarse) });
        backlog.at_work = Some((what, coarse, task));
    }
}

/// Asks for what the season, the works in the fields or the houses have changed.
pub fn ask_for(
    backlog: &mut Backlog,
    view: &InView,
    (before, now): (&Shown, Shown),
    subject: impl FnOnce(&Arc<OnceLock<relief::Lay>>) -> Subject,
) {
    let mut whats = Vec::new();
    if now.climate != before.climate {
        whats.extend([What::Land, What::Woods]);
    }
    if now.houses != before.houses || now.climate.settled != before.climate.settled {
        whats.push(What::Towns);
    }
    if !whats.is_empty() {
        let subject = subject(&backlog.lay);
        backlog.ask(&whats, &[view.far, !view.far], subject);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenery::Houses;
    use crate::seasons::Climate;
    use crate::sim::Sim;

    #[test]
    fn what_changes_all_the_time_does_not_keep_the_rest_waiting() {
        let sim = Sim::new(42);
        let world = sim.world();
        let shown = Shown {
            climate: Climate::of(world),
            houses: Houses::of(world),
        };
        let (palette, atlas) = (Palette::load().unwrap(), Arc::new(Atlas::load().unwrap()));
        let terrain = world.campaign().unwrap().terrain();
        let mut backlog = Backlog::default();
        let subject =
            |backlog: &Backlog| Subject::new(terrain, &palette, &atlas, shown, &backlog.lay);
        let first = subject(&backlog);
        backlog.ask(&ALL, &[false], first);
        let mut drawn = Vec::new();
        // Each time one is taken, the houses have changed again.
        for _ in 0..4 {
            let (what, coarse, _) = backlog.orders.pop_front().unwrap();
            drawn.push((what, coarse));
            let again = subject(&backlog);
            backlog.ask(&[What::Towns], &[true, false], again);
        }
        for what in ALL {
            assert!(
                drawn.contains(&(what, false)),
                "{what:?} never came up: {drawn:?}"
            );
        }
        assert!(backlog.orders.len() <= 2, "orders do not pile up");
    }
}
