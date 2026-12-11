use implicit_clone::unsync::IString;
use wasm_bindgen::{JsCast, JsValue};

/// Prefix for game notes. Each game's notes sit under `gameNotes.<game id>.`.
const PREFIX: &str = "gameNotes.";

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StorageError {
    /// The browser has no `localStorage`, or blocks access to it.
    #[error("browser storage is unavailable")]
    Unavailable,
    /// The browser refused the operation, for example because storage is full.
    #[error("{0}")]
    Js(String),
}

impl From<JsValue> for StorageError {
    fn from(value: JsValue) -> Self {
        match value.dyn_into::<js_sys::Error>() {
            Ok(error) => Self::Js(error.message().into()),
            Err(value) => Self::Js(format!("{value:?}")),
        }
    }
}

/// Raw `localStorage` access. Values are stored as plain strings, not JSON,
/// so notes saved by earlier versions keep loading.
#[derive(Debug)]
pub struct LocalStorage;

impl LocalStorage {
    fn raw() -> Result<web_sys::Storage, StorageError> {
        web_sys::window()
            .ok_or(StorageError::Unavailable)?
            .local_storage()
            .map_err(|_| StorageError::Unavailable)?
            .ok_or(StorageError::Unavailable)
    }

    /// Value of a game note, if one has been saved.
    pub fn get(key: impl AsRef<str>) -> Option<IString> {
        Self::get_raw(&format!("{PREFIX}{}", key.as_ref())).map(IString::from)
    }

    /// Save a game note.
    pub fn set(key: impl AsRef<str>, value: &str) -> Result<(), StorageError> {
        Self::set_raw(&format!("{PREFIX}{}", key.as_ref()), value)
    }

    /// Value stored under a key outside the game-notes prefix.
    pub fn get_raw(key: &str) -> Option<String> {
        Self::raw().ok()?.get_item(key).ok().flatten()
    }

    /// Save a value under a key outside the game-notes prefix, so "Clear
    /// Game" keeps it.
    pub fn set_raw(key: &str, value: &str) -> Result<(), StorageError> {
        Ok(Self::raw()?.set_item(key, value)?)
    }

    /// Every stored key that starts with `prefix`.
    fn keys_with_prefix(
        storage: &web_sys::Storage,
        prefix: &str,
    ) -> Result<Vec<String>, StorageError> {
        // Collect first: removing keys while indexing would skip some.
        Ok((0..storage.length()?)
            .filter_map(|index| storage.key(index).ok().flatten())
            .filter(|key| key.starts_with(prefix))
            .collect())
    }

    /// Delete every note of one game. Other games and settings are kept.
    pub fn clear_game(game_id: &str) -> Result<(), StorageError> {
        let storage = Self::raw()?;
        for key in Self::keys_with_prefix(&storage, &format!("{PREFIX}{game_id}."))? {
            storage.remove_item(&key)?;
        }
        Ok(())
    }

    /// Move notes saved before multiple games existed, which have no game id
    /// in their key, into the given game.
    pub fn migrate_legacy_notes(game_id: &str) -> Result<(), StorageError> {
        let storage = Self::raw()?;
        for key in Self::keys_with_prefix(&storage, PREFIX)? {
            let Some(value) = storage.get_item(&key)? else {
                continue;
            };
            let rest = &key[PREFIX.len()..];
            storage.set_item(&format!("{PREFIX}{game_id}.{rest}"), &value)?;
            storage.remove_item(&key)?;
        }
        Ok(())
    }
}
