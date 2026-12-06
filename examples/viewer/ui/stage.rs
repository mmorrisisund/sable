use zgui::prelude::*;

use crate::viewer::ViewerState;

#[component]
pub fn Stage() -> impl IntoView {
    let handle =
        with_context::<ViewerState, SurfaceHandle>(|x| x.render_thread.read_value().handle.clone())
            .expect("must have surface to render to");
    let draw_surface = zgui::elements::surface()
        .class("absolute top-0 left-0 w-full h-full bg-blue-500")
        .source(&handle)
        .into_view();

    view! {
        box(class="relative flex-1") {
            {draw_surface}
            box(class="absolute top-0.5 right-1 h-40 w-32 bg-pink-400 text-stone-200") { "Overlay" }
        }
    }
}
