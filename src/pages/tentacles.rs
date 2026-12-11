use crate::{
    components::{Cost, GameInfo, PersistentInput},
    constants,
    units::use_units,
};
use yew::prelude::*;

#[function_component(Tentacles)]
pub fn tentacles_mode() -> Html {
    let units = use_units();
    let mode = constants::tentacles_mode();

    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo cost={Cost::Flat("Draw 4, Pick 2")} time={vec!["5 Minutes".into()]} />
            </div>
            <div class="game-question">
                { "Of all the " }
                <span class="light">{ "Places" }</span>
                { " within " }
                <span class="heavy">{ "Distance" }</span>
                { " of me, which are you closest to?" }
                <div class="sub-note">
                    { "(You must also be within " }
                    <span class="heavy">{ "Distance" }</span>
                    { ")" }
                </div>
            </div>
            { for mode.categories.iter().map(|cat| html! {
                <div class="category">
                    <div class="category-title">
                        { cat.title }{ ": " }
                        <span>{ cat.distance(units).unwrap_or_default() }</span>
                    </div>
                    { for cat.fields.iter().map(|item| html! {
                        <PersistentInput id={mode.storage_key(item.id)} label={ item.label(units) } />
                    }) }
                </div>
            }) }
        </div>
    }
}
