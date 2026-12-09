use zgui::prelude::*;

use crate::viewer::thread::RenderThread;

pub struct ViewerState {
    pub render_thread: StoredValue<RenderThread, LocalStorage>,
}

impl ViewerState {
    pub fn new() -> Self {
        let render_thread = RenderThread::start();

        Self {
            render_thread: StoredValue::new_local(render_thread),
        }
    }
}
