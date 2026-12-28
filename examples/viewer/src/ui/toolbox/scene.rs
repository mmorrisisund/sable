use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::{LucideProps, lucide};

#[component]
pub fn ScenePanel() -> impl IntoView {
    view! {
        column() {
            box() { "Node List" }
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
            CollapsibleTrigger() {
                Lucide(icon)
                column() {
                    text() { {card_name} }
                    text() { {label} }
                }
                    text() { "| close" }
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
"
);
