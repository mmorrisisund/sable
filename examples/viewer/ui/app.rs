use zgui::prelude::*;
use zgui_ui_tokens::prelude::*;

use super::{titlebar::*, viewport::*};
use crate::viewer::state::ViewerState;

#[component]
pub fn ViewerApp() -> impl IntoView {
    let state = ViewerState::new();

    view! {
        ThemeProvider(scheme = ColorScheme::System) {
            column(class="bg-amber-600 w-screen h-screen") {
                Titlebar()
                Viewport(state)
                box(class="bg-red-300 h-10") { "Footer" }
            }
        }
    }
}
