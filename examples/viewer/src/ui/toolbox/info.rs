use zgui::prelude::*;

use crate::{
    gltf::{Metadata, ModelListing},
    ui::app::use_viewer_state,
};

#[component]
pub fn InfoPanel() -> impl IntoView {
    let state = use_viewer_state();
    let info = move || {
        state
            .model_list
            .get()
            .iter()
            .find(|m| *m.name == state.selected_model.get())
            .map(get_metadata)
    };

    view! {
        column(class = "info-panel") {
            if move || info().is_some() {
                AboutCard(info = info().unwrap())
            }
        }

    }
}
fn get_metadata(model: &ModelListing) -> Metadata {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;
    let name = &model.name;
    let path = std::path::PathBuf::from(format!("{ASSET_ROOT}/{name}/metadata.json"));
    log::debug!("{path:?}");
    let metadata_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&metadata_str).unwrap()
}

#[component]
fn AboutCard(info: Metadata) -> impl IntoView {
    let line = move |term: &'static str, value: String| {
        view! {
            row(class = "info-panel__about-line") {
                text(class = "info-panel__about-term") {{term}}
                text(class = "info-panel__about-value") {{value}}
            }
        }
        .into_view()
    };
    view! {
        column(class = "info-panel__card") {
            text(class = "info-panel__about-title") { "About" }
            {line("Name", info.name.to_owned())}
            {line("Description",  info.summary.to_owned())}
            {line("Version",  info.version.to_string())}
        }
    }
}
