mod info;
mod models;
mod scene;

use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::icons::{LucideProps, lucide};
use {info::*, models::*, scene::*};

#[component]
pub fn Toolbox() -> impl IntoView {
    let models_open = RwSignal::new_local(false);
    let camera_open = RwSignal::new_local(false);
    let scene_open = RwSignal::new_local(false);
    let display_open = RwSignal::new_local(false);
    let validation_open = RwSignal::new_local(false);
    let animation_open = RwSignal::new_local(false);
    let settings_open = RwSignal::new_local(false);
    let info_open = RwSignal::new_local(false);

    view! {
            Sidebar(class="toolbox") {
                SidebarContent(class = "tb__content") {
                    SidebarMenu {
                        Section(open = models_open, name = "Models", icon = lucide::BOX) { ModelPanel() }
                        Section(open = camera_open, name = "Camera", icon = lucide::CAMERA) { text() { "camera"} }
                        Section(open = scene_open, name = "Scene", icon = lucide::LIST_TREE) { ScenePanel() }
                        Section(open = display_open, name = "Display", icon = lucide::IMAGE) { text() { "display"} }
                        Section(open = validation_open, name = "Validation", icon = lucide::SHIELD_CHECK) { text() { "validation"} }
                        Section(open = animation_open, name = "Animations", icon = lucide::CLAPPERBOARD) { text() { "animations"} }
                        Section(open = settings_open, name = "Settings", icon = lucide::SLIDERS_HORIZONTAL) { text() { "settings"} }
                        Section(open = info_open, name = "Information", icon = lucide::INFO) { InfoPanel() }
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
fn Section(
    open: RwSignal<bool, LocalStorage>,
    name: &'static str,
    icon: &'static str,
    children: Children,
) -> impl IntoView {
    view! {
        Collapsible(open = open) {
            SidebarMenuButton(
                on:click = move |_| open.update(|open| *open = !*open)
            ) {
                Lucide(icon)
                text(class = "tb-section_name") {{name}}
                Lucide(icon = lucide::CHEVRON_RIGHT,
                        class = "tb-section_name__chevron",
                        attr:data-open = move || open.get().then(|| "true".to_owned())
                )
            }
            CollapsibleContent {
                SidebarMenuSub {
                    {children.into_view_once()}
                }
            }
        }
    }
}
