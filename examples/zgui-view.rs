use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

use glam::{Vec2, Vec3, vec2};
use sable::Engine;
use sable_app::{ButtonState, MouseButton, controls::OrbitController};
use sable_assets::scene_ext::SceneExt;
use sable_core::math::Deg;
use sable_resources::{Camera, Scene};
use zgui::{
    geom::{CssPx, Unit},
    prelude::*,
    reactive::RenderEffect,
    surface::{
        SurfaceConfig, SurfaceEvent,
        wgpu::{
            Extent3d, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
            wgt::TextureViewDescriptor,
        },
    },
    view::{IntervalHandle, events::KeyDown},
    vocab::KeyEvent,
};

const ASSET_ROOT: &str = r#"C:\Users\mike\code\assets\glTF\"#;
const DEFAULT_WIDTH: f32 = 1000.0;
const DEFAULT_HEIGHT: f32 = 800.0;

#[derive(Debug)]
enum UiEvent {
    Button(MouseButton, ButtonState),
    MouseDrag(Vec2),
    Scroll(Vec2),
}

fn main() -> Result<(), zgui::Error> {
    env_logger::init();
    log::debug!("Starting test application...");

    app()
        .with_application_id("example.zgui-viewer")
        .with_title("ZGUI Viewer")
        .with_size(DEFAULT_WIDTH, DEFAULT_HEIGHT)
        .with_stylesheet(APP_CSS)
        .run(|| {
            view! {
                App()
            }
        })
}

const APP_CSS: &str = css!(
    ":root {
        background-color: #12141a;
        color: #e8ecf4;
        font-family: sans-serif;
    }

    .app {
        flex: 1 1 auto;
        height: 100%;
        min-height: 0;
        overflow: hidden;
        background-color: blue;
    }
    
"
);

#[component]
fn App() -> impl IntoView {
    let root = NodeRef::new();
    let shortcut = StoredValue::new_local(None);

    let register = RenderEffect::new(move |_| {
        if root.get().is_some() {
            shortcut.set_value(root.window_shortcut());
        }
    });
    on_cleanup_local(|| drop(register));

    view! {
        column(node_ref = root, class = "app", on:key_down=move |ev| exit(&ev.key)) {
            // Toolbar()
            Viewport()
            // StatusBar()
        }

    }
}

fn exit(ev: &Key) {
    if matches!(ev, Key::Named(NamedKey::Escape)) {
        let window = use_window();
        window.close();
    }
}

const VIEWPORT_CSS: &str = css!(
    "
    .viewport {
        flex: 1 1 auto;
        min-width: 0;
        min-height: 0;
    }
"
);

#[component]
fn Viewport() -> impl IntoView {
    install_stylesheet("viewport", VIEWPORT_CSS);

    view! {
        column(class = "viewport") {
            ViewportHeader()
            Stage()
        }
    }
}

const VIEWPORT_HDR_CSS: &str = css!(
    "
    .header {
        flex: none;
        align-items: center;
        min-height: 35px;
        background-color: red;
    }

"
);

#[component]
fn ViewportHeader() -> impl IntoView {
    install_stylesheet("viewport_hdr", VIEWPORT_HDR_CSS);

    view! {
        row(class = "header") { }
    }
}

const STAGE_CSS: &str = css!("
    .stage {
        position: relative;
        flex: 1 1 auto;
        min-height: 0;
        overflow: hidden;
        background-color: #0051f4;
    }

    .stage[data-drag="orbit"] {
        cursor: move;
    }

    .stage[data-drag="pan"] {
        cursor: grabbing;
    }

    .stage__canvas {
        position: absolute;
        top: 0;
        left: 0;
        width: 100%;
        height: 100%;
    }

    .stage__overlays {
        position: absolute;
        top: 5px;
        left: 5px;
        opacity: 1;
        pointer-events: none;
        transition: opacity var(--zui-motion-duration-normal);
    }

    .stage__overlays[data-on="true"] {
        opacity: 1;
    }
");

#[component]
fn Stage() -> impl IntoView {
    install_stylesheet("stage", STAGE_CSS);

    let mouse_pos = RwSignal::new(Vec2::ZERO);
    let btn_state = RwSignal::new(ButtonState::Released);

    let target = SurfaceHandle::new(SurfaceConfig::default());
    let (ui_events_tx, ui_events_rx) = mpsc::channel();

    let ui = ui();

    init_render_thread(target.clone(), ui_events_rx);

    let down_tx = ui_events_tx.clone();
    let handle_pointer_down = handler(events::POINTER_DOWN, move |ev| {
        btn_state.set(ButtonState::Pressed);
        mouse_pos.set(Vec2::new(ev.position.x.to_f32(), ev.position.y.to_f32()));

        let button = match ev.button.unwrap() {
            PointerButton::Primary => MouseButton::Left,
            PointerButton::Secondary => MouseButton::Right,
            _ => {
                return;
            }
        };
        let _ = down_tx.send(UiEvent::Button(button, ButtonState::Pressed));
    });

    let up_tx = ui_events_tx.clone();
    let handle_pointer_up = handler(events::POINTER_UP, move |ev| {
        btn_state.set(ButtonState::Released);

        let button = match ev.button.unwrap() {
            PointerButton::Primary => MouseButton::Left,
            PointerButton::Secondary => MouseButton::Right,
            _ => {
                return;
            }
        };
        let _ = up_tx.send(UiEvent::Button(button, ButtonState::Pressed));
    });

    let cancel_tx = ui_events_tx.clone();
    let handle_pointer_cancel = handler(events::POINTER_CANCEL, move |ev| {
        ev.release_pointer();
        log::debug!("cancel");
        btn_state.set(ButtonState::Released);

        let button = match ev.button.unwrap() {
            PointerButton::Primary => MouseButton::Left,
            PointerButton::Secondary => MouseButton::Right,
            _ => {
                return;
            }
        };
        let _ = cancel_tx.send(UiEvent::Button(button, ButtonState::Pressed));
    });

    let move_tx = ui_events_tx.clone();
    let handle_move = handler(events::POINTER_MOVE, move |ev| {
        if btn_state.get_untracked() == ButtonState::Pressed {
            let pos = Vec2::new(ev.position.x.to_f32(), ev.position.y.to_f32());
            let delta = pos - mouse_pos.get_untracked();
            mouse_pos.set(pos);

            let _ = move_tx.send(UiEvent::MouseDrag(delta));
        }
    });

    let wheel_tx = ui_events_tx.clone();
    let handle_wheel = handler(events::WHEEL, move |ev| {
        let px_delta = ev.delta.to_pixels(CssPx(100.0));
        let delta = vec2(px_delta.width.to_f32(), px_delta.height.to_f32());
        let _ = wheel_tx.send(UiEvent::Scroll(delta));
    });

    view! {
        box(class = "stage",
                on:pointer_down=handle_pointer_down,
                on:pointer_up=handle_pointer_up,
                on:pointer_move=handle_move,
                on:pointer_cancel=handle_pointer_cancel,
                on:wheel=handle_wheel,
    ) {
            {zgui::elements::surface().class("stage__canvas").source(&target).into_view()}

            box(class = "stage__overlays") {
                Stats()
            }
        }
    }
}

fn init_render_thread(surface: SurfaceHandle, ui_events: Receiver<UiEvent>) {
    let (surface_events_tx, surface_events_rx) = mpsc::channel();

    surface.set_events(move |event| {
        let _ = surface_events_tx.send(event);
    });

    let handle = blocking(move || {
        let (gpu, mut size) = loop {
            match surface_events_rx.recv() {
                Ok(SurfaceEvent::Attached { gpu, size, .. }) => break (gpu, size),
                Ok(_) => continue,
                Err(_) => return,
            }
        };

        let model = std::env::args().nth(1).unwrap();
        let model_path = format!("{ASSET_ROOT}/{model}/glTF/{model}.gltf");

        let mut engine = Engine::new(
            gpu.device().clone(),
            gpu.queue().clone(),
            size.width,
            size.height,
        );

        let mut scene = Scene::new();

        let prefab_handle = engine.assets.load_model(&model_path).unwrap();
        let prefab = engine.assets.prefab.get(prefab_handle).unwrap();
        let root = scene.instantiate_prefab(&prefab);

        let camera =
            Camera::new_perspective(Deg::new(45.0), DEFAULT_WIDTH / DEFAULT_HEIGHT, 0.1, 1000.0);
        scene.add_active_camera(camera);

        let mut controls = OrbitController::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO);
        if let Some(bbox) = scene.get_bounding_box(root, &engine.assets)
            && let Some((transform, camera)) = scene.query_main_camera_bundle()
        {
            controls.fit(bbox);
            controls.update(transform, &engine.input, camera.fov(), 0.1);
        }

        engine.scenes.add_active_scene(scene);
        let mut controls = OrbitController::new(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO);

        loop {
            let dt = engine.update();

            while let Ok(event) = surface_events_rx.try_recv() {
                if let SurfaceEvent::Resized { size: new_size, .. } = event {
                    engine.resize(new_size.width, new_size.height);
                    size = new_size;
                }
            }
            while let Ok(event) = ui_events.try_recv() {
                match event {
                    UiEvent::Button(button, state) => {
                        engine.input.handle_mouse_press(button, state);
                    }
                    UiEvent::MouseDrag(delta) => {
                        engine.input.handle_mouse_move(delta.x, delta.y);
                    }
                    UiEvent::Scroll(delta) => {
                        engine.input.handle_scroll(delta.x, delta.y);
                    }
                }
            }

            if let Some(scene) = engine.scenes.get_active_scene_mut() {
                scene.update();
                if let Some((transform, camera)) = scene.query_main_camera_bundle() {
                    controls.update(transform, &engine.input, camera.fov(), dt);
                }
            }
            let surface_texture = gpu.device().create_texture(&TextureDescriptor {
                label: Some("engine.surface"),
                size: Extent3d {
                    width: size.width,
                    height: size.height,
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

            engine.render_frame(&view);
            surface.present(Arc::new(surface_texture));
        }
    });
}

const STATS_CSS: &str = css!(
    "
    .stats {
        gap: 1px;
        padding: 5px;
        border-radius: 5px;
        background-color: rgba(14, 15, 18, 0.58);
        color: #eef0f3;
        font-size: 11px;
        line-height: 1.4;
    }

    .stats__line {
        align-items: center;
        gap: 6px;
    }

    .stats__label {
        flex: none;
        width: 6.5ch;
        color: rgba(238, 240, 243, 0.72);
    }

    .stats__value {
        white-space: pre;
    }

    .stats__name {
        width: 21ch;
    }

    .stats__idle {
        color: rgba(238, 240, 243, 0.62);
    }
"
);

#[component]
fn Stats() -> impl IntoView {
    install_stylesheet("stats", STATS_CSS);
    // let fps = move || state.fps.get().map_or_else("", |r| format!("{r:5.1} fps"));
    let fps = move || {
        let r = 123.344;
        format!("{r:5.1} fps")
    };
    let orbit = move || {
        // state.camera.get();
        let yaw = 7.4;
        let pitch = 13.8;
        let radius = 5.0;
        format!("{yaw:+5.1}° {pitch:+5.1}° {radius:5.2}m")
    };
    let target = move || {
        // state.camera.get();
        let x = 0.0;
        let y = 0.0;
        let z = 0.0;
        format!("x:{x:+6.2} y:{y:+6.2} z:{z:+6.2}")
    };

    view! {
        column(class = "stats") {
            row(class = "stats__line") {
                text(class = "stats__label") {"Frame Rate"}
                text(class = "stats__value stats__fixed") {{move || fps()}}
            }
            row(class = "stats__line") {
                text(class = "stats__label") {"Orbit"}
                text(class = "stats__value stats__fixed") {{move || orbit()}}
            }
            row(class = "stats__line") {
                text(class = "stats__label") {"Target"}
                text(class = "stats__value stats__fixed") {{move || target()}}
            }
        }
    }
}
