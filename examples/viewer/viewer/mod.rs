pub(crate) mod events;
pub(crate) mod state;
pub(crate) mod thread;

use zgui::prelude::*;

use super::ui::app::*;

pub use state::ViewerState;

pub fn start_application() -> impl IntoView {
    let state = ViewerState::new();
    provide_context(state);

    view! {
        ViewerApp()
    }
}
