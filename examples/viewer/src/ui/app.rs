use zgui::{prelude::*, reactive::RenderEffect};
use zgui_ui_tokens::prelude::*;

use super::{titlebar::*, toolbox::*, viewport::*};
use crate::viewer::state::ViewerState;

#[component]
pub fn ViewerApp() -> impl IntoView {
    let state = ViewerState::new();

    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None);
    let early_exit = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(|| drop(early_exit));

    view! {
        ThemeProvider(scheme = ColorScheme::System) {
            column(node_ref=root,
                class="w-screen h-screen",
                on:key_down=move |ev| exit(&ev.key)
            ) {
                Titlebar(state)
                row(class="flex-1") {
                    Toolbox(state)
                    Viewport(state)
                }
                box(class="bg-red-300 h-10") { "Footer" }

            }
        }
    }
}

fn exit(ev: &Key) {
    if matches!(ev, Key::Named(NamedKey::Escape)) {
        let window = use_window();
        window.close();
    }
}
