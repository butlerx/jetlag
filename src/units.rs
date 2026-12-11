use crate::storage::{LocalStorage, StorageError};
use std::fmt;
use yew::hook;

/// Stored outside the `gameNotes.` prefix so "Clear Game" keeps the preference.
const STORAGE_KEY: &str = "settings.units";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Units {
    #[default]
    Imperial,
    Metric,
}

impl Units {
    fn as_str(self) -> &'static str {
        match self {
            Units::Imperial => "imperial",
            Units::Metric => "metric",
        }
    }

    pub fn load() -> Self {
        match LocalStorage::get_raw(STORAGE_KEY).as_deref() {
            Some("metric") => Units::Metric,
            _ => Units::Imperial,
        }
    }

    pub fn save(self) -> Result<(), StorageError> {
        LocalStorage::set_raw(STORAGE_KEY, self.as_str())
    }
}

impl fmt::Display for Units {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Units::Imperial => write!(f, "Miles"),
            Units::Metric => write!(f, "Kilometres"),
        }
    }
}

/// Current unit preference. Falls back to imperial outside a provider.
#[hook]
pub fn use_units() -> Units {
    crate::settings::use_settings().units
}
