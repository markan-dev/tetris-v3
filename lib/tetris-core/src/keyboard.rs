use crate::InputEvent;

pub trait Keyboard {
    #[must_use]
    fn poll_event(&mut self) -> Option<InputEvent>;
}
