pub mod gltf;
mod icons;
mod ui;
mod viewer;

use zgui::prelude::*;
use zgui_devtools::{DevTools, InspectorProps};

pub use icons::*;
use viewer::start_application;

pub const DEFAULT_WIDTH: f32 = 1000.0;
pub const DEFAULT_HEIGHT: f32 = 800.0;

fn main() -> Result<(), zgui::Error> {
    env_logger::init();
    log::info!("Starting application...");

    assert!(zgui::reactive::effects_are_enabled());
    let tools = DevTools::new();

    app()
        .with_application_id("sable.example.viewer")
        .with_title("Sable: gltf Viewer")
        .with_size(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        // .with_stylesheet(include_str!("./ui/css/app.out.css"))
        .with_stylesheet(include_str!("./ui/css/base.css"))
        .with_stylesheet(include_str!("./ui/css/shell.css"))
        .with_probe(tools.probe())
        .run(move || {
            view! {
                Inspector(tools) {
                     {start_application()}
                }
            }
        })
}
