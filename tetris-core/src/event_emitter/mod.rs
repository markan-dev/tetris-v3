mod input_event;

pub use input_event::*;

pub trait EventEmitter {
    #[must_use]
    fn read(&mut self) -> Option<InputEvent>;
}
