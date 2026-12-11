use crate::{
    components::{Cost, GameInfo, PersistentInput},
    constants,
};
use yew::prelude::*;

#[function_component(Weather)]
pub fn weather_mode() -> Html {
    let mode = constants::expert_weather_mode();
    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo cost={Cost::Flat("Draw 2, Pick 1")} time={vec!["5 Minutes".into()]} />
            </div>
            <div class="game-question">
                { "Is your " }
                <span class="light">{ "Condition" }</span>
                { " higher or lower than my " }
                <span class="light">{ "Condition" }</span>
                { "?" }
                <div class="sub-note">{ "If equal, you may choose either response." }</div>
            </div>
            { for mode.categories.iter().map(|cat| html! {
                <div class="category">
                    <div class="category-title">{ cat.title }</div>
                    { for cat.fields.iter().map(|item| html! {
                        <PersistentInput id={mode.storage_key(item.id)} label={item.label} />
                    }) }
                </div>
            }) }
        </div>
    }
}
