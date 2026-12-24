use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
};

use zgui::prelude::*;

use crate::{gltf::ModelListing, viewer::thread::RenderThread};

#[derive(Clone, Copy)]
pub struct ViewerState {
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
    pub selected_model: RwSignal<String, LocalStorage>,
    /// All models available in source directory
    pub all_models: RwSignal<Vec<ModelListing>, LocalStorage>,
    /// Currently available models in selector
    pub filtered_models: RwSignal<Vec<ModelListing>, LocalStorage>,
    /// All possible filters that exist in all models
    pub all_filters: RwSignal<Vec<Filter>, LocalStorage>,
    /// Currently chosen filters
    selected_filters: RwSignal<Vec<Filter>, LocalStorage>,
}

impl ViewerState {
    pub fn new() -> Self {
        let render_thread = RenderThread::start();
        let all_models = RwSignal::new_local(Vec::new());
        let filtered_models = RwSignal::new_local(Vec::new());
        let all_filters = RwSignal::new_local(Vec::new());

        spawn(async move {
            // load model listing
            let models = blocking(get_models).await;
            filtered_models.set(models.clone());
            all_models.set(models);

            // get a list of all availbe filters
            let filters = all_models
                .get_untracked()
                .iter()
                .flat_map(|m| {
                    m.tags
                        .iter()
                        .map(|t| t.to_string())
                        .chain(m.variants.keys().map(|v| v.to_string()))
                })
                .collect::<HashSet<_>>()
                .into_iter()
                .map(Filter::new)
                .collect::<Vec<_>>();

            all_filters.set(filters);
        });

        Self {
            render_thread: StoredValue::new_local(render_thread),
            selected_model: RwSignal::new_local(String::new()),
            all_models,
            filtered_models,
            all_filters,
            selected_filters: RwSignal::new_local(Vec::new()),
        }
    }

    pub fn set_filter(self, filter_id: usize, is_selected: bool) {
        if is_selected {
            let filter = self
                .all_filters
                .read_only()
                .get_untracked()
                .iter()
                .find(|f| f.id == filter_id)
                .cloned()
                .unwrap();
            self.selected_filters
                .update(|selected| selected.push(filter));
        } else {
            self.selected_filters.update(|filters| {
                filters.retain(|f| f.id != filter_id);
            });
        }

        // filter available models
        // TODO: using filter gltf returns 0 instead of all
        let filtered = self
            .all_models
            .get_untracked()
            .iter()
            .filter(|model| {
                self.selected_filters
                    .get_untracked()
                    .iter()
                    .all(|filter| model.tags.contains(&filter.name))
            })
            .cloned()
            .collect();
        self.filtered_models.set(filtered);

        // update disabled (no models available)
    }

    pub fn filter_selected(self, filter_id: usize) -> bool {
        self.selected_filters
            .get()
            .iter()
            .find(|f| f.id == filter_id)
            .is_some()
    }
}

fn get_models() -> Vec<ModelListing> {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF"#;
    let path = std::path::PathBuf::from(format!("{ASSET_ROOT}/model-index.json"));
    let models_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&models_str).unwrap()
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Filter {
    pub id: usize,
    pub name: String,
}

impl Filter {
    fn new(name: String) -> Self {
        let mut h = DefaultHasher::new();
        name.hash(&mut h);

        Self {
            id: h.finish() as usize,
            name,
        }
    }
}

impl PartialEq<&String> for &Filter {
    fn eq(&self, other: &&String) -> bool {
        self.name == **other
    }
}

impl PartialEq<&Filter> for &String {
    fn eq(&self, other: &&Filter) -> bool {
        **self == other.name
    }
}

impl From<&String> for Filter {
    fn from(value: &String) -> Self {
        Self::new(value.clone())
    }
}
