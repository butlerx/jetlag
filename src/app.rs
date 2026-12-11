use crate::{
    components::{
        ClearButton, ErrorBanner, ErrorReporter, ExportButton, GameBar, Header, Navbar, SettingsBar,
    },
    edition::Edition,
    games::{Games, GamesContext},
    pages::{Matching, Measuring, NotFound, Photographic, Radar, Tentacles, Thermo, Weather},
    settings::{Settings, SettingsContext},
};
use implicit_clone::unsync::IString;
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
        f.write_str(match self {
            Route::Home => "Home",
            Route::Matching => "Matching",
            Route::Measuring => "Measuring",
            Route::Photographic => "Photographic",
            Route::Radar => "Radar",
            Route::Tentacles => "Tentacles",
            Route::Thermo => "Thermo",
            Route::Weather => "Weather",
            Route::NotFound => "Not Found",
        })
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
    let loaded = use_memo((), |()| Games::load());
    let games = {
        let loaded = loaded.clone();
        use_reducer(move || loaded.games.clone())
    };
    let current_edition = settings.edition;
    let error = use_state(|| None::<IString>);
    let reporter = ErrorReporter::new(error.setter());
    let dismiss_error = {
        let error = error.setter();
        Callback::from(move |()| error.set(None))
    };
    {
        // The one place settings are saved, whichever control changed them.
        let reporter = reporter.clone();
        use_effect_with(*settings, move |settings| {
            if let Err(err) = settings.save() {
                reporter.report(format!("Couldn't save your settings: {err}"));
            }
        });
    }
    {
        // Report migration problems once, after the first render.
        let reporter = reporter.clone();
        use_effect_with((), move |()| {
            if !loaded.problems.is_empty() {
                reporter.report(loaded.problems.join(" "));
            }
        });
    }
    {
        let reporter = reporter.clone();
        use_effect_with((*games).clone(), move |games| {
            if let Err(err) = games.save() {
                reporter.report(format!("Couldn't save your games: {err}"));
            }
        });
    }
    html! {
        <ContextProvider<ErrorReporter> context={reporter}>
            <ContextProvider<SettingsContext> context={settings}>
                <ContextProvider<GamesContext> context={games}>
                    <BrowserRouter>
                        <main
                            class={classes!((current_edition == Edition::Expert).then_some("expert"))}
                        >
                            <Header />
                            if let Some(message) = (*error).clone() {
                                <ErrorBanner {message} on_dismiss={dismiss_error} />
                            }
                            <Navbar/>
                            <SettingsBar />
                            <GameBar />
                            <Switch<Route> render={move |routes| switch(&routes, current_edition)} />
                            <div class="buttons">
                                <ClearButton />
                                <ExportButton />
                            </div>
                        </main>
                    </BrowserRouter>
                </ContextProvider<GamesContext>>
            </ContextProvider<SettingsContext>>
        </ContextProvider<ErrorReporter>>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edition_has_tabs_and_no_home_or_404() {
        for edition in [Edition::Standard, Edition::Expert] {
            let tabs = Route::tabs(edition);
            assert!(!tabs.is_empty());
            assert!(!tabs.contains(&Route::Home));
            assert!(!tabs.contains(&Route::NotFound));
        }
    }

    #[test]
    fn expert_has_weather_and_standard_does_not() {
        assert!(Route::tabs(Edition::Expert).contains(&Route::Weather));
        assert!(!Route::tabs(Edition::Standard).contains(&Route::Weather));
    }
}
