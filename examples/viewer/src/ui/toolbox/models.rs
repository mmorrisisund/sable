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
    install_stylesheet("Filter", FILTER_CSS);
    let state = use_viewer_state();
    let in_filter_mode = RwSignal::new_local(false);

    view! {
        column(class = "filter") {
            row(class = "button-row") {
                Button(
                    class= "main-btn",
                    on:click = move |_| in_filter_mode.update(|v| {*v = !*v;}),
                ) {
                    if move || !state.selected_filters.get().is_empty() {
                        Lucide(icon = lucide::FUNNEL_X)
                    } else {
                        Lucide(icon = lucide::FUNNEL_PLUS)
                    }
                    "Filter"
                }

                text(style:flex="1 1 auto") { {move || format!("{} available assets", state.filtered_models.get().len())} }

                if move || !state.selected_filters.get().is_empty() {
                    Button(
                        class = "reset-btn",
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Xs,
                        on:click = move |_| state.reset_filters(),
                    ) {
                        "Reset Filters"
                    }
                }
            }

            box(hidden = move || !in_filter_mode.get()) {
                for filter in move || state.all_filters.get(), key = |f| f.id {
                    FilterChip(filter)
                }
            }
        }
    }
}
const FILTER_CSS: &str = css!(
    "
    .filter {
        padding: var(--zui-space-md);
    }

    .button-row {
        align-items: center;
        gap: var(--zui-space-md);
    }
"
);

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
