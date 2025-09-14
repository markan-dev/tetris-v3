mod tick_timer;

use core::time::Duration;

pub use tick_timer::*;

pub trait Time {
    fn elapsed_time(&mut self) -> Duration;
}
