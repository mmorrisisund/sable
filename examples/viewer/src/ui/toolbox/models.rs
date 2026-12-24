use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::{
    LucideProps, gltf::ModelListing, lucide, ui::app::use_viewer_state, viewer::state::Filter,
};

#[component]
pub fn ModelPanel() -> impl IntoView {
    let state = use_viewer_state();
    let filtered_models = Binding::TwoWay(state.filtered_models);
    let selected_model = state.selected_model;

    let details = move || {
        let selected = selected_model.get();
        state
            .all_models
            .get()
            .iter()
            .find(move |m| m.name == selected)
            .cloned()
            .map(|m| view! {Details(model = m) }.into_view())
    };

    view! {
        column() {
            ModelSelector(available = filtered_models) {}
            Filter() {}
            {move || details().into_view()}
        }
    }
}

#[component]
fn Filter() -> impl IntoView {
    let state = use_viewer_state();

    view! {
        column() {
            row() {
                Button {
                    Lucide(icon = lucide::FUNNEL)
                    "Filter"
                }
                // filter button
                // asset count / filter clear
                text() { {move || format!("{} available assets", state.filtered_models.get().len())} }
            }
            box() {
                for filter in move || state.all_filters.get(), key = |f| f.id {
                    FilterChip(filter)
                }
            }
            box() {
                // flavor
            }
        }
    }
}

#[component]
fn FilterChip(filter: Filter) -> impl IntoView {
    let state = use_viewer_state();

    let on = Binding::controlled(
        Signal::derive_local(move || state.filter_selected(filter.id)),
        move |value| state.set_filter(filter.id, value),
    );
    view! {
        Toggle(
            pressed = on,
            // variant = ToggleVariant::Outline,
        ) {
            text() { {filter.name} }
        }
    }
}

#[component]
fn ModelSelector(available: Binding<Vec<ModelListing>>) -> impl IntoView {
    style! { pub ModelStyle =>
        ":scope {
            max-height: 200px;
        }"
    }
    install_stylesheet("wtf", ModelStyle::CSS);

    let state = use_viewer_state();
    let selected = state.selected_model;

    view! {
        Select( value = selected) {
            SelectTrigger(label = "Model") { SelectValue(placeholder = "Choose one") }
            SelectContent(class = ModelStyle::CLASS) {
                for model in move || available.get().unwrap(), key = |model| model.name.clone() {
                    SelectItem(value = model.name.clone()) {{ move || model.label.clone() }}
                }
            }
        }
    }
}

#[component]
fn Details(model: ModelListing) -> impl IntoView {
    view! {
        text(class = "text-lg text-cyan-500") { "Name" }
        text(class = " text-cyan-500") {{ model.name }}

        text(class = "text-lg text-cyan-500") { "Tags" }
        for tag in move || model.tags.clone(), key = |t| t.clone() {
            text(class = " text-cyan-500") {{move || tag.to_string() }}
        }
    }
}
