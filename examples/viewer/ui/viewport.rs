use zgui::prelude::*;

use crate::viewer::state::ViewerState;

use super::stage::*;

#[component]
pub fn Viewport(state: ViewerState) -> impl IntoView {
    view! {
        column(class="flex flex-1") {
            ViewportHeader()
            Stage(state)
        }
    }
}

#[component]
pub fn ViewportHeader() -> impl IntoView {
    view! {
        row(class="h-12 bg-red-500 text-gray-100") {"Viewport Header"}
    }
}
