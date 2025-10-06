mod tick_timer;

use core::time::Duration;

pub use tick_timer::*;

pub trait Time {
    #[must_use]
    fn elapsed_time(&mut self) -> Duration;
}
