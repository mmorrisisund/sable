mod models;

use zgui::prelude::*;

use crate::{
    icons::{LucideProps, lucide},
    viewer::state::ViewerState,
};

use models::*;

#[component]
pub fn Toolbox(state: ViewerState) -> impl IntoView {
    let model = state.current_model;

    view! {
            row(class="w-64 bg-green-600") {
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
                    ModelSection(model)
                }
            }


    }
}
