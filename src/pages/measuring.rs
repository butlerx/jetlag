use crate::{
    components::{Cost, QuestionPage},
    constants,
};
use yew::prelude::*;

#[function_component(Measuring)]
pub fn measuring_mode() -> Html {
    html! {
        <QuestionPage
            mode={constants::measuring_mode()}
            cost={Cost::Flat("Draw 3, Pick 1")}
            category_colon=true
        >
            { "Compared to me, are you closer to or further from _______?" }
        </QuestionPage>
    }
}
