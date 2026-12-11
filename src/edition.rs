use std::fmt;
use wasm_bindgen::UnwrapThrowExt;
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

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn load() -> Self {
        match Self::storage().and_then(|s| s.get_item(STORAGE_KEY).ok().flatten()) {
            Some(v) if v == "expert" => Edition::Expert,
            _ => Edition::Standard,
        }
    }

    pub fn save(self) {
        if let Some(storage) = Self::storage() {
            storage
                .set_item(STORAGE_KEY, self.as_str())
                .expect_throw("failed to set local storage");
        }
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
