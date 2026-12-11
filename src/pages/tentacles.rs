use crate::{
    components::{Cost, QuestionPage},
    constants,
};
use yew::prelude::*;

#[function_component(Tentacles)]
pub fn tentacles_mode() -> Html {
    html! {
        <QuestionPage mode={constants::tentacles_mode()} cost={Cost::Flat("Draw 4, Pick 2")}>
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
        </QuestionPage>
    }
}
