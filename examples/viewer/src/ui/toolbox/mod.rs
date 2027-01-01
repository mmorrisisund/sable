mod info;
mod models;
mod scene;

use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::icons::{LucideProps, lucide};
use {super::util::RotatingChevronProps, info::*, models::*, scene::*};

#[component]
pub fn Toolbox() -> impl IntoView {
    view! {
            Sidebar(class="toolbox") {
                SidebarContent(class = "tb__content") {
                    SidebarMenu {
                        Section(name = "Models", icon = lucide::BOX) { ModelPanel() }
                        Section(name = "Camera", icon = lucide::CAMERA) { text() { "camera"} }
                        Section(name = "Scene", icon = lucide::LIST_TREE) { ScenePanel() }
                        Section(name = "Display", icon = lucide::IMAGE) { text() { "display"} }
                        Section(name = "Validation", icon = lucide::SHIELD_CHECK) { text() { "validation"} }
                        Section(name = "Animations", icon = lucide::CLAPPERBOARD) { text() { "animations"} }
                        Section(name = "Settings", icon = lucide::SLIDERS_HORIZONTAL) { text() { "settings"} }
                        Section(name = "Information", icon = lucide::INFO) { InfoPanel() }
                    }
                }
                SidebarFooter {
                    SidebarTrigger()
                    text(class="tb__footer"){"footer"}
                }
            }


    }
}

#[component]
fn Section(name: &'static str, icon: &'static str, children: Children) -> impl IntoView {
    let open = RwSignal::new_local(false);
    view! {
        Collapsible(open = open) {
            SidebarMenuButton(
                on:click = move |_| open.update(|open| *open = !*open)
            ) {
                Lucide(icon)
                text(class = "tb-section_name") {{name}}
                RotatingChevron(open)
            }
            CollapsibleContent {
                SidebarMenuSub {
                    {children.into_view_once()}
                }
            }
        }
    }
}
