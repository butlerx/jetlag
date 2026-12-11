use implicit_clone::unsync::IString;
use wasm_bindgen::{JsCast, JsValue};

/// Prefix for game notes. Each game's notes sit under `notes.<game id>.`.
pub const NOTES_PREFIX: &str = "notes.";
/// Prefix notes were saved under before multiple games existed, as
/// `gameNotes.<mode>.<field>`. Read only to move those notes into a game.
pub const OLD_NOTES_PREFIX: &str = "gameNotes.";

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
        Self::get_raw(&format!("{NOTES_PREFIX}{}", key.as_ref())).map(IString::from)
    }

    /// Save a game note.
    pub fn set(key: impl AsRef<str>, value: &str) -> Result<(), StorageError> {
        Self::set_raw(&format!("{NOTES_PREFIX}{}", key.as_ref()), value)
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
        for key in Self::keys_with_prefix(&storage, &format!("{NOTES_PREFIX}{game_id}."))? {
            storage.remove_item(&key)?;
        }
        Ok(())
    }

    /// Every note key, current and old prefix alike, in full.
    pub fn note_keys() -> Result<Vec<String>, StorageError> {
        let storage = Self::raw()?;
        let mut keys = Self::keys_with_prefix(&storage, NOTES_PREFIX)?;
        keys.extend(Self::keys_with_prefix(&storage, OLD_NOTES_PREFIX)?);
        Ok(keys)
    }

    /// Move a value from one full key to another. The old key is removed
    /// before the new one is written, so a full storage still has room; if
    /// the write fails, the old key is put back and nothing is lost. If the
    /// new key already holds a value, nothing moves, so nothing is
    /// overwritten.
    pub fn move_key(from: &str, to: &str) -> Result<(), StorageError> {
        let storage = Self::raw()?;
        if storage.get_item(to)?.is_some() {
            return Ok(());
        }
        let Some(value) = storage.get_item(from)? else {
            return Ok(());
        };
        storage.remove_item(from)?;
        if let Err(err) = storage.set_item(to, &value) {
            if let Err(restore) = storage.set_item(from, &value) {
                log::error!("failed to restore {from} after a failed move: {restore:?}");
            }
            return Err(err.into());
        }
        Ok(())
    }
}
