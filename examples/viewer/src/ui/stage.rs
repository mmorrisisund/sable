use glam::{Vec2, vec2};
use sable::app::{ButtonState, MouseButton};
use zgui::{
    geom::{CssPx, Unit},
    prelude::*,
};

use crate::{
    ui::app::use_viewer_state,
    viewer::{events::UiEvent, thread::UIMessage},
};

#[component]
pub fn Stage() -> impl IntoView {
    install_stylesheet("stage", STAGE_CSS);
    let state = use_viewer_state();
    let handle = state.render_thread.read_value().handle.clone();
    let sender = state.render_thread.read_value().sender.clone();

    let sender = StoredValue::new_local(sender.clone());
    let btn_state = StoredValue::new_local(ButtonState::Released);
    let mouse_pos = StoredValue::new_local(Vec2::ZERO);
    let draw_surface = zgui::elements::surface()
        .class("surface")
        .source(&handle)
        .into_view();

    view! {
        box(class="stage",
            on:pointer_down=move |ev| {
                ev.capture_pointer();
                btn_state.set_value(ButtonState::Pressed);

                let mut pos = mouse_pos.get_value();
                pos.x = ev.position.x.to_f32();
                pos.y = ev.position.y.to_f32();
                mouse_pos.set_value(pos);

                let button = match ev.button.unwrap() {
                    PointerButton::Primary => MouseButton::Left,
                    PointerButton::Secondary => MouseButton::Right,
                    _ => {
                        return;
                    }
                };
                let _ = sender.read_value().send(UIMessage::UI(UiEvent::Button(button, ButtonState::Pressed)));
            },
            on:pointer_up=move |ev| {
                ev.release_pointer();
                btn_state.set_value(ButtonState::Released);

                let button = match ev.button.unwrap() {
                    PointerButton::Primary => MouseButton::Left,
                    PointerButton::Secondary => MouseButton::Right,
                    _ => {
                        return;
                    }
                };
                    let _ = sender.read_value().send(UIMessage::UI(UiEvent::Button(button, ButtonState::Released)));

            },
            on:pointer_move=move |ev| {
                if btn_state.read_value() == ButtonState::Pressed {
                    let pos = Vec2::new(ev.position.x.to_f32(), ev.position.y.to_f32());
                    let delta = pos - *mouse_pos.read_value();
                    mouse_pos.set_value(pos);

                    let _ = sender.read_value().send(UIMessage::UI(UiEvent::MouseDrag(delta)));
                }
            },
            on:wheel=move |ev| {
                let px_delta = ev.delta.to_pixels(CssPx(100.0));
                let delta = vec2(px_delta.width.to_f32(), px_delta.height.to_f32());
                let _ = sender.read_value().send(UIMessage::UI(UiEvent::Scroll(delta)));
            }
    ) {
            {draw_surface}
            Overlay()
        }
    }
}

const STAGE_CSS: &str = css!(
    "   
    .stage {
        position: relative;
        flex: 1;    
    }

    .surface {
        position: absolute;
        top: 0px;
        left: 0px;
        width: 100%;
        height: 100%;
    }

"
);

#[component]
fn Overlay() -> impl IntoView {
    install_stylesheet("overlay", OVERLAY_CSS);
    let state = use_viewer_state();
    // Start watching for camera updates
    state.tick();

    let orbit = move || {
        let c = state.camera.get();
        format!("{:+06.1}° {:+05.1}° {:05.2}m", c.yaw, c.pitch, c.radius)
    };
    let target = move || {
        let [x, y, z] = state.camera.get().target.to_array();
        format!("{x:+06.2} {y:+06.2} {z:+06.2}")
    };

    view! {
        box(class = "overlay") {
            column(class = "stats") {
                row(class = "line") {
                    text(class = "label") { "Orbit"}
                    text(class = "value") { { orbit }}
                }
                row(class = "line") {
                    text(class = "label") { "Target" }
                    text(class = "value") { { target }}
                }
            }
        }
    }
}

const OVERLAY_CSS: &str = css!(
    "
    .overlay {
        position: absolute;
        top: 5px;
        left: 10px;
    }

    .stats {
        gap: 1px;
        padding: 5px var(--zui-space-sm);
        border-radius: var(--zui-radius-md);
        background-color: rgba(14, 15, 18, 0.58);
        color: #eef0f3;
        font-size: 11px;
        line-height: 1.4;
    }

    .line {
        align-items: center;
        gap: 6px;
    }

    .label {
        flex: none;
        width: 6.5ch;
        color: rgba(238, 240, 243, 0.72);
    }

    .value {
        white-space: pre;
    }
    "
);
