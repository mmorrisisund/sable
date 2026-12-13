use zgui::prelude::*;

use crate::viewer::thread::RenderThread;

#[derive(Clone, Copy)]
pub struct ViewerState {
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
    pub current_model: RwSignal<String, LocalStorage>,
}

impl ViewerState {
    pub fn new() -> Self {
        let render_thread = RenderThread::start();

        Self {
            render_thread: StoredValue::new_local(render_thread),
            current_model: RwSignal::new_local(String::new()),
        }
    }
}
