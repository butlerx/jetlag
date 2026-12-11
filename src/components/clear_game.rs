use crate::{components::use_error_reporter, storage::LocalStorage};
use wasm_bindgen::JsValue;
use web_sys::window;
use yew::prelude::*;

#[function_component(ClearButton)]
pub fn clear_game() -> Html {
    let show_modal = use_state(|| false);
    let errors = use_error_reporter();

    let open_modal = {
        let show_modal = show_modal.clone();
        Callback::from(move |_| show_modal.set(true))
    };

    let confirm_clear = {
        let show_modal = show_modal.clone();
        Callback::from(move |_| {
            if let Err(err) = LocalStorage::clear() {
                errors.report(format!("Couldn't clear the game: {err}"));
            }
            if let Err(err) = window()
                .ok_or_else(|| JsValue::from_str("no global `window` exists"))
                .and_then(|w| w.location().reload())
            {
                errors.report(format!("Game cleared, but the page didn't reload: {err:?}"));
            }
            show_modal.set(false);
        })
    };

    let cancel_clear = {
        let show_modal = show_modal.clone();
        Callback::from(move |_| show_modal.set(false))
    };

    html! {
        <>
            <button class="clear-button" onclick={open_modal}>{ "Clear Game" }</button>
            if *show_modal {
                <div class="confirmation-dialog">
                    <div class="confirmation-content">
                        <h3>{ "Delete Game" }</h3>
                        <p>
                            { "Are you sure you want to delete this game? This action cannot be undone." }
                        </p>
                        <div class="confirmation-buttons">
                            <button type="button" onclick={cancel_clear}>{ "Cancel" }</button>
                            <button type="submit" onclick={confirm_clear}>{ "Clear Game" }</button>
                        </div>
                    </div>
                </div>
            }
        </>
    }
}
