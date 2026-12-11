use crate::storage::{LocalStorage, StorageError};
use implicit_clone::unsync::IString;
use serde::{Deserialize, Serialize};
use std::rc::Rc;
use yew::prelude::*;

/// Outside the `gameNotes.` prefix, so clearing a game's notes keeps the list.
const LIST_KEY: &str = "games.list";
const CURRENT_KEY: &str = "games.current";

/// Name given to the first game, which holds any notes saved before multiple
/// games existed.
const FIRST_GAME_NAME: &str = "Game 1";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Game {
    /// Part of every storage key for this game's notes. Never changes.
    pub id: IString,
    pub name: IString,
}

/// Every saved game and which one is open. Always holds at least one game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Games {
    list: Vec<Game>,
    current: IString,
}

pub enum GamesAction {
    Select(IString),
    /// Create a game and open it. The caller picks the id, so the reducer
    /// stays pure.
    Create {
        id: IString,
        name: IString,
    },
    /// Remove a game from the list. Its notes must be cleared separately.
    Delete(IString),
}

impl Games {
    fn new(list: Vec<Game>, current: IString) -> Self {
        let mut games = Self { list, current };
        games.repair();
        games
    }

    /// Keep the invariants: at least one game, and `current` names one.
    fn repair(&mut self) {
        if self.list.is_empty() {
            self.list.push(Game {
                id: new_id(),
                name: FIRST_GAME_NAME.into(),
            });
        }
        if !self.list.iter().any(|game| game.id == self.current) {
            self.current = self.list[0].id.clone();
        }
    }

    /// Load the saved games. On the first run, notes saved before multiple
    /// games existed move into a new "Game 1".
    pub fn load() -> Self {
        let Some(json) = LocalStorage::get_raw(LIST_KEY) else {
            let first = Game {
                id: new_id(),
                name: FIRST_GAME_NAME.into(),
            };
            if let Err(err) = LocalStorage::migrate_legacy_notes(&first.id) {
                log::error!("failed to move existing notes into {FIRST_GAME_NAME}: {err}");
            }
            let current = first.id.clone();
            return Self::new(vec![first], current);
        };
        let list = serde_json::from_str(&json).unwrap_or_else(|err| {
            log::error!("saved game list is unreadable, starting a new one: {err}");
            Vec::new()
        });
        let current = LocalStorage::get_raw(CURRENT_KEY).unwrap_or_default();
        Self::new(list, current.into())
    }

    pub fn save(&self) -> Result<(), StorageError> {
        let json =
            serde_json::to_string(&self.list).map_err(|err| StorageError::Js(err.to_string()))?;
        LocalStorage::set_raw(LIST_KEY, &json)?;
        LocalStorage::set_raw(CURRENT_KEY, &self.current)
    }

    pub fn list(&self) -> &[Game] {
        &self.list
    }

    pub fn current(&self) -> &Game {
        self.list
            .iter()
            .find(|game| game.id == self.current)
            .expect("repair() keeps current pointing at a game")
    }
}

impl Reducible for Games {
    type Action = GamesAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut games = (*self).clone();
        match action {
            GamesAction::Select(id) => games.current = id,
            GamesAction::Create { id, name } => {
                let mut unique = id.to_string();
                while games.list.iter().any(|game| game.id == unique.as_str()) {
                    unique.push('x');
                }
                let id = IString::from(unique);
                games.list.push(Game {
                    id: id.clone(),
                    name,
                });
                games.current = id;
            }
            // The last game can't be deleted; clear its notes instead.
            GamesAction::Delete(id) if games.list.len() > 1 => {
                games.list.retain(|game| game.id != id);
            }
            GamesAction::Delete(_) => {}
        }
        games.repair();
        Rc::new(games)
    }
}

/// A new game id: the current time in base 36. Safe for any game name,
/// unlike deriving the id from the name.
pub fn new_id() -> IString {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let mut millis = js_sys::Date::now() as u64;
    let mut digits = Vec::new();
    loop {
        let digit = u8::try_from(millis % 36).expect("a value below 36 fits in u8");
        digits.push(char::from_digit(digit.into(), 36).expect("digit is below 36"));
        millis /= 36;
        if millis == 0 {
            break;
        }
    }
    format!("g{}", digits.iter().rev().collect::<String>()).into()
}

pub type GamesContext = UseReducerHandle<Games>;

/// The open game.
#[hook]
pub fn use_current_game() -> Game {
    use_context::<GamesContext>()
        .expect("rendered outside a GamesContext provider")
        .current()
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(id: &str) -> Game {
        Game {
            id: id.into(),
            name: format!("Game {id}").into(),
        }
    }

    fn games(ids: &[&str], current: &str) -> Rc<Games> {
        Rc::new(Games::new(
            ids.iter().map(|id| game(id)).collect(),
            current.into(),
        ))
    }

    #[test]
    fn unknown_current_falls_back_to_the_first_game() {
        assert_eq!(games(&["a", "b"], "missing").current().id, "a");
    }

    #[test]
    fn create_adds_and_opens_the_game() {
        let next = games(&["a"], "a").reduce(GamesAction::Create {
            id: "b".into(),
            name: "Paris".into(),
        });
        assert_eq!(next.list().len(), 2);
        assert_eq!(next.current().name, "Paris");
    }

    #[test]
    fn create_never_reuses_an_id() {
        let next = games(&["a"], "a").reduce(GamesAction::Create {
            id: "a".into(),
            name: "Twin".into(),
        });
        assert_eq!(next.list().len(), 2);
        assert_ne!(next.list()[0].id, next.list()[1].id);
    }

    #[test]
    fn deleting_the_open_game_opens_another() {
        let next = games(&["a", "b"], "b").reduce(GamesAction::Delete("b".into()));
        assert_eq!(next.list().len(), 1);
        assert_eq!(next.current().id, "a");
    }

    #[test]
    fn the_last_game_cannot_be_deleted() {
        let next = games(&["a"], "a").reduce(GamesAction::Delete("a".into()));
        assert_eq!(next.list().len(), 1);
    }

    #[test]
    fn select_ignores_unknown_ids() {
        let next = games(&["a", "b"], "a").reduce(GamesAction::Select("nope".into()));
        assert_eq!(next.current().id, "a");
    }

    #[test]
    fn game_list_round_trips_through_json() {
        let list = vec![game("a"), game("b")];
        let json = serde_json::to_string(&list).expect("serialises");
        assert_eq!(
            serde_json::from_str::<Vec<Game>>(&json).expect("parses"),
            list
        );
    }
}
