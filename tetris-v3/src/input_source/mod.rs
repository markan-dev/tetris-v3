mod input_event;

pub use input_event::*;

pub trait InputSource {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
