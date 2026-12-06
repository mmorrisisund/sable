use zgui::prelude::*;

use super::menu::*;

#[component]
pub fn Titlebar() -> impl IntoView {
    view! {
        row(class="h-12 bg-stone-900 text-stone-200 border-b border-stone-500 items-center") {
            MainMenu()
            box(class="bg-transparent flex flex-1 justify-center") { "title "}
        }
    }
}
