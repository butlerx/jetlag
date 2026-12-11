use crate::{components::use_error_reporter, storage::LocalStorage};
use implicit_clone::unsync::IString;
use web_sys::HtmlInputElement;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PersistentInputCustomLabelProps {
    pub id: IString,
    #[prop_or("Label".into())]
    pub label: IString,
    #[prop_or("Notes".into())]
    pub placeholder: IString,
}

#[function_component(PersistentInputCustomLabel)]
pub fn persistent_input_custom_label(props: &PersistentInputCustomLabelProps) -> Html {
    let PersistentInputCustomLabelProps {
        id,
        label,
        placeholder,
    } = props;

    let errors = use_error_reporter();
    // Read storage once, on first render. A different `id` needs a new
    // `key` so the component remounts.
    let value = use_state(|| LocalStorage::get(id).unwrap_or_default());

    let on_value_input = {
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

    let label_storage_key = format!("{id}.label");
    let label_value = use_state(|| LocalStorage::get(&label_storage_key).unwrap_or_default());
    let on_label_input = {
        let label_value = label_value.clone();
        let label_storage_key = label_storage_key.clone();
        let errors = errors.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            let new_value: IString = input.value().into();
            if let Err(err) = LocalStorage::set(&label_storage_key, &new_value) {
                errors.report(format!("Couldn't save your notes: {err}"));
            }
            label_value.set(new_value);
        })
    };

    html! {
        <div class="item-row">
            <input
                class="label-input"
                id={label_storage_key.clone()}
                type="text"
                placeholder={label.clone()}
                value={(*label_value).clone()}
                oninput={on_label_input}
            />
            <input
                class="value-input"
                id={id.clone()}
                type="text"
                placeholder={placeholder.clone()}
                value={(*value).clone()}
                oninput={on_value_input}
            />
        </div>
    }
}
