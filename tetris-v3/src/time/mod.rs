mod timer;

use core::time::Duration;

pub use timer::*;

pub trait Time {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}
