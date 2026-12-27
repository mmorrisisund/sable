use zgui::prelude::*;

use crate::ui::app::use_viewer_state;

use super::menu::*;

#[component]
pub fn Titlebar() -> impl IntoView {
    install_stylesheet("titlebar", CSS);
    let state = use_viewer_state();

    view! {
        row(class="titlebar") {
            MainMenu()
            box(class="model_name") {
                text() {{ move || state.selected_model.get() }}
            }
        }
    }
}

const CSS: &str = css!(
    "
    .titlebar {
        background-color: var(--zui-color-background);
        color: var(--zui-color-foreground);
    }

    .model_name {
        display: flex;
        justify-content: center;
        flex-grow: 1;
    }
    "
);
