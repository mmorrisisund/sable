mod app;
mod ui;

use zgui::prelude::*;

use ui::app::*;

pub const DEFAULT_WIDTH: f32 = 1000.0;
pub const DEFAULT_HEIGHT: f32 = 800.0;

fn main() -> Result<(), zgui::Error> {
    env_logger::init();
    log::info!("Starting application...");

    app()
        .with_application_id("sable.example.viewer")
        .with_title("Sable: gltf Viewer")
        .with_size(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .with_stylesheet(include_str!("./ui/css/app.out.css"))
        .run(|| {
            view! {
                ViewerApp()
            }
        })
}
