use crate::InputEvent;

pub trait Keyboard {
    #[must_use]
    fn pool_event(&mut self) -> Option<InputEvent>;
}
