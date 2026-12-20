use zgui::{prelude::*, reactive::RenderEffect};
use zgui_ui::prelude::*;
use zgui_ui_tokens::prelude::*;

use super::{titlebar::*, toolbox::*, viewport::*};
use crate::viewer::state::ViewerState;

#[component]
pub fn ViewerApp() -> impl IntoView {
    provide_local_context(ViewerState::new());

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
                class="frame",
                on:key_down=move |ev| exit(&ev.key)
            ) {
                Titlebar()
                SidebarProvider(class = "shell") {
                    Toolbox()
                    SidebarInset(class = "shell__inset") {
                        Viewport()
                    }
                }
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

pub fn use_viewer_state() -> ViewerState {
    use_local_context().expect("state must be provide")
}
