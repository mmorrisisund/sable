pub(crate) mod events;
pub(crate) mod state;
pub(crate) mod thread;

use zgui::prelude::*;

use super::ui::app::*;

pub fn start_application() -> impl IntoView {
    view! {
        ViewerApp()
    }
}
