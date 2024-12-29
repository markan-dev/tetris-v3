pub(crate) use r#impl::*;

mod r#impl;

use std::time::Duration;

pub trait Timer {
    fn update(&mut self) -> bool;
    fn reset(&mut self);
    fn set_tick_duration(&mut self, level: usize);
}
