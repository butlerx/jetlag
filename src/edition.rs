use crate::storage::{LocalStorage, StorageError};
use std::fmt;
use yew::hook;

/// Stored outside the `gameNotes.` prefix so "Clear Game" keeps the preference.
const STORAGE_KEY: &str = "settings.edition";

/// Which investigation book is in play.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Edition {
    #[default]
    Standard,
    Expert,
}

impl Edition {
    fn as_str(self) -> &'static str {
        match self {
            Edition::Standard => "standard",
            Edition::Expert => "expert",
        }
    }

    pub fn load() -> Self {
        match LocalStorage::get_raw(STORAGE_KEY).as_deref() {
            Some("expert") => Edition::Expert,
            _ => Edition::Standard,
        }
    }

    pub fn save(self) -> Result<(), StorageError> {
        LocalStorage::set_raw(STORAGE_KEY, self.as_str())
    }
}

impl fmt::Display for Edition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Edition::Standard => write!(f, "Standard"),
            Edition::Expert => write!(f, "Expert"),
        }
    }
}

/// Current edition. Falls back to standard outside a provider.
#[hook]
pub fn use_edition() -> Edition {
    crate::settings::use_settings().edition
}
