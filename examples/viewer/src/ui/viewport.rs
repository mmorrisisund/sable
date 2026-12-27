use zgui::prelude::*;

use super::stage::*;

#[component]
pub fn Viewport() -> impl IntoView {
    view! {
        column(class="viewport") {
            ViewportHeader()
            Stage()
        }
    }
}

#[component]
pub fn ViewportHeader() -> impl IntoView {
    view! {
        row(style:color="var(--zui-color-foreground);") {"Viewport Header"}
    }
}
