use crate::{
    components::{use_error_reporter, ErrorReporter},
    edition::Edition,
    settings::{Settings, SettingsContext},
    storage::StorageError,
    units::Units,
};
use std::fmt::Display;
use yew::prelude::*;

/// A segmented button group for one setting.
fn toggle<T>(
    settings: &SettingsContext,
    errors: &ErrorReporter,
    aria_label: &'static str,
    options: [T; 2],
    current: T,
    apply: fn(Settings, T) -> Settings,
    save: fn(T) -> Result<(), StorageError>,
) -> Html
where
    T: Copy + PartialEq + Display + 'static,
{
    let buttons = options.into_iter().map(|option| {
        let settings = settings.clone();
        let errors = errors.clone();
        let active = current == option;
        let onclick = Callback::from(move |_: MouseEvent| {
            if let Err(err) = save(option) {
                errors.report(format!(
                    "Couldn't save the {} setting: {err}",
                    aria_label.to_lowercase()
                ));
            }
            settings.set(apply(*settings, option));
        });
        html! {
            <button
                type="button"
                class={classes!("units-option", active.then_some("active"))}
                aria-pressed={active.to_string()}
                {onclick}
            >
                { option.to_string() }
            </button>
        }
    });
    html! { <div class="units-toggle" role="group" aria-label={aria_label}>{ for buttons }</div> }
}

#[function_component(SettingsBar)]
pub fn settings_bar() -> Html {
    let settings = use_context::<SettingsContext>().expect("SettingsContext not provided");
    let errors = use_error_reporter();
    html! {
        <div class="settings-row">
            { toggle(
                &settings,
                &errors,
                "Game edition",
                [Edition::Standard, Edition::Expert],
                settings.edition,
                |s, edition| Settings { edition, ..s },
                Edition::save,
            ) }
            { toggle(
                &settings,
                &errors,
                "Distance units",
                [Units::Imperial, Units::Metric],
                settings.units,
                |s, units| Settings { units, ..s },
                Units::save,
            ) }
        </div>
    }
}
