use crate::{
    components::{Cost, GameInfo, PersistentInput},
    constants,
    edition::{use_edition, Edition},
    units::use_units,
};
use yew::prelude::*;

#[function_component(Thermo)]
pub fn thermo_mode() -> Html {
    let units = use_units();
    let edition = use_edition();
    let (mode, cost, question) = match edition {
        Edition::Standard => (
            constants::thermometer_mode(),
            Cost::Flat("Draw 2, Pick 1"),
            html! {
                <>
                    { "I've just traveled (at least) " }
                    <span class="light">{ "Distance" }</span>
                    { ". Am I hotter or colder?" }
                </>
            },
        ),
        Edition::Expert => (
            constants::expert_thermometer_mode(),
            Cost::YesNo {
                yes: "Draw 2, Pick 1",
                no: "Draw 4, Pick 2",
            },
            html! {
                <>
                    { "After traveling " }
                    <span class="light">{ "Distance" }</span>
                    { " am I closer to you?" }
                </>
            },
        ),
    };

    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo {cost} time={vec!["5 Minutes".into()]} />
            </div>
            <div class="game-question">{ question }</div>
            { for mode.categories.iter().map(|cat| html! {
                <div class="category">
                    <div class="category-title">{ cat.title }</div>
                    { for cat.fields.iter().map(|item| {
                        let id = mode.storage_key(item.id);
                        let key = id.clone();
                        html! { <PersistentInput {key} {id} label={item.label(units)} /> }
                    }) }
                </div>
            }) }
        </div>
    }
}
