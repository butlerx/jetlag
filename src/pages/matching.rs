use crate::{
    components::{Cost, GameInfo, PersistentInput},
    constants,
    edition::{use_edition, Edition},
};
use yew::prelude::*;

#[function_component(Matching)]
pub fn matching_mode() -> Html {
    let edition = use_edition();
    let (mode, cost) = match edition {
        Edition::Standard => (constants::matching_mode(), Cost::Flat("Draw 3, Pick 1")),
        Edition::Expert => (
            constants::expert_matching_mode(),
            Cost::YesNo {
                yes: "Draw 2, Pick 1",
                no: "Draw 4, Pick 2",
            },
        ),
    };
    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo {cost} time={vec!["5 Minutes".into()]} />
            </div>
            <div class="game-question">
                { "Is your nearest ______ the same as my nearest ______?" }
            </div>
            { for mode.categories.iter().map(|cat| html! {
                    <div class="category">
                        <div class="category-title">{ cat.title }{":"}</div>
                        { for cat.fields.iter().map(|item| {
                            let id = mode.storage_key(item.id);
                        let key = id.clone();
                            html! { <PersistentInput {key} {id} label={item.label} /> }
                        }) }
                    </div>
                }) }
        </div>
    }
}
