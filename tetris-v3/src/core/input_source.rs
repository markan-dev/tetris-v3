use crate::core::InputEvent;

pub trait InputSource {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
