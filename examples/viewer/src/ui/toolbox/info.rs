use zgui::prelude::*;

use crate::{
    gltf::{Metadata, ModelListing},
    ui::app::use_viewer_state,
};

#[component]
pub fn InfoPanel() -> impl IntoView {
    view! {
        column(class = "info-panel") {
            AboutCard()
        }

    }
}
fn get_metadata(model: &ModelListing) -> Metadata {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;
    let name = &model.name;
    let path = std::path::PathBuf::from(format!("{ASSET_ROOT}/{name}/metadata.json"));
    let metadata_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&metadata_str).unwrap()
}

#[component]
fn AboutCard() -> impl IntoView {
    let state = use_viewer_state();
    let info = move || {
        let model = state.selected_model.get();
        state
            .all_models
            .get()
            .iter()
            .find(|m| *m.name == model)
            .map(get_metadata)
    };

    let line = move |term: &'static str, value: String| {
        view! {
            row(class = "info-panel__about-line") {
                text(class = "info-panel__about-term") {{move || term}}
                text(class = "info-panel__about-value") {{move || value.clone()}}
            }
        }
    };

    view! {
        if move || info().is_some() {
            column(class = "info-panel__card") {
                text(class = "info-panel__about-title") { "About" }
                {move || info().unwrap().name.to_string()}
                {move || line("Name",  info().unwrap().name.to_owned())}
                {move || line("Description",   info().unwrap().summary.to_owned())}
                {move || line("Version",   info().unwrap().version.to_string())}
            }
        }
    }
}
