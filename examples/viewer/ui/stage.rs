use zgui::prelude::*;

#[component]
pub fn Stage() -> impl IntoView {
    view! {
        box(class="flex flex-1 bg-blue-600 text-gray-100") {"Stage"}
    }
}
