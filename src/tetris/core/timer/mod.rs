pub(crate) use mock::*;
pub(crate) use r#impl::*;

mod r#impl;
mod mock;

pub trait Timer {
    fn update(&mut self, delta_time: u64) -> bool;
    fn decrement_tick_duration(&mut self, by: u64);
}
