use crate::{
    constants::GAME_MODES,
    storage::{LocalStorage, NOTES_PREFIX, OLD_NOTES_PREFIX, StorageError},
};
use implicit_clone::unsync::IString;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::rc::Rc;
use yew::prelude::*;

/// Outside the `notes.` prefix, so clearing a game's notes keeps the list.
const LIST_KEY: &str = "games.list";
const CURRENT_KEY: &str = "games.current";

/// Name given to the first game, which holds any notes saved before multiple
/// games existed.
const FIRST_GAME_NAME: &str = "Game 1";
/// Name for a game holding old-format notes found after the first migration,
/// for example ones a tab still running the old version wrote later.
const RECOVERED_NOTES_NAME: &str = "Recovered notes";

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
    /// Give a game a new name. Its id, and so its notes, stay the same.
    Rename {
        id: IString,
        name: IString,
    },
}

/// Games as loaded at startup, plus anything that went wrong while moving
/// notes, for the app to show once.
pub struct LoadedGames {
    pub games: Games,
    pub problems: Vec<String>,
}

/// What a load must do so that every stored note belongs to a listed game.
/// Keys are full storage keys.
#[derive(Debug, Default, PartialEq, Eq)]
struct Recovery {
    /// Game ids that have notes but are missing from the list.
    orphaned_games: Vec<String>,
    /// Notes from before multiple games existed, `gameNotes.<mode>.<field>`
    /// or `gameNotes.expert.<mode>.<field>`. They move into a game.
    old_format_keys: Vec<String>,
    /// Notes that already belong to a game but use the old prefix,
    /// `gameNotes.<game id>.…`. Only the prefix changes.
    old_prefix_keys: Vec<String>,
}

impl Recovery {
    fn has_moves(&self) -> bool {
        !self.old_format_keys.is_empty() || !self.old_prefix_keys.is_empty()
    }
}

/// Sort note keys by what must happen to them: nothing, a move into a game,
/// a prefix change, or bringing back the unlisted game they belong to.
fn plan_recovery<'a>(
    keys: impl IntoIterator<Item = &'a str>,
    listed: &HashSet<&str>,
    mode_titles: &HashSet<&str>,
) -> Recovery {
    let mut recovery = Recovery::default();
    for key in keys {
        let (old_prefix, rest) = match key.strip_prefix(OLD_NOTES_PREFIX) {
            Some(rest) => (true, rest),
            None => (false, key.strip_prefix(NOTES_PREFIX).unwrap_or(key)),
        };
        let first = rest.split('.').next().unwrap_or_default();
        let is_mode = first == "expert" || mode_titles.contains(first);
        if is_mode {
            // Under the new prefix this shape was never written; leave it.
            if old_prefix {
                recovery.old_format_keys.push(key.to_string());
            }
            continue;
        }
        if old_prefix {
            recovery.old_prefix_keys.push(key.to_string());
        }
        if !listed.contains(first) && !recovery.orphaned_games.iter().any(|id| id == first) {
            recovery.orphaned_games.push(first.to_string());
        }
    }
    recovery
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

    /// Load the saved games, and make sure every stored note belongs to one:
    ///
    /// - on the first run, notes saved before multiple games existed move
    ///   into "Game 1"
    /// - old-format notes found later (a partly failed migration, or a tab
    ///   still on the old version) move into a new "Recovered notes" game, so
    ///   they never overwrite another game's notes
    /// - notes of a game missing from the list (a lost or corrupt list) bring
    ///   that game back as "Recovered game N"
    ///
    /// Runs on every load, so anything left behind is retried next time.
    pub fn load() -> LoadedGames {
        let mut problems = Vec::new();
        let saved = LocalStorage::get_raw(LIST_KEY);
        let first_run = saved.is_none();
        let mut list: Vec<Game> = saved.map_or_else(Vec::new, |json| {
            serde_json::from_str(&json).unwrap_or_else(|err| {
                log::error!("saved game list is unreadable, rebuilding it: {err}");
                Vec::new()
            })
        });
        let current = LocalStorage::get_raw(CURRENT_KEY).unwrap_or_default();

        let keys = LocalStorage::note_keys().unwrap_or_else(|err| {
            problems.push(format!("Couldn't read your saved notes: {err}"));
            Vec::new()
        });
        let listed = list
            .iter()
            .map(|game| game.id.as_str())
            .collect::<HashSet<_>>();
        let titles = GAME_MODES
            .iter()
            .map(|mode| mode.title)
            .collect::<HashSet<_>>();
        let mut recovery = plan_recovery(keys.iter().map(String::as_str), &listed, &titles);

        for (n, id) in std::mem::take(&mut recovery.orphaned_games)
            .into_iter()
            .enumerate()
        {
            list.push(Game {
                id: id.into(),
                name: format!("Recovered game {}", n + 1).into(),
            });
        }

        if !recovery.has_moves() {
            return LoadedGames {
                games: Self::new(list, current.into()),
                problems,
            };
        }

        let target = (!recovery.old_format_keys.is_empty()).then(|| {
            let name = if first_run && list.is_empty() {
                FIRST_GAME_NAME
            } else {
                RECOVERED_NOTES_NAME
            };
            let game = Game {
                id: new_id(),
                name: name.into(),
            };
            list.push(game.clone());
            game
        });
        let mut games = Self::new(list, current.into());
        // Save the list first, so moved notes always have a game.
        if let Err(err) = games.save() {
            problems.push(format!("Couldn't save your games: {err}"));
        }

        let mut failed = recovery
            .old_prefix_keys
            .iter()
            .filter(|key| {
                let rest = &key[OLD_NOTES_PREFIX.len()..];
                LocalStorage::move_key(key, &format!("{NOTES_PREFIX}{rest}")).is_err()
            })
            .count();
        if let Some(target) = target {
            failed += recovery
                .old_format_keys
                .iter()
                .filter(|key| {
                    let rest = &key[OLD_NOTES_PREFIX.len()..];
                    let to = format!("{NOTES_PREFIX}{}.{rest}", target.id);
                    LocalStorage::move_key(key, &to).is_err()
                })
                .count();
            if first_run {
                games.current = target.id;
            }
        }
        if failed > 0 {
            problems.push(format!(
                "Couldn't move {failed} older notes. They are still saved and will be \
                 retried next time."
            ));
        }
        LoadedGames { games, problems }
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
            GamesAction::Rename { id, name } => {
                let name = name.trim();
                if let Some(game) = games.list.iter_mut().find(|game| game.id == id)
                    && !name.is_empty()
                {
                    game.name = name.to_string().into();
                }
            }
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
    fn rename_keeps_the_id_and_trims() {
        let next = games(&["a", "b"], "a").reduce(GamesAction::Rename {
            id: "b".into(),
            name: "  Tokyo  ".into(),
        });
        assert_eq!(next.list()[1].id, "b");
        assert_eq!(next.list()[1].name, "Tokyo");
    }

    #[test]
    fn rename_ignores_blank_names() {
        let next = games(&["a"], "a").reduce(GamesAction::Rename {
            id: "a".into(),
            name: "   ".into(),
        });
        assert_eq!(next.list()[0].name, "Game a");
    }

    fn plan(keys: &[&str], listed: &[&str]) -> Recovery {
        let titles = ["radar", "photos"].into_iter().collect();
        plan_recovery(
            keys.iter().copied(),
            &listed.iter().copied().collect(),
            &titles,
        )
    }

    #[test]
    fn notes_of_listed_games_need_nothing() {
        assert_eq!(
            plan(&["notes.g1.radar.a", "notes.g1.duration"], &["g1"]),
            Recovery::default()
        );
    }

    #[test]
    fn old_format_notes_are_found_standard_and_expert() {
        let recovery = plan(
            &[
                "gameNotes.radar.a",
                "gameNotes.expert.photos.b",
                "notes.g1.radar.a",
            ],
            &["g1"],
        );
        assert_eq!(
            recovery.old_format_keys,
            ["gameNotes.radar.a", "gameNotes.expert.photos.b"]
        );
        assert!(recovery.orphaned_games.is_empty());
        assert!(recovery.old_prefix_keys.is_empty());
    }

    #[test]
    fn game_notes_under_the_old_prefix_only_change_prefix() {
        let recovery = plan(&["gameNotes.g1.radar.a", "gameNotes.g2.duration"], &["g1"]);
        assert_eq!(
            recovery.old_prefix_keys,
            ["gameNotes.g1.radar.a", "gameNotes.g2.duration"]
        );
        assert_eq!(recovery.orphaned_games, ["g2"]);
        assert!(recovery.old_format_keys.is_empty());
    }

    #[test]
    fn unlisted_games_are_recovered_once_each() {
        let recovery = plan(
            &["notes.g2.radar.a", "notes.g2.duration", "notes.g3.photos.b"],
            &["g1"],
        );
        assert_eq!(recovery.orphaned_games, ["g2", "g3"]);
        assert!(!recovery.has_moves());
    }

    #[test]
    fn mode_shaped_keys_under_the_new_prefix_are_left_alone() {
        assert_eq!(plan(&["notes.radar.a"], &["g1"]), Recovery::default());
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
