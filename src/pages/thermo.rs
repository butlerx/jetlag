use crate::{
    components::{Cost, QuestionPage},
    constants,
    edition::{Edition, use_edition},
};
use yew::prelude::*;

#[function_component(Thermo)]
pub fn thermo_mode() -> Html {
    match use_edition() {
        Edition::Standard => html! {
            <QuestionPage mode={constants::thermometer_mode()} cost={Cost::Flat("Draw 2, Pick 1")}>
                { "I've just traveled (at least) " }
                <span class="light">{ "Distance" }</span>
                { ". Am I hotter or colder?" }
            </QuestionPage>
        },
        Edition::Expert => html! {
            <QuestionPage
                mode={constants::expert_thermometer_mode()}
                cost={Cost::YesNo { yes: "Draw 2, Pick 1", no: "Draw 4, Pick 2" }}
            >
                { "After traveling " }
                <span class="light">{ "Distance" }</span>
                { " am I closer to you?" }
            </QuestionPage>
        },
    }
}
