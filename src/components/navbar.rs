use crate::{Route, edition::use_edition};
use yew::prelude::*;
use yew_router::prelude::*;

fn render_tab_options(tabs: &[Route], active_route: &Route, class: &'static str) -> Html {
    tabs.iter()
        .map(|route| {
            let tab_class = classes!(class, (route == active_route).then_some("active"));
            html! {
                <Link<Route> classes={tab_class} to={route.clone()}>
                    { route.to_string() }
                </Link<Route>>
            }
        })
        .collect::<Html>()
}

#[function_component(Navbar)]
pub fn navbar() -> Html {
    let tabs = Route::tabs(use_edition());
    // `use_route` strips the `/jetlag` base path; `Route::recognize` on the raw
    // location path does not, so no tab would ever match.
    let active_route = use_route::<Route>()
        .filter(|route| tabs.contains(route))
        .unwrap_or_else(|| tabs[0].clone());

    let mobile_menu_open = use_state(|| false);
    {
        // Close the mobile menu once a tab has been picked.
        let mobile_menu_open = mobile_menu_open.clone();
        use_effect_with(active_route.clone(), move |_| mobile_menu_open.set(false));
    }
    let toggle_mobile_menu = {
        let mobile_menu_open = mobile_menu_open.clone();
        Callback::from(move |_: MouseEvent| mobile_menu_open.set(!*mobile_menu_open))
    };

    html! {
        <div class="tabs-container">
            <div class="mobile-selector">
                <button
                    type="button"
                    class="active-tab"
                    aria-expanded={mobile_menu_open.to_string()}
                    onclick={toggle_mobile_menu}
                >
                    { format!("{active_route} ▼") }
                </button>
                if *mobile_menu_open {
                    <div class="mobile-menu">
                        { render_tab_options(tabs, &active_route, "tab-option") }
                    </div>
                }
            </div>
            <div class="tabs">{ render_tab_options(tabs, &active_route, "tab") }</div>
        </div>
    }
}
