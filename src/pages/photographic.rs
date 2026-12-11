use crate::{
    components::{Cost, QuestionPage},
    constants,
    edition::{Edition, use_edition},
};
use yew::prelude::*;

/// Small and medium games get 10 minutes, large games 20.
const TIME: &[&str] = &["S/M: 10 Min", "L: 20 Min"];

#[function_component(Photographic)]
pub fn photos_mode() -> Html {
    let mode = match use_edition() {
        Edition::Standard => constants::photos_mode(),
        Edition::Expert => constants::expert_photos_mode(),
    };
    html! {
        <QuestionPage {mode} cost={Cost::Flat("Draw 1")} time={TIME} category_colon=true>
            { "Send a photo of " }
            <span class="heavy">{ "Subject" }</span>
        </QuestionPage>
    }
}
