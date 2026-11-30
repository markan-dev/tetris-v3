use crate::InputEvent;

pub trait Keyboard {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
