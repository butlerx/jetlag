use crate::{
    components::{Cost, QuestionPage},
    constants,
};
use yew::prelude::*;

#[function_component(Weather)]
pub fn weather_mode() -> Html {
    html! {
        <QuestionPage mode={constants::expert_weather_mode()} cost={Cost::Flat("Draw 2, Pick 1")}>
            { "Is your " }
            <span class="light">{ "Condition" }</span>
            { " higher or lower than my " }
            <span class="light">{ "Condition" }</span>
            { "?" }
            <div class="sub-note">{ "If equal, you may choose either response." }</div>
        </QuestionPage>
    }
}
