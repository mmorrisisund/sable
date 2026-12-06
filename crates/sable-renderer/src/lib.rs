pub(crate) mod core;
pub(crate) mod frame;
pub(crate) mod gpu;
pub(crate) mod passes;
mod renderer;
pub mod settings;

pub use frame::timing::FrameTiming;
pub use renderer::{Renderer, RendererConfig};

use gpu::{geometry::GpuGeometry, manager::ResourceManager, material::GpuMaterial};
