use sable::core::math::Deg;
use sable::resources::Camera;
use zgui::prelude::*;

use crate::{DEFAULT_HEIGHT, DEFAULT_WIDTH};

pub struct Viewer {
    camera: RwSignal<Camera, LocalStorage>,
}

impl Viewer {
    pub fn new() -> Self {
        let camera =
            Camera::new_perspective(Deg::new(45.0), DEFAULT_WIDTH / DEFAULT_HEIGHT, 0.01, 100.0);

        Self {
            camera: RwSignal::new_local(camera),
        }
    }
}
