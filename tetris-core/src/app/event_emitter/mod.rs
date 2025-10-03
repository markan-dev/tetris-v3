mod input_event;

pub use input_event::*;

pub trait EventEmitter {
    fn read(&mut self) -> Option<InputEvent>;
}
