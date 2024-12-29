pub(crate) mod r#impl;

pub trait Timer {
    fn update(&mut self) -> bool;
    fn reset(&mut self);
    fn set_tick_duration(&mut self, level: usize);
}
