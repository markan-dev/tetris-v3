use crate::core::InputEvent;

pub trait Keyboard {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
