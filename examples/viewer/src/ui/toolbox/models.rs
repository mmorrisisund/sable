use zgui::{prelude::*, reactive::RenderEffect};
use zgui_ui::prelude::*;

use crate::{
    LucideProps,
    gltf::{ASSET_ROOT, ModelListing},
    lucide,
    ui::app::use_viewer_state,
    viewer::{state::Filter, thread::UIMessage},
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

                text(class = "asset-count") {
                    // BUG: drops the word asset somehow on first filtering
                    {move || format!("{} asset{}",
                                        state.filtered_models.get().len(),
                                        if state.filtered_models.get().len() == 1 { "" } else { "s" },
                                    )}
                }

                if move || !state.selected_filters.get().is_empty() {
                    Button(
                        class = "reset-btn",
                        variant = ButtonVariant::Outline,
                        size = ButtonSize::Xs,
                        on:click = move |_| state.reset_filters(),
                    ) {
                        "Reset"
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
        padding: var(--zui-space-sm);
    }

    .asset-count {
        flex: 1 0 auto;
    }

    .button-row {
        align-items: center;
        gap: var(--zui-space-xs);
        padding: var(--zui-space-md) 0px;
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
    install_stylesheet("selector", SELECTOR_CSS);

    let state = use_viewer_state();
    let selected = state.selected_model;

    let notify = RenderEffect::new(move |prior| {
        if prior.is_none()
            && let Some(model) = std::env::args().nth(1)
        {
            selected.set(model);
        }

        let selected = selected.get();
        if !selected.is_empty() {
            let _ = state
                .render_thread
                .read_value()
                .sender
                .send(UIMessage::ModelChanged(selected));
        }
    });
    on_cleanup_local(move || drop(notify));

    view! {
        Select(value = selected) {
            SelectTrigger(label = "Model", class = "selector") { SelectValue(placeholder = "Choose one") }
            SelectContent(class = "content") {
                for model in move || available.get().unwrap(), key = |model| model.name.clone() {
                    SelectItem(value = model.name.clone()) {
                        row(class = "item-row") {
                            image(
                                class = "item-image",
                                src = move || Some(format!("{ASSET_ROOT}/{}/{}", model.name.clone(), model.screenshot.clone())),
                            ) {}
                            { move || model.label.clone() }
                        }
                    }
                }
            }
        }
    }
}
const SELECTOR_CSS: &str = css!(
    "
    .selector {
        padding: var(--zui-spacing-md) var(--zui-spacing-xs);
    }

    .content { 
        max-height: 250px;
        max-width: 350px;
    }

    .item-row {
        align-items: center;
        gap: 8px;
    }

    .item-image {
        width: 32px;
        height: 32px;
    }
    
    "
);
