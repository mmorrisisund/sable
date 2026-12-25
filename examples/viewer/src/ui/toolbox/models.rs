use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::{
    LucideProps, gltf::ModelListing, lucide, ui::app::use_viewer_state, viewer::state::Filter,
};

#[component]
pub fn ModelPanel() -> impl IntoView {
    let state = use_viewer_state();
    let filtered_models = Binding::TwoWay(state.filtered_models);

    view! {
        column() {
            ModelSelector(available = filtered_models) {}
            Filter() {}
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
        Toggle(pressed = on) {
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
