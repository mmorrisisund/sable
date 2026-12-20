use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::{gltf::ModelListing, ui::app::use_viewer_state};

#[component]
pub fn ModelSection() -> impl IntoView {
    let state = use_viewer_state();
    let selected_model = state.selected_model;
    let details = move || {
        let selected = selected_model.get();
        state
            .model_list
            .get()
            .iter()
            .find(move |m| m.name == selected)
            .cloned()
            .map(|m| {
                log::debug!("found model");
                view! {Details(model = m) }.into_view()
            })
    };

    view! {
        column() {
            ModelSelector() {}
            {move || details().into_view()}
        }
    }
}

#[component]
fn ModelSelector() -> impl IntoView {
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
                for model in move || state.model_list.get(), key = |model| model.name.clone() {
                    SelectItem(value = model.name.clone()) {{ move || model.label.clone() }}
                }
            }
        }
    }
}

#[component]
fn Details(model: ModelListing) -> impl IntoView {
    // let state = use_viewer_state();
    // let model = Signal::derive(move || {
    //     state
    //         .model_list
    //         .get()
    //         .iter()
    //         .find(|m| m.name == state.selected_model.get())
    //         .cloned()
    // });

    view! {
        text(class = "text-lg text-cyan-500") { "Name" }
        text(class = " text-cyan-500") {{ model.name }}

        text(class = "text-lg text-cyan-500") { "Tags" }
        for tag in move || model.tags.clone(), key = |t| *t {
            text(class = " text-cyan-500") {{move || tag.to_string() }}
        }
        // if move || model.get().is_some() {
        // }
    }
}
