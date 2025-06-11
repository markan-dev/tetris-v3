mod r#impl;

use std::time::Duration;

pub use r#impl::*;

pub trait Time {
    fn elapsed_time(&mut self) -> Duration;
}
