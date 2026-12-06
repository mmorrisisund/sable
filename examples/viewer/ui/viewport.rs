use zgui::prelude::*;

use super::stage::*;

#[component]
pub fn Viewport() -> impl IntoView {
    view! {
        column(class="flex flex-1") {
            ViewportHeader()
            Stage()
        }
    }
}

#[component]
pub fn ViewportHeader() -> impl IntoView {
    view! {
        row(class="h-12 bg-red-500 text-gray-100") {"Viewport Header"}
    }
}
