mod r#impl;

use std::time::Duration;

pub use r#impl::*;

pub trait Timer {
    fn elapsed_time(&mut self) -> Duration;
}
