use crate::{
    components::{Cost, QuestionPage},
    constants,
    edition::{use_edition, Edition},
};
use yew::prelude::*;

#[function_component(Matching)]
pub fn matching_mode() -> Html {
    let (mode, cost) = match use_edition() {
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
        <QuestionPage {mode} {cost} category_colon=true>
            { "Is your nearest ______ the same as my nearest ______?" }
        </QuestionPage>
    }
}
