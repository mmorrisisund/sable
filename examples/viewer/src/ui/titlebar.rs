use zgui::prelude::*;

use crate::ui::app::use_viewer_state;

// use super::menu::*;

#[component]
pub fn Titlebar() -> impl IntoView {
    let state = use_viewer_state();

    view! {
        row(class="") {
            // MainMenu()
            text() { "menu/title bar"}
            box(class="") {{move || state.selected_model.get() }}
        }
    }
}
