use crate::{edition::Edition, units::Units};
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
}

pub type SettingsContext = UseStateHandle<Settings>;

/// Current settings. Falls back to the defaults outside a provider.
#[hook]
pub fn use_settings() -> Settings {
    use_context::<SettingsContext>().map_or_else(Settings::default, |ctx| *ctx)
}
