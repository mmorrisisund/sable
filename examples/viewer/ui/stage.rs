use std::sync::mpsc::Sender;

use glam::{Vec2, vec2};
use sable::app::{ButtonState, MouseButton};
use zgui::{
    geom::{CssPx, Unit},
    prelude::*,
};

use crate::viewer::{
    ViewerState,
    producer::{Message, UiEvent},
};

#[component]
pub fn Stage() -> impl IntoView {
    let handle =
        with_context::<ViewerState, SurfaceHandle>(|x| x.render_thread.read_value().handle.clone())
            .expect("must have surface to render to");
    let sender = with_context::<ViewerState, Sender<Message>>(|x| {
        x.render_thread.read_value().sender.clone()
    })
    .expect("must have surface to render to");
    let btn_state = StoredValue::new_local(ButtonState::Released);
    let mouse_pos = StoredValue::new_local(Vec2::ZERO);

    let draw_surface = zgui::elements::surface()
        .class("absolute top-0 left-0 w-full h-full bg-blue-500")
        .source(&handle)
        .into_view();

    let sender_down = sender.clone();
    let sender_up = sender.clone();
    let sender_move = sender.clone();
    let sender_wheel = sender.clone();

    view! {
        box(class="relative flex-1",
            on:pointer_down=move |ev| {
                btn_state.set_value(ButtonState::Pressed);
                mouse_pos.write_value().x = ev.position.x.to_f32();
                mouse_pos.write_value().y = ev.position.y.to_f32();

                let button = match ev.button.unwrap() {
                    PointerButton::Primary => MouseButton::Left,
                    PointerButton::Secondary => MouseButton::Right,
                    _ => {
                        return;
                    }
                };
                let _ = sender_down.send(Message::UI(UiEvent::Button(button, ButtonState::Pressed)));
            },
            on:pointer_up=move |ev| {
                btn_state.set_value(ButtonState::Released);

                let button = match ev.button.unwrap() {
                    PointerButton::Primary => MouseButton::Left,
                    PointerButton::Secondary => MouseButton::Right,
                    _ => {
                        return;
                    }
                };
                    let _ = sender_up.send(Message::UI(UiEvent::Button(button, ButtonState::Released)));

            },
            on:pointer_move=move |ev| {
                if btn_state.read_value() == ButtonState::Pressed {
                    let pos = Vec2::new(ev.position.x.to_f32(), ev.position.y.to_f32());
                    let delta = pos - *mouse_pos.read_value();
                    mouse_pos.set_value(pos);

                    let _ = sender_move.send(Message::UI(UiEvent::MouseDrag(delta)));
                }
            },
            on:wheel=move |ev| {
                let px_delta = ev.delta.to_pixels(CssPx(100.0));
                let delta = vec2(px_delta.width.to_f32(), px_delta.height.to_f32());
                let _ = sender_wheel.send(Message::UI(UiEvent::Scroll(delta)));
            }
    ) {
            {draw_surface}
            box(class="absolute top-0.5 right-1 h-40 w-32 bg-pink-400/75 text-stone-200") { "Overlay" }
        }
    }
}
