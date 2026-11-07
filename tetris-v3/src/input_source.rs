use crate::InputEvent;

pub trait InputSource {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
