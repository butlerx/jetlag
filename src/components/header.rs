use crate::{
    app::Route,
    edition::{Edition, use_edition},
};
use yew::prelude::*;
use yew_router::prelude::*;

#[function_component(Header)]
pub fn header() -> Html {
    let edition = use_edition();
    html! {
        <header class="header">
            <Link<Route> classes="logo-container" to={Route::Home}>
                <div class="main-logo">
                    <span class="logo-text">{ "jet" }</span>
                    <div class="logo-icon">
                        <img src="./static/icon-128x128.png" alt="Jet Lag Icon" class="icon" />
                    </div>
                    <span class="logo-text">{ "lag" }</span>
                </div>
                <div class="maps-label">{ "The Game - Hide + Seek" }</div>
            </Link<Route>>
            <h1 class="subtitle">
                { "Investigation Book" }
                if edition == Edition::Expert {
                    <span class="expert-badge">{ "Expert Mode" }</span>
                }
            </h1>
        </header>
    }
}
