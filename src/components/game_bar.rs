use crate::{
    components::{PersistentInput, export_game::duration_key, use_error_reporter},
    games::{Game, GamesAction, GamesContext, new_id},
    storage::LocalStorage,
};
use implicit_clone::unsync::IString;
use web_sys::{HtmlDialogElement, HtmlInputElement};
use yew::prelude::*;

/// The open game, its duration, and a dialog to switch, create or delete
/// games.
#[function_component(GameBar)]
pub fn game_bar() -> Html {
    let games = use_context::<GamesContext>().expect("GamesContext not provided");
    let errors = use_error_reporter();
    let dialog = use_node_ref();
    let new_name = use_node_ref();
    // Deleting takes two clicks: the first arms the button, the second deletes.
    let pending_delete = use_state(|| None::<IString>);
    // The game whose name is being edited, if any.
    let renaming = use_state(|| None::<IString>);
    let rename_input = use_node_ref();
    {
        // Focus and select the name when a rename starts. `autofocus` only
        // works when the dialog first opens.
        let rename_input = rename_input.clone();
        use_effect_with((*renaming).clone(), move |renaming| {
            if renaming.is_some()
                && let Some(input) = rename_input.cast::<HtmlInputElement>()
            {
                if let Err(err) = input.focus() {
                    log::warn!("failed to focus the rename input: {err:?}");
                }
                input.select();
            }
        });
    }

    let close = {
        let dialog = dialog.clone();
        move || {
            if let Some(dialog) = dialog.cast::<HtmlDialogElement>() {
                dialog.close();
            }
        }
    };

    let open = {
        let dialog = dialog.clone();
        let errors = errors.clone();
        let pending_delete = pending_delete.clone();
        let renaming = renaming.clone();
        Callback::from(move |_: MouseEvent| {
            pending_delete.set(None);
            renaming.set(None);
            let Some(dialog) = dialog.cast::<HtmlDialogElement>() else {
                return;
            };
            if let Err(err) = dialog.show_modal() {
                errors.report(format!("Couldn't open the game list: {err:?}"));
            }
        })
    };

    let create = {
        let games = games.clone();
        let new_name = new_name.clone();
        let close = close.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            let Some(input) = new_name.cast::<HtmlInputElement>() else {
                return;
            };
            let name = input.value().trim().to_string();
            if name.is_empty() {
                return;
            }
            games.dispatch(GamesAction::Create {
                id: new_id(),
                name: name.into(),
            });
            input.set_value("");
            close();
        })
    };

    let current = games.current().clone();
    let can_delete = games.list().len() > 1;
    let rows = games.list().iter().map(|game| {
        let is_current = game.id == current.id;
        let select = {
            let games = games.clone();
            let id = game.id.clone();
            let close = close.clone();
            Callback::from(move |_: MouseEvent| {
                games.dispatch(GamesAction::Select(id.clone()));
                close();
            })
        };
        let armed = pending_delete.as_ref() == Some(&game.id);
        let delete = {
            let games = games.clone();
            let errors = errors.clone();
            let pending_delete = pending_delete.clone();
            let id = game.id.clone();
            Callback::from(move |_: MouseEvent| {
                if !armed {
                    pending_delete.set(Some(id.clone()));
                    return;
                }
                pending_delete.set(None);
                if let Err(err) = LocalStorage::clear_game(&id) {
                    errors.report(format!("Couldn't delete the game: {err}"));
                    return;
                }
                games.dispatch(GamesAction::Delete(id.clone()));
            })
        };
        if renaming.as_ref() == Some(&game.id) {
            return rename_row(game, &games, &renaming, &rename_input);
        }
        let start_rename = {
            let renaming = renaming.clone();
            let pending_delete = pending_delete.clone();
            let id = game.id.clone();
            Callback::from(move |_: MouseEvent| {
                pending_delete.set(None);
                renaming.set(Some(id.clone()));
            })
        };
        html! {
            <li
                key={game.id.as_str()}
                class={classes!("game-row", is_current.then_some("current"))}
            >
                <button
                    type="button"
                    class="game-select"
                    aria-current={is_current.then_some("true")}
                    onclick={select}
                >
                    { &game.name }
                </button>
                <button
                    type="button"
                    class="game-rename"
                    aria-label={format!("Rename {}", game.name)}
                    onclick={start_rename}
                >
                    { "Rename" }
                </button>
                if can_delete {
                    <button
                        type="button"
                        class={classes!("game-delete", armed.then_some("armed"))}
                        aria-label={format!("Delete {}", game.name)}
                        onclick={delete}
                    >
                        { if armed { "Confirm delete" } else { "Delete" } }
                    </button>
                }
            </li>
        }
    });

    let duration_id = IString::from(duration_key(&current.id));
    html! {
        <div class="game-bar">
            <button type="button" class="game-picker-button" aria-haspopup="dialog" onclick={open}>
                { "Game: " }
                <strong>{ &current.name }</strong>
                { " ▼" }
            </button>
            <div class="game-duration">
                <PersistentInput
                    key={duration_id.as_str()}
                    id={duration_id.clone()}
                    label="Duration"
                    placeholder="e.g. 3h 20m"
                />
            </div>
            <dialog
                ref={dialog}
                class="confirmation-content game-picker"
                aria-labelledby="game-picker-title"
            >
                <h3 id="game-picker-title">{ "Games" }</h3>
                <ul class="game-list">{ for rows }</ul>
                <form class="new-game-form" onsubmit={create}>
                    <input
                        ref={new_name}
                        type="text"
                        placeholder="New game name"
                        aria-label="New game name"
                        required=true
                    />
                    <button type="submit">{ "New Game" }</button>
                </form>
                <form method="dialog" class="confirmation-buttons">
                    <button class="cancel">{ "Close" }</button>
                </form>
            </dialog>
        </div>
    }
}

/// A game's row while its name is being edited. Enter saves, Cancel or a
/// blank name keeps the old one.
fn rename_row(
    game: &Game,
    games: &GamesContext,
    renaming: &UseStateHandle<Option<IString>>,
    input: &NodeRef,
) -> Html {
    let save = {
        let games = games.clone();
        let renaming = renaming.clone();
        let input = input.clone();
        let id = game.id.clone();
        Callback::from(move |event: SubmitEvent| {
            event.prevent_default();
            if let Some(input) = input.cast::<HtmlInputElement>() {
                games.dispatch(GamesAction::Rename {
                    id: id.clone(),
                    name: input.value().into(),
                });
            }
            renaming.set(None);
        })
    };
    let cancel = {
        let renaming = renaming.clone();
        Callback::from(move |_: MouseEvent| renaming.set(None))
    };
    html! {
        <li key={game.id.as_str()} class="game-row">
            <form class="rename-form" onsubmit={save}>
                <input
                    ref={input.clone()}
                    type="text"
                    value={game.name.clone()}
                    aria-label={format!("New name for {}", game.name)}
                    required=true
                />
                <button type="submit">{ "Save" }</button>
                <button type="button" class="cancel" onclick={cancel}>{ "Cancel" }</button>
            </form>
        </li>
    }
}
