use std::path::PathBuf;

use zgui::{prelude::*, reactive::RenderEffect};
use zgui_ui::prelude::*;

use crate::{gltf::ModelListing, ui::app::use_viewer_state};

#[component]
pub fn ModelSection() -> impl IntoView {
    view! {
        column() {
            ModelSelector()
            Details()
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
fn Details() -> impl IntoView {
    let state = use_viewer_state();
    let model = Signal::derive(move || {
        state
            .model_list
            .get()
            .iter()
            .find(|m| m.name == state.selected_model.get())
            .cloned()
    });

    view! {
        if move || model.get().is_some() {
            text(class = "text-lg text-cyan-500") { "Name" }
            text(class = " text-cyan-500") {{ move || model.get().unwrap().name }}

            text(class = "text-lg text-cyan-500") { "Tags" }
            for tag in move || model.get().unwrap().tags.clone(), key = |t| *t {
                text(class = " text-cyan-500") {{move || tag.to_string() }}
            }
        }
    }
}

fn get_models() -> Vec<ModelListing> {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;
    let path = PathBuf::from(format!("{ASSET_ROOT}/model-index.json"));
    let models_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&models_str).unwrap()
}
