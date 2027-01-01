use std::{collections::HashMap, sync::LazyLock};

use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::{
    LucideProps,
    gltf::NodeKind,
    lucide,
    ui::{
        app::use_viewer_state,
        util::{ChevronVariants, RotatingChevronProps},
    },
    viewer::state::ViewerState,
};

static TYPE_ICON: LazyLock<HashMap<NodeKind, &'static str>> = LazyLock::new(|| {
    HashMap::from([
        (NodeKind::Node, lucide::FOLDER),
        (NodeKind::Mesh, lucide::BOX),
        (NodeKind::Camera, lucide::CAMERA),
    ])
});

#[component]
pub fn ScenePanel() -> impl IntoView {
    let state = use_viewer_state();

    view! {
        column() {
            NodeTree(state)
            Separator()
            box() { "Node Header"}
            DetailCard(icon = lucide::MOVE_3D, card_name = "Transform") {
                text() { "Translationx  0.00y  0.00z  0.00"}
                text() { "Rotationx  90.00°y  0.00°z  0.00°"}
                text() { "Scalex  0.00y  0.00z  0.00"}
            }
            DetailCard(icon = lucide::BOX, card_name = "Mesh #0", label = "ToyCar") {
                "mesh details"
            }
            box() { "Material Detail" }
        }
    }
}

#[component]
fn NodeTree(state: ViewerState) -> impl IntoView {
    install_stylesheet("node_tree", TREE_CSS);
    let is_empty = move || state.gltf.get().nodes.is_empty();

    view! {
        box() { "Node List" }
        ScrollArea(class = "scroll_area") {
            column() {
                if move || !is_empty() {
                    TreeRow(node_idx = Signal::derive_local(move || state.root_idx()), depth = 0, state)
                }
            }
        }
    }
}
const TREE_CSS: &str = css!(
    "
        .scroll_area {
            max-height: 250px;
        }
    "
);

#[component]
fn TreeRow(
    #[prop(into)] node_idx: Signal<usize, LocalStorage>,
    depth: usize,
    state: ViewerState,
) -> AnyView {
    install_stylesheet("tree_row", TREE_ROW_CSS);
    let node = move || state.gltf.get().nodes[node_idx.get()].clone();
    let has_children = move || !state.gltf.get().nodes[node_idx.get()].children.is_empty();
    let indent = format!("calc({depth} * var(--zui-space-lg))");

    let open = RwSignal::new_local(false);

    AnyView::new(view! {
        Collapsible(open) {
            row(class = "row", style:padding-left = Some(indent.clone())) {
                if move || has_children() {
                    CollapsibleTrigger() {
                        RotatingChevron(open)
                    }
                } else {
                    box(class = "spacer")
                }
                row(class = "item") {
                    Lucide(icon = TYPE_ICON[&node().kind])
                    text() {{ move || node().name.clone() }}
                }
            }

            CollapsibleContent {
                for child in move || node().children, key = |n| *n {
                    TreeRow(node_idx = RwSignal::new_local(child), depth = depth + 1, state)
                }
            }
        }

    })
}
const TREE_ROW_CSS: &str = css!(
    "
    .row {
        align-items: center;
    }

    .item {
        align-items: center;
        gap: 4px;
    }

    .spacer {
        width: 20px;
        height: 20px;
    }
"
);

#[component]
fn DetailCard(
    icon: &'static str,
    #[prop(into)] card_name: String,
    #[prop(into, optional)] label: String,
    children: Children,
) -> impl IntoView {
    install_stylesheet("DetailCard", CARD_CSS);
    let open = RwSignal::new_local(false);

    view! {
        Collapsible(class = "card", open) {
            CollapsibleTrigger(class = "header") {
                Lucide(icon)
                column(class = "header_text") {
                    text(class = "header_name") { {card_name} }
                    text(class = "header_label") { {label} }
                }
                RotatingChevron(open, direction = ChevronVariants::left())
            }
            CollapsibleContent() {
                {children.into_view_once()}
            }
        }

    }
}

const CARD_CSS: &str = css!(
    "
    .card {
        border: 1px solid rgb(128, 128, 128);
        border-radius: 0.375rem;
    }

    .header {
        padding: 4px 6px;
    }
    
    .header_text {
        flex-grow: 1;
    }

    .header_name {
        .font-size: 14px;
        .font-weight: 400;
    }

    .header_label {
        .font-size: 16px;
        .font-weigth: 300;
    }

    .header:hover {
        background-color: var(--zui-color-accent);
    }

    .close-btn {
        transition: transform var(--zui-motion-duration-normal) var(--zui-motion-ease-standard);
    }

    .close-btn[data-open=true] {
        transform: rotate(-90deg);
    }
"
);
