use std::{
    sync::{Arc, mpsc},
    thread::{self, JoinHandle},
};

use glam::{Vec2, Vec3};
use sable::Engine;
use sable::app::{ButtonState, MouseButton, controls::OrbitController};
use sable::assets::scene_ext::SceneExt;
use sable::core::math::Deg;
use sable::resources::{Camera, Scene};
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

use super::super::{DEFAULT_HEIGHT, DEFAULT_WIDTH};

pub enum Message {
    Surface(SurfaceEvent),
    UI(UiEvent),
    Quit,
}

#[derive(Debug)]
pub enum UiEvent {
    Button(MouseButton, ButtonState),
    MouseDrag(Vec2),
    Scroll(Vec2),
}

/// The thread the render engine will be created and run on
pub struct RenderThread {
    /// Handle the `surface` element shows
    pub handle: SurfaceHandle,
    pub sender: mpsc::Sender<Message>,
    thread: Option<JoinHandle<()>>,
}

impl RenderThread {
    /// Begin new rendering thread
    pub fn start() -> Self {
        let handle = SurfaceHandle::new(SurfaceConfig::default());
        let (sender, receiver) = mpsc::channel();

        let events = sender.clone();
        handle.set_events(move |ev| {
            let _ = events.send(Message::Surface(ev));
        });

        let surface = handle.clone();
        let thread = thread::Builder::new()
            .name("Render Thread".to_owned())
            .spawn(move || run(receiver, surface))
            .ok();

        Self {
            handle,
            sender,
            thread,
        }
    }
}

impl Drop for RenderThread {
    fn drop(&mut self) {
        let _ = self.sender.send(Message::Quit);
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
            SurfaceEvent::Attached { gpu, size, scale } => {
                self.gpu = Some(gpu);
                (self.width, self.height) = (size.width, size.height);
                true
            }
            SurfaceEvent::Resized { size, scale } => {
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

fn run(receiver: mpsc::Receiver<Message>, surface: SurfaceHandle) {
    const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF\"#;

    let model = std::env::args().nth(1).unwrap();
    let model_path = format!("{ASSET_ROOT}/{model}/glTF/{model}.gltf");

    let mut target = Target {
        gpu: None,
        width: 0,
        height: 0,
        visible: true,
    };
    let mut ring: Vec<TexturePackage> = Vec::new();
    let mut turn = 0;
    let mut engine: Option<Engine> = None;
    let mut controls = OrbitController::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO);

    loop {
        let dt = if let Some(engine) = engine.as_mut() {
            engine.update()
        } else {
            0.0
        };
        for message in receiver.try_iter() {
            match message {
                Message::Surface(event) => {
                    if target.handle_event(event) {
                        ring.clear();
                    }
                }
                Message::UI(event) => match event {
                    UiEvent::Button(button, state) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_mouse_press(button, state);
                        }
                    }
                    UiEvent::MouseDrag(delta) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_mouse_move(delta.x, delta.y);
                        }
                    }
                    UiEvent::Scroll(delta) => {
                        if let Some(engine) = engine.as_mut() {
                            engine.input.handle_scroll(delta.x, delta.y);
                        }
                    }
                },
                Message::Quit => {
                    log::debug!("quit");
                    return;
                }
            }
        }

        let Some(gpu) = &target.gpu else {
            continue;
        };
        if !target.visible || target.width == 0 || target.height == 0 {
            continue;
        }

        if let Some(engine) = engine.as_mut() {
            if let Some(scene) = engine.scenes.get_active_scene_mut() {
                scene.update();
                if let Some((transform, camera)) = scene.query_main_camera_bundle() {
                    controls.update(transform, &engine.input, camera.fov(), dt);
                }
            }

            // invalidate if size has changed
            if ring.first().is_some_and(|t| {
                (t.texture.width(), t.texture.height()) != (target.width, target.height)
            }) {
                ring.clear();
            }

            if ring.len() < 3 {
                ring.push(create_texture(gpu, target.width, target.height));
            }

            let render_texture = &ring[turn % ring.len()];
            turn += 1;

            // send to renderer
            engine.render_frame(&render_texture.view);

            surface.present(render_texture.texture.clone());
        } else {
            let mut engine_start = Engine::new(
                gpu.device().clone(),
                gpu.queue().clone(),
                target.width,
                target.height,
            );
            let mut scene = Scene::new();

            let prefab_handle = engine_start.assets.load_model(&model_path).unwrap();
            let prefab = engine_start.assets.prefab.get(prefab_handle).unwrap();
            let root = scene.instantiate_prefab(&prefab);

            let camera = Camera::new_perspective(
                Deg::new(45.0),
                DEFAULT_WIDTH / DEFAULT_HEIGHT,
                0.1,
                1000.0,
            );
            scene.add_active_camera(camera);

            let mut controls = OrbitController::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO);
            if let Some(bbox) = scene.get_bounding_box(root, &engine_start.assets)
                && let Some((transform, camera)) = scene.query_main_camera_bundle()
            {
                controls.fit(bbox);
                controls.update(transform, &engine_start.input, camera.fov(), 0.1);
            }

            engine_start.scenes.add_active_scene(scene);

            engine = Some(engine_start);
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
