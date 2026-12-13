use zgui::prelude::*;
use zgui_ui::prelude::*;

use crate::icons::{LucideProps, lucide};

#[component]
pub fn ModelSection(model: RwSignal<String, LocalStorage>) -> impl IntoView {
    view! {
        column() {
            ModelSelector(selected = model)
        }
    }
}

#[component]
fn ModelSelector(selected: RwSignal<String, LocalStorage>) -> impl IntoView {
    view! {
        Select(value = selected) {
            SelectTrigger(label = "Model") { SelectValue(placeholder = "Choose one") }
            SelectContent {
                SelectItem(value = "box") { "Box" }
                SelectItem(value = "cube") { "Cube" }
                SelectItem(value = "corset") {row(class = "text-cyan-500"){
                        Lucide(icon = lucide::ROCKET, class="stroke-cyan-500")
                        "Models"
                    }}
            }
        }
    }
}
