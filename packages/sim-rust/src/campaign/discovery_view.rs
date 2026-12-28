//! Read-only views of the discovery layer for the panels: each field's knowledge with the next
//! technique it is working towards, and the Spanish names of what a town holds. Nothing here
//! writes state.
use super::discoveries::rules;
use super::Campaign;

/// One field of knowledge in a town.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldProgress {
    pub label: &'static str,
    pub points: u32,
    /// The first technique of this field the town does not hold: its name and threshold.
    pub next: Option<(&'static str, u32)>,
}

/// The Spanish name of a technique.
pub(super) fn technique_label(id: &str) -> Option<&'static str> {
    let found = rules().techniques.iter().find(|t| t.id == id);
    found.map(|t| t.label.as_str())
}

impl Campaign {
    /// Knowledge per field in a town, with the technique each field is closest to next.
    /// Empty when the layer is off.
    pub fn field_progress(&self, town: usize) -> Vec<FieldProgress> {
        let held = self.techniques(town);
        let r = rules();
        self.field_knowledge(town)
            .into_iter()
            .enumerate()
            .map(|(field, (label, points))| FieldProgress {
                label,
                points,
                next: r
                    .techniques
                    .iter()
                    .find(|t| {
                        t.field == field
                            && self.technique_in_play(t)
                            && !held.contains(&t.id.as_str())
                    })
                    .map(|t| (t.label.as_str(), t.threshold)),
            })
            .collect()
    }

    /// Spanish names of the techniques a town holds, in data order (prerequisites first).
    pub fn technique_labels(&self, town: usize) -> Vec<&'static str> {
        let held = self.techniques(town);
        rules()
            .techniques
            .iter()
            .filter(|t| held.contains(&t.id.as_str()))
            .map(|t| t.label.as_str())
            .collect()
    }
}
