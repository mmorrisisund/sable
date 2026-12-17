mod models;

use zgui::prelude::*;

use crate::icons::{LucideProps, lucide};

use models::*;

#[component]
pub fn Toolbox() -> impl IntoView {
    view! {
            row(class="w-80") {
                column(class="w-12") {
                    row(class = "text-cyan-500"){
                        Lucide(icon = lucide::ROCKET, class="stroke-cyan-500")
                        "Models"
                    }
                    text{ "Models" }
                    text{ "Camera" }
                    text{ "Scene" }
                    text{ "Display" }
                    text{ "Settings" }
                }
                box(class="flex-1 p-4") {
                    ModelSection()
                }
            }


    }
}
