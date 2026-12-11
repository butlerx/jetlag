use crate::{
    components::{Cost, QuestionPage},
    constants,
    edition::{Edition, use_edition},
};
use yew::prelude::*;

#[function_component(Radar)]
pub fn radar_mode() -> Html {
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
        <QuestionPage {mode} {cost}>
            { "Are you within " }
            <span class="light">{ "Distance" }</span>
            { " of me?" }
        </QuestionPage>
    }
}
