use std::{
    collections::HashSet,
    hash::{DefaultHasher, Hash, Hasher},
    path::PathBuf,
};

use glam::Vec3;
use zgui::{prelude::*, view::FrameHandle};

use crate::{
    gltf::{ASSET_ROOT, ModelListing, Scene},
    viewer::thread::{RenderMessage, RenderThread},
};

#[derive(Clone, Copy)]
pub struct ViewerState {
    /// The thread running the renderer
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
    /// All models available in source directory
    pub all_models: RwSignal<Vec<ModelListing>, LocalStorage>,
    /// Currently available models in selector
    pub filtered_models: RwSignal<Vec<ModelListing>, LocalStorage>,
    /// Active model selected
    pub selected_model: RwSignal<String, LocalStorage>,
    /// All possible filters that exist in all models
    pub all_filters: RwSignal<Vec<Filter>, LocalStorage>,
    /// Currently chosen filters
    pub selected_filters: RwSignal<Vec<Filter>, LocalStorage>,
    /// glTF metadata on the selected model
    pub gltf: RwSignal<Scene, LocalStorage>,
    /// Camera information
    pub camera: RwSignal<CameraState, LocalStorage>,

    timers: StoredValue<Option<Timers>, LocalStorage>,
    frame: StoredValue<Option<FrameHandle>, LocalStorage>,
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

            // get a list of all availble filters
            let mut tags = all_models
                .get_untracked()
                .iter()
                .flat_map(|m| &m.tags)
                .cloned()
                .collect::<HashSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            let mut flavors = all_models
                .get_untracked()
                .iter()
                .flat_map(|m| m.flavors.keys())
                .cloned()
                .collect::<HashSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();

            tags.sort();
            flavors.sort();
            tags.extend(flavors);

            let filters = tags.into_iter().map(Filter::new).collect();
            all_filters.set(filters);
        });

        Self {
            render_thread: StoredValue::new_local(render_thread),
            all_models,
            filtered_models,
            selected_model: RwSignal::new_local(String::new()),
            all_filters,
            selected_filters: RwSignal::new_local(Vec::new()),
            gltf: RwSignal::new_local(Scene::default()),
            camera: RwSignal::new_local(CameraState::default()),
            timers: StoredValue::new_local(Timers::current()),
            frame: StoredValue::new_local(None),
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
                // self.selected_filters.get_untracked().iter().all(|filter| {

                // })

                let tags = self.selected_filters.get_untracked().iter().all(|filter| {
                    model.tags.contains(&filter.name)
                        || model
                            .flavors
                            .keys()
                            .collect::<Vec<_>>()
                            .contains(&&filter.name)
                });
                // let variants = self.selected_filters.get_untracked().iter().all(|filter| {
                //     model
                //         .variants
                //         .keys()
                //         .collect::<Vec<_>>()
                //         .contains(&&filter.name)
                // });
                // tags && variants
                tags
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

    pub fn reset_filters(&self) {
        self.selected_filters.update(|f| f.clear());
        self.filtered_models
            .update(|m| *m = self.all_models.get_untracked().clone())
    }

    // TODO: I needed this for the recursive call.  is there a way to hold this all in the Overlay component
    pub fn tick(self) {
        let Some(timers) = self.timers.with_value(Clone::clone) else {
            return;
        };

        let handle = timers.request_frame(move |_now| {
            for msg in self.render_thread.read_value().receiver.try_iter() {
                match msg {
                    RenderMessage::CoordsChange(coords, target) => {
                        self.camera.update(|camera| {
                            camera.yaw = coords.heading;
                            camera.pitch = coords.pitch;
                            camera.radius = coords.radius;
                            camera.target = target;
                        });
                    }
                }
            }
            self.tick();
        });
        self.frame.set_value(Some(handle));
    }

    pub fn load_selected_model(self) {
        let model_name = self.selected_model.get_untracked();

        let path = PathBuf::from(format!("{ASSET_ROOT}/{model_name}/glTF/{model_name}.gltf"));
        let file = std::fs::File::open(path).unwrap();

        let gltf = gltf::Gltf::from_reader_without_validation(file).unwrap();
        let scene = Scene::from_gltf(&gltf);

        self.gltf.set(scene);
    }

    pub fn root_idx(self) -> usize {
        self.gltf.get().roots[0]
    }
}

#[derive(Default, Clone)]
pub struct CameraState {
    pub yaw: f32,
    pub pitch: f32,
    pub radius: f32,
    pub target: Vec3,
}

fn get_models() -> Vec<ModelListing> {
    let path = std::path::PathBuf::from(format!("{ASSET_ROOT}/model-index.json"));
    let models_str = std::fs::read_to_string(path).unwrap();

    serde_json::from_str(&models_str).unwrap()
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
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

impl PartialOrd for Filter {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Filter {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.name.cmp(&other.name)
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
