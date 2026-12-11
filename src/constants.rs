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

    /// Local storage key for one of this mode's fields in one game. Expert
    /// notes live under their own prefix so they never collide with the
    /// standard book's.
    pub fn storage_key(&self, game_id: &str, field_id: &str) -> String {
        match self.edition() {
            Edition::Standard => format!("{game_id}.{}.{field_id}", self.title),
            Edition::Expert => format!("{game_id}.expert.{}.{field_id}", self.title),
        }
    }
}

// Include the generated game modes from build.rs
include!(concat!(env!("OUT_DIR"), "/game_modes.rs"));

/// Game modes that belong to the given edition, in book order.
pub fn game_modes(edition: Edition) -> impl Iterator<Item = &'static GameMode> {
    GAME_MODES.iter().filter(move |gm| gm.edition() == edition)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_falls_back_to_imperial_when_no_metric_label() {
        let field = Field {
            id: "x",
            kind: FieldKind::Text,
            label: "1 Mile",
            label_metric: None,
            description: None,
            description_metric: None,
        };
        assert_eq!(field.label(Units::Metric), "1 Mile");
        assert_eq!(field.label(Units::Imperial), "1 Mile");
    }

    #[test]
    fn label_uses_metric_label_when_present() {
        let field = Field {
            id: "x",
            kind: FieldKind::Text,
            label: "1 Mile",
            label_metric: Some("1.6 km"),
            description: Some("miles"),
            description_metric: Some("km"),
        };
        assert_eq!(field.label(Units::Metric), "1.6 km");
        assert_eq!(field.description(Units::Metric), Some("km"));
        assert_eq!(field.description(Units::Imperial), Some("miles"));
    }

    #[test]
    fn expert_storage_keys_never_collide_with_standard() {
        assert_eq!(radar_mode().storage_key("g1", "a"), "g1.radar.a");
        assert_eq!(
            expert_radar_mode().storage_key("g1", "a"),
            "g1.expert.radar.a"
        );
    }

    #[test]
    fn accessors_return_the_named_mode() {
        assert_eq!(matching_mode().title, "matching");
        assert_eq!(matching_mode().edition(), Edition::Standard);
        assert_eq!(expert_matching_mode().title, "matching");
        assert_eq!(expert_matching_mode().edition(), Edition::Expert);
        assert_eq!(expert_weather_mode().title, "weather");
    }

    #[test]
    fn only_photo_modes_are_checklists() {
        for mode in GAME_MODES {
            assert_eq!(
                mode.is_checklist(),
                mode.title == "photos",
                "{}",
                mode.title
            );
        }
    }

    #[test]
    fn radar_choose_is_the_only_custom_label_field() {
        let custom = GAME_MODES
            .iter()
            .flat_map(|mode| mode.categories.iter().map(move |cat| (mode, cat)))
            .flat_map(|(mode, cat)| cat.fields.iter().map(move |field| (mode, field)))
            .filter(|(_, field)| field.kind == FieldKind::CustomLabel)
            .map(|(mode, field)| (mode.title, mode.expert, field.id))
            .collect::<Vec<_>>();
        assert_eq!(custom, [("radar", false, "choose")]);
    }

    #[test]
    fn field_ids_are_unique_within_a_mode() {
        for mode in GAME_MODES {
            let mut ids = std::collections::HashSet::new();
            for field in mode.categories.iter().flat_map(|cat| cat.fields) {
                assert!(
                    ids.insert(field.id),
                    "duplicate {} in {}",
                    field.id,
                    mode.title
                );
            }
        }
    }
}
