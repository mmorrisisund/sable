use std::{
    sync::{
        Arc,
        mpsc::{Receiver, Sender, channel},
    },
    thread::{self, JoinHandle},
};

use glam::Vec3;
use sable::app::controls::OrbitController;
use sable::assets::scene_ext::SceneExt;
use sable::core::math::Deg;
use sable::renderer::FrameTiming;
use sable::resources::{Camera, Scene};
use sable::{Engine, app::controls::SphericalCoords};
use zgui::{
    prelude::*,
    surface::{
        GpuShare, SurfaceConfig, SurfaceEvent,
        wgpu::{
            self, Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
            wgt::TextureViewDescriptor,
        },
    },
};

use super::events::UiEvent;
use crate::{gltf::ASSET_ROOT, viewer::thread::RenderMessage::CoordsChange};

/// Communication message from UI to render thread
pub enum UIMessage {
    /// Events from wgpu surface
    Surface(SurfaceEvent),
    /// Keyboard, mouse, etc.
    UI(UiEvent),
    /// User selected a new model
    ModelChanged(String),
    /// Shutdown thread
    Quit,
}

/// Communication message from render thread to UI
pub enum RenderMessage {
    CoordsChange(SphericalCoords, Vec3),
}

/// The thread the render engine will be created and run on
pub struct RenderThread {
    /// Handle the `surface` element shows
    pub handle: SurfaceHandle,
    /// Communication channel with the thread
    pub sender: Sender<UIMessage>,
    pub receiver: Receiver<RenderMessage>,
    thread: Option<JoinHandle<()>>,
}

impl RenderThread {
    /// Begin new rendering thread
    pub fn start() -> Self {
        let handle = SurfaceHandle::new(SurfaceConfig::default());
        let (to_render, from_ui) = channel();
        let (to_ui, from_render) = channel();

        let events = to_render.clone();
        handle.set_events(move |ev| {
            let _ = events.send(UIMessage::Surface(ev));
        });

        let surface = handle.clone();
        let thread = thread::Builder::new()
            .name("Render Thread".to_owned())
            .spawn(move || run(to_ui, from_ui, surface))
            .ok();

        Self {
            handle,
            sender: to_render,
            receiver: from_render,
            thread,
        }
    }
}

impl Drop for RenderThread {
    fn drop(&mut self) {
        let _ = self.sender.send(UIMessage::Quit);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the rendering thread knows of the target surface
pub struct Target {
    gpu: Option<GpuShare>,
    width: u32,
    height: u32,
    visible: bool,
}

impl Target {
    /// Handle a surface event.  Returns true if existing textures are now gone.
    fn handle_event(&mut self, event: SurfaceEvent) -> bool {
        match event {
            SurfaceEvent::Attached { gpu, size, .. } => {
                self.gpu = Some(gpu);
                (self.width, self.height) = (size.width, size.height);
                true
            }
            SurfaceEvent::Resized { size, .. } => {
                (self.width, self.height) = (size.width, size.height);
                false
            }
            SurfaceEvent::Visible(visible) => {
                self.visible = visible;
                false
            }
            SurfaceEvent::DeviceLost { gpu } => {
                self.gpu = Some(gpu);
                true
            }
            SurfaceEvent::Detached => {
                self.gpu = None;
                true
            }
        }
    }
}

/// Very basic triple frame buffer
struct TripleBuffer {
    target: Target,
    ring: Vec<TexturePackage>,
    turn: usize,
    pending_resize: Option<(u32, u32)>,
}

impl TripleBuffer {
    fn new() -> Self {
        let target = Target {
            gpu: None,
            width: 0,
            height: 0,
            visible: true,
        };
        Self {
            target,
            ring: Vec::with_capacity(3),
            turn: 0,
            pending_resize: None,
        }
    }

    /// Returns true if target size is greater than zero and a gpu device exists
    fn drawable(&self) -> bool {
        self.target.gpu.is_some() && self.target.width != 0 && self.target.height != 0
    }

    /// Check if size has changed and invalidate textures if it has
    fn verify_size(&mut self) {
        if self.ring.first().is_some_and(|t| {
            (t.texture.width(), t.texture.height()) != (self.target.width, self.target.height)
        }) {
            self.ring.clear();
        }
    }

    fn next(&mut self) -> &TexturePackage {
        if self.ring.len() < 3 {
            self.ring.push(create_texture(
                self.target
                    .gpu
                    .as_ref()
                    .expect("gpu must exist to create frame texture"),
                self.target.width,
                self.target.height,
            ));
        }

        let texture = &self.ring[self.turn % self.ring.len()];
        self.turn += 1;

        texture
    }

    fn handle_surface_event(&mut self, event: SurfaceEvent) {
        let clear_ring = match event {
            SurfaceEvent::Resized { size, .. } => {
                let result = self.target.handle_event(event);
                self.pending_resize = Some((size.width, size.height));
                result
            }
            _ => self.target.handle_event(event),
        };

        if clear_ring {
            self.ring.clear();
        }
    }
}

/// Runs the render thread. sender is communication to UI, receiver is from UI
fn run(sender: Sender<RenderMessage>, receiver: Receiver<UIMessage>, surface: SurfaceHandle) {
    let mut model_path = String::new();

    let mut timing = FrameTiming::new();
    let mut frame_buffer = TripleBuffer::new();
    let mut engine: Option<Engine> = None;
    let mut controls = OrbitController::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO);
    let mut input_event = false;

    loop {
        // handle events from ui
        for message in receiver.try_iter() {
            match message {
                UIMessage::Surface(event) => {
                    frame_buffer.handle_surface_event(event);

                    if engine.is_none() {
                        let Some(gpu) = &frame_buffer.target.gpu else {
                            continue;
                        };

                        engine = Some(Engine::new(
                            gpu.device().clone(),
                            gpu.queue().clone(),
                            frame_buffer.target.width,
                            frame_buffer.target.height,
                        ));
                    }

                    if let Some((w, h)) = frame_buffer.pending_resize.take()
                        && let Some(engine) = engine.as_mut()
                    {
                        engine.resize(w, h);
                    }
                }
                UIMessage::UI(event) => match event {
                    UiEvent::Button(button, state) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_mouse_press(button, state);
                            input_event = true;
                        }
                    }
                    UiEvent::MouseDrag(delta) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_mouse_move(delta.x, delta.y);
                            input_event = true;
                        }
                    }
                    UiEvent::Scroll(delta) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_scroll(delta.x, delta.y);
                            input_event = true;
                        }
                    }
                },
                UIMessage::ModelChanged(model) => {
                    model_path = format!("{ASSET_ROOT}/{model}/glTF/{model}.gltf");
                    if let Some(engine) = engine.as_mut() {
                        engine.scenes.clear_active_scene();
                    }
                }
                UIMessage::Quit => {
                    log::debug!("quit");
                    return;
                }
            }
        }

        timing.tick();

        let Some(engine) = engine.as_mut() else {
            continue;
        };

        if let Some(scene) = engine.scenes.get_active_scene_mut() {
            if let Some((transform, camera)) = scene.query_main_camera_bundle() {
                controls.update(transform, &engine.input, camera.fov(), timing.delta());
            }

            scene.update();
        }

        if input_event {
            let _ = sender.send(CoordsChange(controls.get_coords(), controls.get_target()));
            input_event = false;
        }

        engine.update(timing.delta());

        if !frame_buffer.drawable() {
            continue;
        }

        if engine.scenes.get_active_scene_mut().is_some() {
            frame_buffer.verify_size();

            let frame = frame_buffer.next();
            engine.render_frame(&frame.view);

            surface.present(frame.texture.clone());
        } else {
            let mut scene = Scene::new();

            let camera = Camera::new_perspective(
                Deg::new(45.0),
                frame_buffer.target.width as f32 / frame_buffer.target.height as f32,
                0.1,
                1000.0,
            );
            scene.add_active_camera(camera);

            if !model_path.is_empty() {
                let prefab_handle = engine.assets.load_model(&model_path).unwrap();
                let prefab = engine.assets.prefab.get(prefab_handle).unwrap();
                let root = scene.instantiate_prefab(&prefab);

                if let Some(bbox) = scene.get_bounding_box(root, &engine.assets)
                    && let Some((transform, camera)) = scene.query_main_camera_bundle()
                {
                    controls.fit(bbox);
                    controls.update(transform, &engine.input, camera.fov(), 0.1);
                }
            }

            engine.scenes.add_active_scene(scene);
        };
    }
}

struct TexturePackage {
    texture: Arc<wgpu::Texture>,
    view: wgpu::TextureView,
}

fn create_texture(gpu: &GpuShare, width: u32, height: u32) -> TexturePackage {
    let surface_texture = gpu.device().create_texture(&TextureDescriptor {
        label: Some("engine.surface"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::TEXTURE_BINDING
            | TextureUsages::COPY_DST
            | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = surface_texture.create_view(&TextureViewDescriptor::default());

    TexturePackage {
        texture: Arc::new(surface_texture),
        view,
    }
}
