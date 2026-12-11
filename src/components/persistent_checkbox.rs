use crate::{components::use_error_reporter, storage::LocalStorage};
use implicit_clone::unsync::IString;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct PersistentCheckboxProps {
    pub id: IString,
    #[prop_or_default]
    pub children: Children,
}

#[function_component(PersistentCheckbox)]
pub fn persistent_checkbox(props: &PersistentCheckboxProps) -> Html {
    let errors = use_error_reporter();
    // Read storage once, on first render.
    let checked = use_state(|| LocalStorage::get(&props.id).is_some_and(|val| val == "true"));

    let onclick = {
        let checked = checked.clone();
        let storage_key = props.id.clone();
        let errors = errors.clone();
        Callback::from(move |_: MouseEvent| {
            let new_value = !*checked;
            if let Err(err) = LocalStorage::set(&storage_key, &new_value.to_string()) {
                errors.report(format!("Couldn't save your notes: {err}"));
            }
            checked.set(new_value);
        })
    };

    let container_classes = classes!("toggle", checked.then_some("checked"));

    html! {
        <button class={container_classes} {onclick} aria-pressed={(*checked).to_string()}>
            { for props.children.iter() }
        </button>
    }
}
