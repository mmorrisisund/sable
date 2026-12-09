use glam::Vec2;
use sable::app::{ButtonState, MouseButton};

#[derive(Debug)]
pub enum UiEvent {
    Button(MouseButton, ButtonState),
    MouseDrag(Vec2),
    Scroll(Vec2),
}
