use zgui::prelude::*;

use crate::viewer::state::ViewerState;

// use super::menu::*;

#[component]
pub fn Titlebar(state: ViewerState) -> impl IntoView {
    view! {
        row(class="h-12 bg-stone-900 text-stone-200 border-b border-stone-500 items-center") {
            // MainMenu()
            box(class="bg-transparent flex flex-1 justify-center") {{move || state.current_model.get() }}
        }
    }
}
