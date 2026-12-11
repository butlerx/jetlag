use crate::{components::use_error_reporter, storage::LocalStorage};
use wasm_bindgen::JsValue;
use web_sys::{HtmlDialogElement, window};
use yew::prelude::*;

/// "Clear Game" button and its confirmation. A native `<dialog>` gives the
/// modal focus trapping, Escape to close and an accessible role for free.
#[function_component(ClearButton)]
pub fn clear_game() -> Html {
    let dialog = use_node_ref();
    let errors = use_error_reporter();

    let open_modal = {
        let dialog = dialog.clone();
        let errors = errors.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(dialog) = dialog.cast::<HtmlDialogElement>() else {
                return;
            };
            if let Err(err) = dialog.show_modal() {
                errors.report(format!("Couldn't open the confirmation: {err:?}"));
            }
        })
    };

    let confirm_clear = Callback::from(move |_: MouseEvent| {
        if let Err(err) = LocalStorage::clear() {
            errors.report(format!("Couldn't clear the game: {err}"));
            return;
        }
        if let Err(err) = window()
            .ok_or_else(|| JsValue::from_str("no global `window` exists"))
            .and_then(|w| w.location().reload())
        {
            errors.report(format!("Game cleared, but the page didn't reload: {err:?}"));
        }
    });

    html! {
        <>
            <button type="button" class="clear-button" onclick={open_modal}>
                { "Clear Game" }
            </button>
            <dialog ref={dialog} class="confirmation-content" aria-labelledby="clear-game-title">
                // Either button submits the form, which closes the dialog.
                <form method="dialog">
                    <h3 id="clear-game-title">{ "Delete Game" }</h3>
                    <p>
                        { "Are you sure you want to delete this game? This action cannot be undone." }
                    </p>
                    <div class="confirmation-buttons">
                        <button class="cancel" value="cancel">{ "Cancel" }</button>
                        <button class="danger" value="clear" onclick={confirm_clear}>
                            { "Clear Game" }
                        </button>
                    </div>
                </form>
            </dialog>
        </>
    }
}
