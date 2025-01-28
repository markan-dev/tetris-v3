mod r#impl;

pub use r#impl::*;

pub trait Timer {
    fn update(&mut self) -> bool;
    fn reset(&mut self);
    fn set_tick_duration(&mut self, level: usize);
}
