//! Causal threads of the chronicle (DESIGN §12, "Why?"). Every event may name the earlier event
//! that caused it, so the chronicle is a forest: a root (a flood, a decree, a war) and everything
//! that followed from it. This module reads that forest and never changes the simulation, so
//! nothing here touches replays or hashes.
//!
//! - [`causes`] walks up from an event to its root: the answer to "why did this happen?".
//! - [`consequences`] walks down from an event: everything it set off, in id order.
//! - [`threads`] ranks the roots of crisis kinds by how much followed from them, with the town and
//!   the people involved, so a panel or a report can jump straight to the place or the agent.
//! - [`depth_stats`] summarises how deep the causal links of a world go (audit metric).
//!
//! Event ids are dense and a cause is always an earlier id, so one pass in id order is enough.
use crate::campaign::{Campaign, Event, EventKind};
use crate::demo_world::World;

/// Kinds that start a crisis thread: disasters, decrees, wars and unrest. Daily weather is left
/// out: every harvest names it, so it would bury the real crises.
pub const CRISIS_KINDS: [EventKind; 9] = [
    EventKind::Flood,
    EventKind::Fire,
    EventKind::Volcano,
    EventKind::Epidemic,
    EventKind::War,
    EventKind::Decree,
    EventKind::Shortage,
    EventKind::Blight,
    EventKind::Unrest,
];

/// One crisis and everything that followed from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Thread {
    pub root: usize,
    pub kind: EventKind,
    pub day: u32,
    /// The town to jump to (the root's, or else the first town a consequence names).
    pub town: Option<usize>,
    /// Every person named along the thread, ascending, without repeats.
    pub people: Vec<usize>,
    /// Events that descend from the root (the root not counted).
    pub size: usize,
    /// Longest cause chain below the root.
    pub depth: u32,
    /// Deaths, career changes, unrest and law events inside the thread.
    pub deaths: u32,
    pub careers: u32,
    pub unrest: u32,
    pub laws: u32,
}

/// Depth of causal links over a whole world.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DepthStats {
    pub events: u64,
    /// Events that name a cause.
    pub caused: u64,
    pub max_depth: u32,
    /// Mean depth of caused events, in hundredths.
    pub mean_depth_x100: u64,
    /// Events at depth 3 or more: chains of at least four links.
    pub long_chains: u64,
}

fn all(campaign: &Campaign) -> Vec<&Event> {
    campaign.events().collect()
}

/// Depth of every event: 0 for a root, parent's depth + 1 otherwise.
fn depths(events: &[&Event]) -> Vec<u32> {
    let mut depth = vec![0u32; events.len()];
    for (i, event) in events.iter().enumerate() {
        if let Some(cause) = event.cause.filter(|&c| c < i) {
            depth[i] = depth[cause] + 1;
        }
    }
    depth
}

/// The chain from an event up to its root, the event first and the root last.
pub fn causes(world: &World, event: usize) -> Vec<usize> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let mut chain = Vec::new();
    let mut next = Some(event);
    while let Some(id) = next {
        let Some(e) = campaign.event(id) else { break };
        chain.push(id);
        // A cause is always an earlier event; anything else would loop.
        next = e.cause.filter(|&c| c < id);
    }
    chain
}

/// Every event that descends from `event`, in id order, at most `limit`.
pub fn consequences(world: &World, event: usize, limit: usize) -> Vec<usize> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let events = all(campaign);
    if event >= events.len() {
        return Vec::new();
    }
    let mut inside = vec![false; events.len()];
    inside[event] = true;
    let mut found = Vec::new();
    for (i, e) in events.iter().enumerate().skip(event + 1) {
        if e.cause.is_some_and(|c| c < i && inside[c]) {
            inside[i] = true;
            found.push(i);
            if found.len() >= limit {
                break;
            }
        }
    }
    found
}

/// Root of every event.
fn roots(events: &[&Event]) -> Vec<usize> {
    let mut root: Vec<usize> = (0..events.len()).collect();
    for (i, event) in events.iter().enumerate() {
        if let Some(cause) = event.cause.filter(|&c| c < i) {
            root[i] = root[cause];
        }
    }
    root
}

/// Crisis threads with at least `min_size` consequences, largest first, at most `limit`.
/// Ties are broken by the earlier root, so the order is deterministic.
pub fn threads(world: &World, min_size: usize, limit: usize) -> Vec<Thread> {
    let Some(campaign) = world.campaign() else {
        return Vec::new();
    };
    let events = all(campaign);
    let root = roots(&events);
    let depth = depths(&events);
    let mut by_root: std::collections::BTreeMap<usize, Thread> = Default::default();
    for (i, event) in events.iter().enumerate() {
        let r = root[i];
        let start = events[r];
        if !CRISIS_KINDS.contains(&start.kind) {
            continue;
        }
        let thread = by_root.entry(r).or_insert_with(|| Thread {
            root: r,
            kind: start.kind,
            day: start.day,
            town: start.town,
            people: Vec::new(),
            size: 0,
            depth: 0,
            deaths: 0,
            careers: 0,
            unrest: 0,
            laws: 0,
        });
        thread.people.extend(event.actors.iter().copied());
        if i == r {
            continue;
        }
        thread.size += 1;
        thread.depth = thread.depth.max(depth[i] - depth[r]);
        if thread.town.is_none() {
            thread.town = event.town;
        }
        match event.kind {
            EventKind::Death => thread.deaths += 1,
            EventKind::Career => thread.careers += 1,
            EventKind::Unrest => thread.unrest += 1,
            EventKind::Law | EventKind::Politics => thread.laws += 1,
            _ => {}
        }
    }
    let mut list: Vec<Thread> = by_root
        .into_values()
        .filter(|t| t.size >= min_size)
        .map(|mut t| {
            t.people.sort_unstable();
            t.people.dedup();
            t
        })
        .collect();
    list.sort_by(|a, b| b.size.cmp(&a.size).then(a.root.cmp(&b.root)));
    list.truncate(limit);
    list
}

/// How deep the world's causal links go.
pub fn depth_stats(world: &World) -> DepthStats {
    let Some(campaign) = world.campaign() else {
        return DepthStats::default();
    };
    let events = all(campaign);
    let depth = depths(&events);
    let mut stats = DepthStats {
        events: events.len() as u64,
        ..DepthStats::default()
    };
    let mut sum = 0u64;
    for &d in &depth {
        if d > 0 {
            stats.caused += 1;
            sum += u64::from(d);
        }
        if d >= 3 {
            stats.long_chains += 1;
        }
        stats.max_depth = stats.max_depth.max(d);
    }
    stats.mean_depth_x100 = sum * 100 / stats.caused.max(1);
    stats
}

/// Spanish name of an event kind, for reports and panels.
pub fn kind_name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Flood => "Crecida",
        EventKind::Fire => "Incendio",
        EventKind::Volcano => "Volcán",
        EventKind::Epidemic => "Epidemia",
        EventKind::War => "Guerra",
        EventKind::Decree => "Decreto",
        EventKind::Shortage => "Escasez",
        EventKind::Blight => "Plaga",
        EventKind::Unrest => "Descontento",
        EventKind::Feeling => "Carácter",
        EventKind::Holding => "Propiedad",
        EventKind::Homemade => "Casa",
        EventKind::Goods => "Taller",
        EventKind::Survival => "Sustento",
        EventKind::Refuge => "Acogida",
        EventKind::Remembrance => "Recuerdo",
        EventKind::Work => "Trabajo",
        EventKind::Fish => "Pescado",
        EventKind::Custom => "Costumbre",
        EventKind::Fame => "Fama",
        _ => "Suceso",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::{CampaignOptions, Difficulty};
    use crate::lab;

    fn world() -> World {
        lab::run_world(7, 15, Difficulty::Gentle, CampaignOptions::ALL)
    }

    #[test]
    fn a_chain_climbs_to_a_root_through_earlier_events() {
        let w = world();
        let c = w.campaign().unwrap();
        let deep = c.events().rfind(|e| e.cause.is_some()).unwrap().id;
        let chain = causes(&w, deep);
        assert_eq!(chain[0], deep);
        assert!(chain.windows(2).all(|p| p[1] < p[0]));
        assert!(c.event(*chain.last().unwrap()).unwrap().cause.is_none());
    }

    #[test]
    fn consequences_are_exactly_the_events_whose_chain_reaches_the_root() {
        let w = world();
        let thread = threads(&w, 1, 1)
            .pop()
            .expect("a crisis thread in fifteen years");
        let found = consequences(&w, thread.root, usize::MAX);
        assert_eq!(found.len(), thread.size);
        for id in found {
            assert_eq!(*causes(&w, id).last().unwrap(), thread.root);
        }
    }

    #[test]
    fn threads_and_depths_are_deterministic_and_ordered() {
        let (a, b) = (world(), world());
        let (ta, tb) = (threads(&a, 1, 20), threads(&b, 1, 20));
        assert_eq!(ta, tb);
        assert!(ta.windows(2).all(|p| p[0].size >= p[1].size));
        assert!(ta.iter().all(|t| CRISIS_KINDS.contains(&t.kind)));
        let stats = depth_stats(&a);
        assert_eq!(stats, depth_stats(&b));
        assert!(stats.caused > 0 && stats.caused <= stats.events);
    }
}
