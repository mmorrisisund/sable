use glam::{Vec2, vec2};
use sable::app::{ButtonState, MouseButton};
use zgui::{
    geom::{CssPx, Unit},
    prelude::*,
};

use crate::{
    ui::app::use_viewer_state,
    viewer::{events::UiEvent, thread::Message},
};

#[component]
pub fn Stage() -> impl IntoView {
    let state = use_viewer_state();
    let handle = state.render_thread.read_value().handle.clone();
    let sender = state.render_thread.read_value().sender.clone();

    let sender = StoredValue::new_local(sender.clone());
    let btn_state = StoredValue::new_local(ButtonState::Released);
    let mouse_pos = StoredValue::new_local(Vec2::ZERO);
    let draw_surface = zgui::elements::surface()
        .class("absolute top-0 left-0 w-full h-full bg-blue-500")
        .source(&handle)
        .into_view();

    view! {
        box(class="relative flex-1",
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
                let _ = sender.read_value().send(Message::UI(UiEvent::Button(button, ButtonState::Pressed)));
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
                    let _ = sender.read_value().send(Message::UI(UiEvent::Button(button, ButtonState::Released)));

            },
            on:pointer_move=move |ev| {
                if btn_state.read_value() == ButtonState::Pressed {
                    let pos = Vec2::new(ev.position.x.to_f32(), ev.position.y.to_f32());
                    let delta = pos - *mouse_pos.read_value();
                    mouse_pos.set_value(pos);

                    let _ = sender.read_value().send(Message::UI(UiEvent::MouseDrag(delta)));
                }
            },
            on:wheel=move |ev| {
                let px_delta = ev.delta.to_pixels(CssPx(100.0));
                let delta = vec2(px_delta.width.to_f32(), px_delta.height.to_f32());
                let _ = sender.read_value().send(Message::UI(UiEvent::Scroll(delta)));
            }
    ) {
            {draw_surface}
            box(class="absolute top-0.5 right-1 h-40 w-32 bg-pink-400/75 text-stone-200") { "Overlay" }
        }
    }
}
