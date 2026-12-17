use zgui::prelude::*;

use crate::ui::app::use_viewer_state;

// use super::menu::*;

#[component]
pub fn Titlebar() -> impl IntoView {
    let state = use_viewer_state();

    view! {
        row(class="h-12 bg-stone-900 text-stone-200 border-b border-stone-500 items-center") {
            // MainMenu()
            box(class="bg-transparent flex flex-1 justify-center") {{move || state.selected_model.get() }}
        }
    }
}
