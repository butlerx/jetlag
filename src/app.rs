use crate::{
    components::{ClearButton, ExportButton, Header, Navbar, SettingsBar},
    edition::Edition,
    pages::{Matching, Measuring, NotFound, Photographic, Radar, Tentacles, Thermo, Weather},
    settings::{Settings, SettingsContext},
};
use yew::prelude::*;
use yew_router::prelude::*;

#[derive(Clone, Routable, PartialEq)]
pub enum Route {
    #[at("/")]
    Home,
    #[at("/matching")]
    Matching,
    #[at("/measuring")]
    Measuring,
    #[at("/photographic")]
    Photographic,
    #[at("/radar")]
    Radar,
    #[at("/tentacles")]
    Tentacles,
    #[at("/thermo")]
    Thermo,
    #[at("/weather")]
    Weather,
    #[not_found]
    #[at("/404")]
    NotFound,
}

impl std::fmt::Display for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let route = match self {
            Route::Matching => "Matching".to_string(),
            Route::Measuring => "Measuring".to_string(),
            Route::Photographic => "Photographic".to_string(),
            Route::Radar => "Radar".to_string(),
            Route::Tentacles => "Tentacles".to_string(),
            Route::Thermo => "Thermo".to_string(),
            Route::Weather => "Weather".to_string(),
            _ => "Not Found".to_string(),
        };
        write!(f, "{route}")
    }
}

impl Route {
    /// Question pages in the order each edition's book lists them.
    pub fn tabs(edition: Edition) -> &'static [Route] {
        match edition {
            Edition::Standard => &[
                Route::Matching,
                Route::Measuring,
                Route::Thermo,
                Route::Radar,
                Route::Tentacles,
                Route::Photographic,
            ],
            Edition::Expert => &[
                Route::Photographic,
                Route::Weather,
                Route::Thermo,
                Route::Matching,
                Route::Radar,
            ],
        }
    }
}

fn switch(routes: &Route, edition: Edition) -> Html {
    let is_question_page = !matches!(routes, Route::Home | Route::NotFound);
    if is_question_page && !Route::tabs(edition).contains(routes) {
        return html! { <Redirect<Route> to={Route::Home} /> };
    }
    match routes {
        Route::Home => html! { <Redirect<Route> to={Route::tabs(edition)[0].clone()} /> },
        Route::Matching => html! { <Matching /> },
        Route::Measuring => html! { <Measuring /> },
        Route::Photographic => html! { <Photographic /> },
        Route::Radar => html! { <Radar /> },
        Route::Tentacles => html! { <Tentacles /> },
        Route::Thermo => html! { <Thermo /> },
        Route::Weather => html! { <Weather /> },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[function_component(App)]
pub fn app() -> Html {
    let settings = use_state(Settings::load);
    let current_edition = settings.edition;
    html! {
        <ContextProvider<SettingsContext> context={settings}>
            <BrowserRouter>
                <main class={classes!((current_edition == Edition::Expert).then_some("expert"))}>
                    <Header />
                    <Navbar />
                    <SettingsBar />
                    <Switch<Route> render={move |routes| switch(&routes, current_edition)} />
                    <div class="buttons">
                        <ClearButton />
                        <ExportButton />
                    </div>
                </main>
            </BrowserRouter>
        </ContextProvider<SettingsContext>>
    }
}
