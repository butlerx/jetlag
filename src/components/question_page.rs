use crate::{
    components::{Cost, GameInfo, PersistentCheckbox, PersistentInput, PersistentInputCustomLabel},
    constants::{Category, Field, FieldKind, GameMode},
    units::{use_units, Units},
};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct QuestionPageProps {
    pub mode: &'static GameMode,
    pub cost: Cost,
    #[prop_or(&["5 Minutes"])]
    pub time: &'static [&'static str],
    /// End each category title with a colon.
    #[prop_or_default]
    pub category_colon: bool,
    /// The question, as the book words it.
    pub children: Html,
}

/// Layout shared by every question page: title, cost and time, the
/// question, then one block of fields per category.
#[function_component(QuestionPage)]
pub fn question_page(props: &QuestionPageProps) -> Html {
    let units = use_units();
    let QuestionPageProps {
        mode,
        cost,
        time,
        category_colon,
        children,
    } = props;
    html! {
        <div class="game-page">
            <div class="game-header">
                <div class="game-title">{ mode.title }</div>
                <GameInfo cost={cost.clone()} {time} />
            </div>
            <div class="game-question">{ children.clone() }</div>
            { for mode.categories.iter().map(|cat| category(mode, cat, units, *category_colon)) }
        </div>
    }
}

fn category(mode: &GameMode, cat: &Category, units: Units, colon: bool) -> Html {
    let distance = cat.distance(units);
    let fields = cat
        .fields
        .iter()
        .map(|field| render_field(mode, field, units));
    html! {
        <div class="category">
            <div class="category-title">
                { cat.title }
                if let Some(distance) = distance {
                    { ": " }
                    <span>{ distance }</span>
                } else if colon {
                    { ":" }
                }
            </div>
            if mode.is_checklist() {
                <div class="photo-options">{ for fields }</div>
            } else {
                { for fields }
            }
        </div>
    }
}

fn render_field(mode: &GameMode, field: &Field, units: Units) -> Html {
    let id = mode.storage_key(field.id);
    let key = id.clone();
    let label = field.label(units);
    match field.kind {
        FieldKind::Text => html! { <PersistentInput {key} {id} {label} /> },
        FieldKind::CustomLabel => html! { <PersistentInputCustomLabel {key} {id} {label} /> },
        FieldKind::Checkbox => html! {
            <PersistentCheckbox {key} {id}>
                { label }
                <div class="subtext">{ field.description(units) }</div>
            </PersistentCheckbox>
        },
    }
}
