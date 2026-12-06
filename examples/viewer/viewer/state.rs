use sable::core::math::Deg;
use sable::resources::Camera;
use zgui::prelude::*;

use crate::{DEFAULT_HEIGHT, DEFAULT_WIDTH, viewer::producer::RenderThread};

pub struct ViewerState {
    pub camera: RwSignal<Camera, LocalStorage>,
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
}

impl ViewerState {
    pub fn new() -> Self {
        let render_thread = RenderThread::start();

        let camera =
            Camera::new_perspective(Deg::new(45.0), DEFAULT_WIDTH / DEFAULT_HEIGHT, 0.01, 100.0);

        Self {
            camera: RwSignal::new_local(camera),
            render_thread: StoredValue::new_local(render_thread),
        }
    }
}
