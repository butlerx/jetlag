use implicit_clone::unsync::IString;
use yew::prelude::*;

/// What a question costs the hider. Expert questions cost more when the
/// answer is "no".
#[derive(Clone, PartialEq)]
pub enum Cost {
    Flat(&'static str),
    YesNo { yes: &'static str, no: &'static str },
}

#[derive(Properties, PartialEq)]
pub struct GameInfoProps {
    pub cost: Cost,
    pub time: Vec<IString>,
}

#[function_component(GameInfo)]
pub fn game_info(props: &GameInfoProps) -> Html {
    let cost = match props.cost {
        Cost::Flat(cost) => html! {
            <>
                { "Cost: " }
                <span>{ cost }</span>
            </>
        },
        Cost::YesNo { yes, no } => html! {
            <>
                { "Cost for Yes: " }
                <span>{ yes }</span>
                { " Cost for No: " }
                <span>{ no }</span>
            </>
        },
    };
    html! {
        <div class="game-info">
            { cost }
            { " Time: " }
            { for props.time.iter().map(|t| html! { <span>{ t }</span> }) }
        </div>
    }
}
