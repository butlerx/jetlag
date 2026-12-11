use crate::{edition::Edition, units::Units};

/// How a field is filled in, set in `game_modes.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// A free-text notes input.
    Text,
    /// A notes input plus a second input naming what the notes are about.
    CustomLabel,
    /// A done/not-done toggle.
    Checkbox,
}

#[derive(Debug, PartialEq)]
pub struct Field {
    pub id: &'static str,
    pub kind: FieldKind,
    pub label: &'static str,
    pub label_metric: Option<&'static str>,
    pub description: Option<&'static str>,
    pub description_metric: Option<&'static str>,
}

impl Field {
    /// Label in the requested units, falling back to the default label.
    pub fn label(&self, units: Units) -> &'static str {
        match units {
            Units::Metric => self.label_metric.unwrap_or(self.label),
            Units::Imperial => self.label,
        }
    }

    /// Description in the requested units, falling back to the default description.
    pub fn description(&self, units: Units) -> Option<&'static str> {
        match units {
            Units::Metric => self.description_metric.or(self.description),
            Units::Imperial => self.description,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Category {
    pub title: &'static str,
    pub distance: Option<&'static str>,
    pub distance_metric: Option<&'static str>,
    pub fields: &'static [Field],
}

impl Category {
    /// Distance in the requested units, falling back to the default distance.
    pub fn distance(&self, units: Units) -> Option<&'static str> {
        match units {
            Units::Metric => self.distance_metric.or(self.distance),
            Units::Imperial => self.distance,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct GameMode {
    pub title: &'static str,
    pub expert: bool,
    pub categories: &'static [Category],
}

impl GameMode {
    pub fn edition(&self) -> Edition {
        if self.expert {
            Edition::Expert
        } else {
            Edition::Standard
        }
    }

    /// Whether every field is a done/not-done checkbox.
    pub fn is_checklist(&self) -> bool {
        self.categories
            .iter()
            .flat_map(|cat| cat.fields)
            .all(|field| field.kind == FieldKind::Checkbox)
    }

    /// Local storage key for one of this mode's fields. Expert notes live under
    /// their own prefix so they never collide with the standard book's.
    pub fn storage_key(&self, field_id: &str) -> String {
        match self.edition() {
            Edition::Standard => format!("{}.{field_id}", self.title),
            Edition::Expert => format!("expert.{}.{field_id}", self.title),
        }
    }
}

// Include the generated game modes from build.rs
include!(concat!(env!("OUT_DIR"), "/game_modes.rs"));

/// Game modes that belong to the given edition, in book order.
pub fn game_modes(edition: Edition) -> impl Iterator<Item = &'static GameMode> {
    GAME_MODES.iter().filter(move |gm| gm.edition() == edition)
}
