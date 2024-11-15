pub(crate) use r#impl::*;

mod r#impl;

use std::time::Duration;

pub trait Timer {
    fn update(&mut self) -> bool;
    fn reset(&mut self);
    fn decrement_tick_duration(&mut self, by: Duration);
}
