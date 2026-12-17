use zgui::prelude::*;

use crate::{gltf::ModelListing, viewer::thread::RenderThread};

#[derive(Clone, Copy)]
pub struct ViewerState {
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
    pub selected_model: RwSignal<String, LocalStorage>,
    pub model_list: RwSignal<Vec<ModelListing>, LocalStorage>,
}

impl ViewerState {
    pub fn new() -> Self {
        let render_thread = RenderThread::start();

        Self {
            render_thread: StoredValue::new_local(render_thread),
            selected_model: RwSignal::new_local(String::new()),
            model_list: RwSignal::new_local(get_models()),
        }
    }
}
fn get_models() -> Vec<ModelListing> {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;
    let path = std::path::PathBuf::from(format!("{ASSET_ROOT}/model-index.json"));
    let models_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&models_str).unwrap()
}
