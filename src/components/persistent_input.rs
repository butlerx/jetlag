use crate::{components::use_error_reporter, storage::LocalStorage};
use implicit_clone::unsync::IString;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PersistentInputProps {
    pub id: IString,
    pub label: IString,
    #[prop_or("Notes".into())]
    pub placeholder: IString,
}

#[function_component(PersistentInput)]
pub fn persistent_input(props: &PersistentInputProps) -> Html {
    let PersistentInputProps {
        id,
        label,
        placeholder,
    } = props;

    let errors = use_error_reporter();
    // Read storage once, on first render. A different `id` needs a new
    // `key` so the component remounts.
    let value = use_state(|| LocalStorage::get(id).unwrap_or_default());

    let oninput = {
        let value = value.clone();
        let storage_key = id.clone();
        let errors = errors.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            let new_value: IString = input.value().into();
            if let Err(err) = LocalStorage::set(&storage_key, &new_value) {
                errors.report(format!("Couldn't save your notes: {err}"));
            }
            value.set(new_value);
        })
    };

    html! {
        <div class="item-row">
            <label for={id.clone()}>{ label }</label>
            <input
                id={id.clone()}
                type="text"
                placeholder={placeholder.clone()}
                value={(*value).clone()}
                {oninput}
            />
        </div>
    }
}
