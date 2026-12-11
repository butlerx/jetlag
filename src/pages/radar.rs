use crate::{
    components::{Cost, GameInfo, PersistentInput, PersistentInputCustomLabel},
    constants::{self, FieldKind},
    edition::{use_edition, Edition},
    units::use_units,
};
use yew::prelude::*;

#[function_component(Radar)]
pub fn radar_mode() -> Html {
    let units = use_units();
    let (mode, cost) = match use_edition() {
        Edition::Standard => (constants::radar_mode(), Cost::Flat("Draw 2, Pick 1")),
        Edition::Expert => (
            constants::expert_radar_mode(),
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
                { "Are you within " }
                <span class="light">{ "Distance" }</span>
                { " of me?" }
            </div>
            { for mode.categories.iter().map(|cat| html! {
                <div class="category">
                    <div class="category-title">{ cat.title }</div>
                    { for cat.fields.iter().map(|item| {
                        let id = mode.storage_key(item.id);
                        let key = id.clone();
                        if item.kind == FieldKind::CustomLabel {
                            html! { <PersistentInputCustomLabel {key} {id} label="🎯CHOOSE" /> }
                        } else {
                            html! { <PersistentInput {key} {id} label={item.label(units)} /> }
                        }
                    }) }
                </div>
            }) }
        </div>
    }
}
