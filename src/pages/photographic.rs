use crate::{
    components::{Cost, GameInfo, PersistentCheckbox},
    constants,
    edition::{use_edition, Edition},
    units::use_units,
};
use yew::prelude::*;

#[function_component(Photographic)]
pub fn photos_mode() -> Html {
    let units = use_units();
    let mode = match use_edition() {
        Edition::Standard => constants::photos_mode(),
        Edition::Expert => constants::expert_photos_mode(),
    };
    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo
                    cost={Cost::Flat("Draw 1")}
                    time={vec!["S/M: 10 Min".into(), "L: 20 Min".into()]}
                />
            </div>
            <div class="game-question">
                { "Send a photo of " }
                <span class="heavy">{ "Subject" }</span>
            </div>
            { for mode.categories.iter().map(|cat| html! {
                    <div class="category">
                        <div class="category-title">{ cat.title }{":"}</div>
                            <div class="photo-options">
                                {
                                    for cat.fields.iter().map(|item| {
                                        let id = mode.storage_key(item.id);
                        let key = id.clone();
                                        html! {
                                            <PersistentCheckbox {key} {id}>
                                                {item.label(units)}
                                                <div class="subtext">{item.description(units)}</div>
                                            </PersistentCheckbox>
                                        }
                                    })
                                }
                            </div>
                    </div>
                }) }
        </div>
    }
}
