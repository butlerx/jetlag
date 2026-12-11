use crate::{
    components::{Cost, GameInfo, PersistentInput},
    constants,
};
use yew::prelude::*;

#[function_component(Measuring)]
pub fn measuring_mode() -> Html {
    let mode = constants::measuring_mode();
    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo cost={Cost::Flat("Draw 3, Pick 1")} time={vec!["5 Minutes".into()]} />
            </div>
            <div class="game-question">
                { "Compared to me, are you closer to or further from _______?" }
            </div>
            { for mode.categories.iter().map(|cat| html! {
                    <div class="category">
                        <div class="category-title">{ cat.title }{":"}</div>
                        { for cat.fields.iter().map(|item| html! {
                            <PersistentInput id={mode.storage_key(item.id)} label={item.label} />
                        }) }
                    </div>
                }) }
        </div>
    }
}
