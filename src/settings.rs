use crate::{edition::Edition, storage::StorageError, units::Units};
use yew::prelude::*;

/// Every user preference, shared through one context. Each preference is
/// still saved under its own storage key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    pub units: Units,
    pub edition: Edition,
}

impl Settings {
    pub fn load() -> Self {
        Self {
            units: Units::load(),
            edition: Edition::load(),
        }
    }

    pub fn save(self) -> Result<(), StorageError> {
        self.units.save()?;
        self.edition.save()
    }
}

pub type SettingsContext = UseStateHandle<Settings>;

/// Current settings. Falls back to the defaults outside a provider.
#[hook]
pub fn use_settings() -> Settings {
    use_context::<SettingsContext>().map_or_else(Settings::default, |ctx| *ctx)
}
