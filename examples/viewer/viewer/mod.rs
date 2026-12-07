pub(crate) mod producer;
pub(crate) mod state;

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
