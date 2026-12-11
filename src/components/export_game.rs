use crate::{
    components::use_error_reporter,
    constants::{Field, FieldKind, GameMode, game_modes},
    edition::{Edition, use_edition},
    games::{Game, use_current_game},
    storage::LocalStorage,
    units::{Units, use_units},
};
use std::time::Duration;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Blob, HtmlAnchorElement, Url, window};
use yew::{
    platform::{spawn_local, time::sleep},
    prelude::*,
};

#[function_component(ExportButton)]
pub fn export_game() -> Html {
    let edition = use_edition();
    let units = use_units();
    let errors = use_error_reporter();
    let game = use_current_game();
    let onclick = Callback::from(move |_| {
        let markdown = game_markdown(&game, edition, units);
        if let Err(err) = download_markdown(&markdown, &export_filename(&game.name)) {
            errors.report(format!("Couldn't export the game: {err:?}"));
        }
    });

    html! { <button class="export-button" {onclick}>{ "Export Data" }</button> }
}

/// The whole game as Markdown: name and duration, then one section per page.
fn game_markdown(game: &Game, edition: Edition, units: Units) -> String {
    let duration = LocalStorage::get(duration_key(&game.id));
    let duration = duration
        .as_deref()
        .filter(|d| !d.is_empty())
        .unwrap_or("Not set");
    let pages = game_modes(edition)
        .filter_map(|page| process_page(page, &game.id, units))
        .collect::<Vec<_>>()
        .join("\n\n");
    format!("# {}\n\n**Duration:** {duration}\n\n{pages}", game.name)
}

/// Storage key, under the game's notes, for how long the game ran.
pub fn duration_key(game_id: &str) -> String {
    format!("{game_id}.duration")
}

/// `jetlag-<name>.md`, keeping only ASCII letters and digits from the name.
fn export_filename(name: &str) -> String {
    let slug = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(str::to_ascii_lowercase)
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "jetlag-game.md".to_string()
    } else {
        format!("jetlag-{slug}.md")
    }
}

fn titleize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
    }
}

fn process_page(page: &GameMode, game_id: &str, units: Units) -> Option<String> {
    if page.is_checklist() {
        return Some(process_checklist_page(page, game_id, units));
    }

    let page_content = page
        .categories
        .iter()
        .filter_map(|cat| {
            let fields = cat
                .fields
                .iter()
                .filter_map(|field| process_field(field, page, game_id, units))
                .collect::<Vec<_>>()
                .join("\n\n");
            if fields.is_empty() {
                None
            } else {
                Some(format!("### {}\n\n{}", titleize(cat.title), fields))
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    if page_content.is_empty() {
        None
    } else {
        Some(format!("## {}\n\n{}", titleize(page.title), page_content))
    }
}

fn process_checklist_page(page: &GameMode, game_id: &str, units: Units) -> String {
    let list = page
        .categories
        .iter()
        .map(|cat| {
            let fields = cat
                .fields
                .iter()
                .map(|field| {
                    let key = page.storage_key(game_id, field.id);
                    let value = LocalStorage::get(&key);
                    let done = if value.as_deref() == Some("true") {
                        "x"
                    } else {
                        " "
                    };
                    format!("- [{done}] {}", field.label(units))
                })
                .collect::<Vec<_>>()
                .join("\n");
            format!("### {}\n\n{}", cat.title, fields)
        })
        .collect::<Vec<_>>()
        .join("\n\n");

    format!("## {}\n\n{}", titleize(page.title), list)
}

fn process_field(field: &Field, page: &GameMode, game_id: &str, units: Units) -> Option<String> {
    let label = field.label(units);
    let key = page.storage_key(game_id, field.id);
    let value = LocalStorage::get(&key)?;
    if field.kind == FieldKind::CustomLabel {
        let custom_label = LocalStorage::get(format!("{key}.label")).unwrap_or_default();
        Some(format!("#### {label}: {custom_label}\n\n{value}"))
    } else {
        Some(format!("#### {label}\n\n{value}"))
    }
}

fn download_markdown(content: &str, filename: &str) -> Result<(), JsValue> {
    let window = window().ok_or("no global `window` exists")?;
    let document = window.document().ok_or("no document on window")?;
    let body = document.body().ok_or("document has no body")?;

    let array = js_sys::Array::new();
    array.push(&JsValue::from_str(content));

    let props = web_sys::BlobPropertyBag::new();
    props.set_type("text/markdown");
    let blob = Blob::new_with_str_sequence_and_options(&array, &props)?;

    let url = Url::create_object_url_with_blob(&blob)?;
    let a = document
        .create_element("a")?
        .dyn_into::<HtmlAnchorElement>()?;
    a.set_href(&url);
    a.set_download(filename);
    body.append_child(&a)?;
    a.click();
    body.remove_child(&a)?;
    // Revoking straight after click() can cancel the download in some
    // browsers, so give the download a moment to start.
    spawn_local(async move {
        sleep(Duration::from_secs(1)).await;
        if let Err(err) = Url::revoke_object_url(&url) {
            log::warn!("failed to revoke export URL: {err:?}");
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{export_filename, titleize};

    #[test]
    fn export_filename_keeps_ascii_letters_and_digits() {
        assert_eq!(export_filename("Paris Trip #2"), "jetlag-paris-trip-2.md");
        assert_eq!(export_filename("🗼🥐"), "jetlag-game.md");
    }

    #[test]
    fn titleize_capitalises_the_first_letter() {
        assert_eq!(titleize("thermometer"), "Thermometer");
        assert_eq!(titleize("Transit"), "Transit");
        assert_eq!(titleize(""), "");
    }
}
